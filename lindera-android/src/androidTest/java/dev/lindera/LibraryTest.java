package dev.lindera;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertThrows;
import static org.junit.Assert.assertTrue;

import android.os.Process;
import androidx.test.ext.junit.runners.AndroidJUnit4;
import androidx.test.platform.app.InstrumentationRegistry;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import org.junit.Test;
import org.junit.runner.RunWith;

/**
 * The library as a whole on a device: it loads, with every native method, and its failures are
 * Java's. (What does not depend on the platform is tested by lindera-java.)
 */
@RunWith(AndroidJUnit4.class)
public class LibraryTest {
  private static byte[] utf8(String text) {
    return text.getBytes(StandardCharsets.UTF_8);
  }

  @Test
  public void theLibraryLoadsWithTheVersionOfTheJavaLibrary() {
    assertEquals(Version.VERSION, Lindera.version());
    assertEquals(Version.VERSION, Lindera.packageVersion());
  }

  /** The ABI is the one that scripts/test_lindera_android.sh names: a device can run several. */
  @Test
  public void theLibraryIsOfTheAbiOfTheRun() {
    String abi = InstrumentationRegistry.getArguments().getString("abi");
    if (abi != null) {
      assertEquals(abi, abi.contains("64"), Process.is64Bit());
      String directory =
          InstrumentationRegistry.getInstrumentation()
              .getTargetContext()
              .getApplicationInfo()
              .nativeLibraryDir;
      String expected = abi.startsWith("arm64") ? "arm64" : abi.startsWith("arm") ? "arm" : abi;
      assertTrue(directory, directory.endsWith("/" + expected));
    }
  }

  @Test
  public void theFeaturesOfTheLibrary() {
    // Those of the release, and those that build.gradle.kts adds for the tests.
    for (String feature : new String[] {"train", "dependency", "test-hooks", "embed-ipadic"}) {
      assertTrue(feature, Lindera.hasFeature(feature));
    }
  }

  @Test
  public void everyNativeMethodOfJavaIsRegistered() {
    int declared = 0;
    for (Method method : Native.class.getDeclaredMethods()) {
      if (Modifier.isNative(method.getModifiers())) {
        declared++;
      }
    }
    assertEquals(declared, Native.registeredCount());
  }

  /** The stderr of an app is discarded, so the warnings go to the log. */
  @Test
  public void aMistakeInAConfigurationIsInTheLog() throws Exception {
    String key = "token_filter_" + System.nanoTime();
    for (int i = 0; i < 2; i++) {
      TokenizerBuilder.fromConfig("{\"" + key + "\": []}").close();
    }
    String expected =
        "Warning: unknown key `"
            + key
            + "` in the tokenizer configuration, which takes `segmenter`, `character_filters` and"
            + " `token_filters`; it is ignored, and will be an error in v8.0.0";
    // The log takes a line at once and shows it a little later. An app reads its own lines.
    List<String> lines = new ArrayList<>();
    for (int i = 0; i < 50 && lines.isEmpty(); i++) {
      Thread.sleep(100);
      java.lang.Process logcat =
          new ProcessBuilder("logcat", "-d", "-v", "tag", "-s", "lindera:W").start();
      try (BufferedReader reader =
          new BufferedReader(
              new InputStreamReader(logcat.getInputStream(), StandardCharsets.UTF_8))) {
        for (String line = reader.readLine(); line != null; line = reader.readLine()) {
          if (line.contains(key)) {
            lines.add(line);
          }
        }
      }
    }
    assertEquals(Collections.singletonList("W/lindera : " + expected), lines);
  }

  @Test
  public void aFailureOfTheLibraryIsAnException() {
    LinderaException error =
        assertThrows(LinderaException.class, () -> Native.testFail(1, utf8("失敗")));
    assertEquals(LinderaException.Kind.INVALID_ARGUMENT, error.kind());
    assertEquals("失敗", error.getMessage());
  }

  @Test
  public void aPanicOfTheLibraryIsAnExceptionOfTheKindPanic() {
    LinderaException error =
        assertThrows(LinderaException.class, () -> Native.testPanic(utf8("boom")));
    assertEquals(LinderaException.Kind.PANIC, error.kind());
    assertEquals("Rust panic: boom", error.getMessage());
    // The library is still usable.
    assertEquals(Version.VERSION, Lindera.version());
  }
}
