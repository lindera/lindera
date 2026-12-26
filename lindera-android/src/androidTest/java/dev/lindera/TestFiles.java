package dev.lindera;

import android.content.Context;
import android.content.res.AssetManager;
import androidx.test.platform.app.InstrumentationRegistry;
import java.io.File;
import java.io.IOException;
import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import org.jspecify.annotations.Nullable;

/**
 * What the tests share: IPADIC and the files of the repository, which are assets of the app of the
 * tests (build.gradle.kts), in a directory the tests can write to.
 */
final class TestFiles {
  private static @Nullable Path dictionary;

  private TestFiles() {}

  /** The assets of the app of the tests. */
  private static AssetManager assets() {
    return InstrumentationRegistry.getInstrumentation().getContext().getAssets();
  }

  /** A new directory in the files of the app. */
  static Path directory() throws IOException {
    Context context = InstrumentationRegistry.getInstrumentation().getTargetContext();
    return Files.createTempDirectory(context.getCacheDir().toPath(), "test");
  }

  /** An asset, such as {@code seed.csv}, copied to a file of a directory. */
  static Path file(Path directory, String name) throws IOException {
    Path file = directory.resolve(new File(name).getName());
    try (InputStream in = assets().open(name)) {
      Files.copy(in, file);
    }
    return file;
  }

  /** The directory of IPADIC, copied out of the assets once for all tests. */
  static synchronized Path dictionary() throws IOException {
    Path copied = dictionary;
    if (copied == null) {
      copied = Files.createDirectory(directory().resolve("lindera-ipadic"));
      for (String name : assets().list("lindera-ipadic")) {
        file(copied, "lindera-ipadic/" + name);
      }
      dictionary = copied;
    }
    return copied;
  }

  /** A builder of a tokenizer with IPADIC, by its path. */
  static TokenizerBuilder builder() throws IOException {
    return new TokenizerBuilder().setDictionary(dictionary().toString());
  }
}
