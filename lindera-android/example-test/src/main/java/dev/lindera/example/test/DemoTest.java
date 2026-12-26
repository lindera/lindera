package dev.lindera.example.test;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertNotNull;
import static org.junit.Assert.assertTrue;

import android.content.Context;
import android.content.Intent;
import androidx.test.ext.junit.runners.AndroidJUnit4;
import androidx.test.platform.app.InstrumentationRegistry;
import androidx.test.uiautomator.By;
import androidx.test.uiautomator.BySelector;
import androidx.test.uiautomator.UiDevice;
import androidx.test.uiautomator.UiObject2;
import androidx.test.uiautomator.Until;
import dev.lindera.example.test.DictionaryServer.Answer;
import java.io.IOException;
import org.junit.After;
import org.junit.Before;
import org.junit.Test;
import org.junit.runner.RunWith;

/** The example, as R8 left it, used from outside: by what it shows and by touch. */
@RunWith(AndroidJUnit4.class)
public class DemoTest {
  private static final String APP = "dev.lindera.example";

  /** How long the dictionary may take to load, and the screen to change, in milliseconds. */
  private static final long TIMEOUT = 60_000;

  private final Context context = InstrumentationRegistry.getInstrumentation().getContext();
  private final UiDevice device =
      UiDevice.getInstance(InstrumentationRegistry.getInstrumentation());

  private DictionaryServer server;

  @Before
  public void start() throws IOException {
    server = new DictionaryServer(context.getAssets());
    // Neither on the screen that the test before left, nor with its dictionary.
    device.executeShellCommand("pm clear " + APP);
  }

  @After
  public void stop() throws IOException {
    server.close();
  }

  private void open() {
    context.startActivity(
        new Intent(Intent.ACTION_MAIN)
            .setClassName(APP, APP + ".MainActivity")
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_CLEAR_TASK));
  }

  private UiObject2 find(BySelector selector) {
    UiObject2 found = device.wait(Until.findObject(selector.pkg(APP)), TIMEOUT);
    assertNotNull("the app does not show " + selector, found);
    return found;
  }

  private void assertShowsTheSample() {
    find(By.text("関西国際空港"));
    find(By.text("名詞,固有名詞,組織,*,*,*,関西国際空港,カンサイコクサイクウコウ,カンサイコクサイクーコー"));
    // 関西国際空港 / 限定 / トートバッグ / を / 買っ / た / 。
    assertTrue(find(By.res("statistics")).getText().startsWith("7 "));
  }

  @Test
  public void theDictionaryIsDownloadedOnce() throws IOException {
    open();
    assertShowsTheSample();
    assertEquals("the example is to be built with " + DictionaryServer.OPTION, 1, requests());
    server.close();
    device.executeShellCommand("am force-stop " + APP);
    open();
    assertShowsTheSample();
  }

  private int requests() {
    for (String name : server.requests()) {
      assertTrue(name, name.matches("lindera-ipadic-\\d+\\.\\d+\\.\\d+\\.zip"));
    }
    return server.requests().size();
  }

  @Test
  public void aTypedTextIsTokenizedAgain() {
    open();
    assertShowsTheSample();
    find(By.clazz("android.widget.EditText")).setText("東京都に住む");
    find(By.text("住む"));
    assertTrue(find(By.res("statistics")).getText().startsWith("4 "));
  }

  /** Half of a dictionary, a page (as of a network that asks to log in), or none is not kept. */
  @Test
  public void aDownloadThatFailsCanBeTriedAgain() {
    server.answer(Answer.HALF);
    open();
    for (Answer answer : new Answer[] {Answer.PAGE, Answer.NOT_FOUND, Answer.DICTIONARY}) {
      find(By.res("failed"));
      int before = requests();
      server.answer(answer);
      find(By.res("again")).click();
      assertTrue(device.wait(d -> requests() > before, TIMEOUT));
      device.waitForIdle();
    }
    assertShowsTheSample();
  }
}
