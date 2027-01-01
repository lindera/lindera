# lindera-java

The Java binding of [Lindera](https://github.com/lindera/lindera), a morphological analysis engine for CJK text: the jar `dev.lindera:lindera`, for Java, Kotlin and the other languages of the JVM.

The binding is experimental. It has what the C API of Lindera has: tokenizing (with modes, user dictionaries and filters, which can also be applied on their own; the tokens, the surfaces alone, the N best tokenizations, and several texts in one call), the metadata and the schema of a dictionary, the building of dictionaries, and training (of a dictionary, and of a dependency model). The jar is on Maven Central from 7.4.0.

## The directory

- `Cargo.toml` and `src/*.rs`: the crate `lindera-java`, the JNI layer, which the [jni](https://github.com/jni-rs/jni-rs) crate binds to `lindera-binding`. Its library, `liblindera_java.so` (`.dylib` on macOS, `lindera_java.dll` on Windows), is what the Java library loads.
- `pom.xml`, `src/main/java`, `src/desktop/java` and `src/main/java-templates`: the Java library, the package `dev.lindera`, which Maven builds with the Maven Wrapper (`mvnw`). The Android library, [`lindera-android`](../lindera-android), compiles `src/main/java` too, and has its own versions of the classes of `src/desktop/java`.
- `src/test/java` and `src/test/kotlin`: the tests, in Java and in Kotlin.
- `examples/tokenize`: the example of the Quick Start.
- `examples/embed`: a program that has a dictionary in the resources of its jar.

## Usage

```java
import dev.lindera.Token;
import dev.lindera.Tokenizer;
import dev.lindera.TokenizerBuilder;

try (TokenizerBuilder builder = new TokenizerBuilder().setDictionary("/path/to/lindera-ipadic");
    Tokenizer tokenizer = builder.build()) {
  for (Token token : tokenizer.tokenize("関西国際空港限定トートバッグ")) {
    System.out.println(token.surface() + "\t" + String.join(",", token.details()));
  }
}
```

On Java 24 and later, run the program with `--enable-native-access=ALL-UNNAMED`, or the JVM warns when the native library is loaded. The whole program is `examples/tokenize/Tokenize.java`.

A program can also have the files of the directory in the resources of its jar, and load the dictionary from them with `Dictionary.loadFromBytes` (in a release after 7.5.0), as `examples/embed/Embed.java` does. See [Dictionaries in memory](https://lindera.github.io/lindera/lindera-java/dictionary_management.html#dictionaries-in-memory).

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
