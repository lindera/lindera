package dev.lindera;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;

import java.nio.charset.StandardCharsets;
import org.junit.jupiter.api.Test;

/** How the failures and the panics of the native library reach Java. */
class ErrorTest {
  private static byte[] utf8(String text) {
    return text.getBytes(StandardCharsets.UTF_8);
  }

  @Test
  void eachCodeOfTheLibraryIsAKind() {
    LinderaException.Kind[] kinds = {
      LinderaException.Kind.INVALID_ARGUMENT,
      LinderaException.Kind.DICTIONARY,
      LinderaException.Kind.BUILD,
      LinderaException.Kind.IO,
      LinderaException.Kind.PARSE,
      LinderaException.Kind.VALIDATION,
      LinderaException.Kind.RUNTIME,
      LinderaException.Kind.PANIC,
    };
    for (int code = 1; code <= kinds.length; code++) {
      int failing = code;
      LinderaException e =
          assertThrows(
              LinderaException.class, () -> Native.testFail(failing, utf8("失敗 " + failing)));
      assertEquals(kinds[code - 1], e.kind());
      assertEquals("失敗 " + code, e.getMessage());
    }
    // A code the Java library does not know.
    LinderaException e =
        assertThrows(LinderaException.class, () -> Native.testFail(99, utf8("unknown")));
    assertEquals(LinderaException.Kind.RUNTIME, e.kind());
  }

  @Test
  void aPanicIsAnExceptionOfItsOwnKind() {
    // A formatted message, as panic!("{x}") makes it.
    LinderaException e =
        assertThrows(LinderaException.class, () -> Native.testPanic(utf8("boom 東京 1")));
    assertEquals(LinderaException.Kind.PANIC, e.kind());
    assertEquals("Rust panic: boom 東京 1", e.getMessage());
    // The library goes on after a panic.
    assertEquals(Lindera.packageVersion(), Lindera.version());
  }

  @Test
  void textThatIsNotUtf8IsAnInvalidArgument() {
    LinderaException e =
        assertThrows(
            LinderaException.class,
            () -> Native.testFail(1, new byte[] {(byte) 0xe8, (byte) 0xaa}));
    assertEquals(LinderaException.Kind.INVALID_ARGUMENT, e.kind());
    assertEquals(true, e.getMessage().startsWith("message is not UTF-8"), e.getMessage());
  }
}
