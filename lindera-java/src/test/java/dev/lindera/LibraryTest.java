package dev.lindera;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.util.Arrays;
import org.junit.jupiter.api.Test;

/** The library itself: its versions, its features, and the native methods it registers. */
class LibraryTest {
  @Test
  void theLibraryHasTheVersionOfThePackage() {
    assertEquals(Lindera.packageVersion(), Lindera.version());
    assertTrue(Lindera.packageVersion().matches("\\d+\\.\\d+\\.\\d+"), Lindera.packageVersion());
  }

  @Test
  void theFeaturesOfTheLibraryOfTheTests() {
    // scripts/test_lindera_java.sh builds the library with these.
    assertTrue(Lindera.hasFeature("embed-ipadic"));
    assertTrue(Lindera.hasFeature("train"));
    assertTrue(Lindera.hasFeature("dependency"));
    assertTrue(Lindera.hasFeature("test-hooks"));
    assertFalse(Lindera.hasFeature("no-such-feature"));
    assertFalse(Lindera.hasFeature(""));
    assertThrows(NullPointerException.class, () -> Lindera.hasFeature(nullString()));
    // A lone surrogate has no UTF-8: replacing it would ask about another name.
    assertThrows(IllegalArgumentException.class, () -> Lindera.hasFeature("train\ud800"));
  }

  @Test
  void everyNativeMethodOfJavaIsRegistered() {
    // A method that Java declares and the library does not register fails the load, which
    // registers the table of the library: the counts are the same when the two agree.
    long declared =
        Arrays.stream(Native.class.getDeclaredMethods())
            .map(Method::getModifiers)
            .filter(Modifier::isNative)
            .count();
    assertEquals(declared, Native.registeredCount());
  }

  /** A null that the compiler takes where the API declares a non-null string. */
  @SuppressWarnings("NullAway")
  static String nullString() {
    return null;
  }
}
