# Lindera Java

Lindera Java is the Java binding of the Lindera morphological analysis engine: the artifact `dev.lindera:lindera` on Maven Central, whose package `dev.lindera` calls Lindera through a native library of its own, with JNI. Java, Kotlin and the other languages of the JVM use it.

> [!NOTE]
> The binding is experimental. It has what the C API has: it tokenizes (with a builder or from a dictionary that is loaded, with modes, user dictionaries, character filters and token filters, which can also be applied on their own, and as the surfaces alone, the N best tokenizations, or several texts in one call), reads and writes the metadata and the schema of a dictionary, builds dictionaries, trains a dictionary from a corpus, and trains dependency models. The jar is on Maven Central from 7.4.0.

## The jar and the native library

The jar has the native library of the binding for each platform, in `dev/lindera/native/<os>-<arch>/`, and loads the one of the machine the program runs on when the program first uses Lindera ([Installation](./lindera-java/installation.md)). The native library is built from the crate `lindera-java` of the repository, a JNI layer over the same Rust code as the other bindings; it does not go through the C API.

The jar has the version of Lindera, and has the native library of that version. It needs Java 21 or later.

## How the binding works

### Loading

The first use of Lindera copies the native library of the platform out of the jar, into a directory named after its version and the SHA-256 of the library (under `java.io.tmpdir`, or the system property `dev.lindera.library.dir`), and loads it with `System.load`. A copy that is there already, with the same content, is loaded again: programs that start at the same time share it, and Windows, which cannot delete a library in use, does not keep a copy for each start.

On Java 24 and later, the JVM warns when a library is loaded by a module whose native access is not enabled ([JEP 472](https://openjdk.org/jeps/472)). A program enables it with `--enable-native-access=ALL-UNNAMED` when the jar is on the class path, or `--enable-native-access=dev.lindera` on the module path (the jar is the automatic module `dev.lindera`); an executable jar can say `Enable-Native-Access: ALL-UNNAMED` in its manifest.

A library that cannot be loaded is an `UnsatisfiedLinkError` that names the library and what to check. When the native library is not of the version of the Java library, it refuses to load and says which versions they are.

### Lifetimes

A `Tokenizer`, a `TokenizerBuilder`, a `CharacterFilter`, a `TokenFilter`, a `Dictionary`, a `UserDictionary`, a `Metadata` and a `Schema` hold memory of the native library, which `close` frees; they are `AutoCloseable`, so that `try` with resources (and `use` in Kotlin) closes them. One that is not closed is freed by a `Cleaner` when the garbage collector finds it unreachable, but the garbage collector does not see the memory of the library, so a program that makes many of them closes them. A call after `close` throws `IllegalStateException`, and a second `close` does nothing.

The tokens of a result are Java values, and so is the `FilteredText` a character filter gives: the result of the library is freed before `tokenize` returns. The details of a token (`details()`) are made strings when they are first read; until then the token keeps the bytes of the tokens of its text, which the tokens of one call share.

### Offsets

`start()` and `end()` of a token are indexes of the Java string (UTF-16 code units), and `byteStart()` and `byteEnd()` the offsets in its UTF-8, as the library gives them. `text.substring(token.start(), token.end())` is the range of the token in the text that was tokenized, which is its surface unless a filter rewrote the surface. A character filter that replaced a range can make an offset fall inside a character: the start is then moved to the start of that character, and the end to its end.

`position()` is the position of the token, and `positionLength()` the number of positions it spans: 1, or more for a token a filter merged from several (such as `japanese_compound_word`) and for a compound that `korean_decompound` keeps beside its parts (`mixed`).

### Threads

Threads may tokenize with one `Tokenizer` at the same time, and their calls run in parallel. A tokenizer of the library serves one call at a time, so the `Tokenizer` keeps copies of it, which share the dictionary: it makes one when a call finds none free, up to the number of processors (`Runtime.availableProcessors()` when the tokenizer was made), and a call beyond that waits for a copy. A call that runs when the tokenizer is closed finishes; a call that waits for a copy throws `IllegalStateException`.

The methods that tokenize several texts in one call (`tokenizeBatch` and the like) run on threads of the library, on the first tokenizer of the library, which keeps those threads, so the batches of one tokenizer take turns.

Threads may use one `Dictionary`, one `UserDictionary`, one `Schema`, one `CharacterFilter` and one `TokenFilter` at the same time. They may also share a `TokenizerBuilder` or a `Metadata`, whose calls take turns. A `Mode`, a `Penalty` and the options are values, which hold nothing of the library.

### Versions and features

`Lindera.packageVersion()` is the version of the Java library, and `Lindera.version()` the version of the native library the program runs with; the native library loads only when they are the same.

`Lindera.hasFeature` tells whether the native library was built with a feature (`"train"`, `"dependency"`, `"embed-ipadic"` and so on).

```java
import dev.lindera.Lindera;

System.out.println(Lindera.version());
System.out.println(Lindera.hasFeature("train"));
```

### Errors

A failure of the library is a `LinderaException`, an unchecked exception with the kind of the failure (`kind()`) and the message of the library (`getMessage()`):

| Kind | Meaning |
| --- | --- |
| `INVALID_ARGUMENT` | An argument is not valid |
| `DICTIONARY` | A dictionary could not be found, loaded or resolved |
| `BUILD` | A tokenizer or another component could not be built |
| `IO` | An input or output operation failed |
| `PARSE` | Data could not be parsed or decoded |
| `VALIDATION` | A schema or a record is not valid |
| `RUNTIME` | A failure of no other kind, and a feature the library was built without |
| `PANIC` | The library panicked, which is a bug of the library |
| `INCOMPATIBLE_LIBRARY` | Not thrown. A native library of another version is an `UnsatisfiedLinkError` when it is loaded |

What Java can tell before it calls the library throws the exceptions of Java: `NullPointerException` for a null argument, `IllegalArgumentException` for a string with a lone surrogate (which has no UTF-8) and for a value of a map of arguments that has no JSON, and `IllegalStateException` for an object that is closed.

### Null

The package is `@NullMarked` ([JSpecify](https://jspecify.dev/)): a type is non-null unless it is annotated `@Nullable`. Kotlin reads the annotations, so a `String` of the library is a `String` of Kotlin, not a `String!`.

## Documentation

- [Installation](./lindera-java/installation.md) -- Adding the jar, the platforms, and a library of one's own
- [Quick Start](./lindera-java/quickstart.md) -- A program that tokenizes
- [Tokenizer API](./lindera-java/tokenizer_api.md) -- The dictionary, the mode, the builder, the tokenizer and the tokens
- [Dictionary Management](./lindera-java/dictionary_management.md) -- Building dictionaries, loading them from memory, the metadata and the schema
- [Text Processing Pipeline](./lindera-java/text_processing_pipeline.md) -- Character filters and token filters
- [Training](./lindera-java/training.md) -- Training a dictionary from a corpus, and a dependency model
