# lindera-java

The Java binding of [Lindera](https://github.com/lindera/lindera), a morphological analysis engine for CJK text: the jar `dev.lindera:lindera`, for Java, Kotlin and the other languages of the JVM.

The binding is being built (Issue 1542), and is experimental. It has, so far, the loading of its native library, the versions and the features of the library, and the exceptions.

## The directory

- `Cargo.toml` and `src/*.rs`: the crate `lindera-java`, the JNI layer, which the [jni](https://github.com/jni-rs/jni-rs) crate binds to `lindera-binding`. Its library, `liblindera_java.so` (`.dylib` on macOS, `lindera_java.dll` on Windows), is what the Java library loads.
- `pom.xml`, `src/main/java` and `src/main/java-templates`: the Java library, the package `dev.lindera`, which Maven builds with the Maven Wrapper (`mvnw`).
- `src/test/java` and `src/test/kotlin`: the tests, in Java and in Kotlin.

## Usage

```java
import dev.lindera.Lindera;

public final class Main {
  public static void main(String[] args) {
    System.out.println("Lindera " + Lindera.version());
  }
}
```

On Java 24 and later, run the program with `--enable-native-access=ALL-UNNAMED`, or the JVM warns when the native library is loaded.

## Development

```bash
make test-lindera-java        # the JNI layer, the tests in Java and Kotlin, and the jar
make lint-lindera-java        # clippy and google-java-format
make format-lindera-java      # cargo fmt and google-java-format
make check-docs-lindera-java  # rustdoc and Javadoc
```

They need Java 21 or later; the Maven Wrapper fetches Maven.

## Documentation

See [Lindera Java](https://lindera.github.io/lindera/lindera-java.html) in the documentation of Lindera.

## License

MIT
