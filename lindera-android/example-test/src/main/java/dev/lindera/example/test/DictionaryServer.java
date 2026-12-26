package dev.lindera.example.test;

import android.content.res.AssetManager;
import java.io.BufferedReader;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.io.OutputStream;
import java.net.InetAddress;
import java.net.ServerSocket;
import java.net.Socket;
import java.nio.charset.StandardCharsets;
import java.util.List;
import java.util.concurrent.CopyOnWriteArrayList;

/**
 * Serves the dictionary in the assets of the tests to the example, on the device itself: neither
 * the network nor the machine that runs the tests has a part in it, and it can fail as a test asks.
 */
final class DictionaryServer implements AutoCloseable {
  /** The port, which the example has in its URL of the dictionary. */
  private static final int PORT = 8765;

  /** What the example is to be built with. */
  static final String OPTION = "-Plindera.dictionaryUrl=http://localhost:" + PORT;

  /** What the server does with a request. */
  enum Answer {
    /** Sends the dictionary. */
    DICTIONARY,
    /** Says that there is no such file. */
    NOT_FOUND,
    /** Ends the connection after half of the dictionary. */
    HALF,
    /** Sends a page, with success, as a network does that asks to log in. */
    PAGE
  }

  private final AssetManager assets;
  private final ServerSocket socket;
  private final List<String> requests = new CopyOnWriteArrayList<>();
  private volatile Answer answer = Answer.DICTIONARY;

  DictionaryServer(AssetManager assets) throws IOException {
    this.assets = assets;
    this.socket = new ServerSocket(PORT, 50, InetAddress.getByName("localhost"));
    start(this::accept);
  }

  /** What to do with the requests from now on. */
  void answer(Answer answer) {
    this.answer = answer;
  }

  /** The names of the files that were asked for, in order. */
  List<String> requests() {
    return requests;
  }

  @Override
  public void close() throws IOException {
    socket.close();
  }

  private static void start(Runnable task) {
    Thread thread = new Thread(task, "DictionaryServer");
    thread.setDaemon(true);
    thread.start();
  }

  private void accept() {
    while (true) {
      Socket client;
      try {
        client = socket.accept();
      } catch (IOException e) {
        // The server is closed.
        return;
      }
      start(() -> {
        try (Socket connection = client) {
          respond(connection);
        } catch (IOException e) {
          // The client left.
        }
      });
    }
  }

  private void respond(Socket client) throws IOException {
    BufferedReader request =
        new BufferedReader(
            new InputStreamReader(client.getInputStream(), StandardCharsets.US_ASCII));
    // "GET /<name> HTTP/1.1", and then the headers, up to an empty line.
    String name = request.readLine().split(" ")[1].substring(1);
    while (!request.readLine().isEmpty()) {}
    Answer answer = this.answer;
    requests.add(name);

    OutputStream response = client.getOutputStream();
    if (answer == Answer.NOT_FOUND) {
      sendHead(response, "404 Not Found", 0);
      return;
    }
    byte[] body =
        answer == Answer.PAGE ? "<html></html>".getBytes(StandardCharsets.US_ASCII) : read();
    boolean isWhole = answer != Answer.HALF;
    sendHead(response, "200 OK", body.length);
    response.write(body, 0, isWhole ? body.length : body.length / 2);
  }

  private static void sendHead(OutputStream response, String status, int length)
      throws IOException {
    String head =
        "HTTP/1.1 " + status + "\r\nContent-Length: " + length + "\r\nConnection: close\r\n\r\n";
    response.write(head.getBytes(StandardCharsets.US_ASCII));
  }

  private byte[] read() throws IOException {
    ByteArrayOutputStream bytes = new ByteArrayOutputStream();
    try (InputStream archive = assets.open("lindera-ipadic.zip")) {
      byte[] buffer = new byte[64 * 1024];
      for (int count = archive.read(buffer); count >= 0; count = archive.read(buffer)) {
        bytes.write(buffer, 0, count);
      }
    }
    return bytes.toByteArray();
  }
}
