# Lindera Android

Lindera Android is [Lindera Java](./lindera-java.md) for Android apps, in Kotlin or Java: the library `dev.lindera:lindera-android` on Maven Central, an AAR with the native library for each ABI of Android. It needs Android 8.0 (API level 26) or later.

> [!NOTE]
> The binding is experimental, as Lindera Java is.

## The same API as Lindera Java

The AAR is built from the sources of the jar `dev.lindera:lindera`, so it has the same package, `dev.lindera`, with the same classes and methods, and does all that the jar does: it tokenizes, with filters and user dictionaries, builds dictionaries, and trains. The chapter of Lindera Java describes them, and holds for Android too:

- [Tokenizer API](./lindera-java/tokenizer_api.md)
- [Dictionary Management](./lindera-java/dictionary_management.md)
- [Text Processing Pipeline](./lindera-java/text_processing_pipeline.md)
- [Training](./lindera-java/training.md)
- [Lifetimes, offsets, threads and errors](./lindera-java.md#how-the-binding-works)

## What differs on Android

- **Loading the native library**: Android finds it among the libraries of the app. The system properties and the environment variable that name a library or a directory on the desktop have no effect, and there is no native access to enable.
- **The dictionary**: an app has no directory with a dictionary until it makes one, from its assets or from a download. It can also load a dictionary from its assets without one. See [Dictionaries in an App](./lindera-android/dictionaries.md).
- **An object that is not closed**: Android has the `Cleaner` of Java only from API level 33, so the library has one of its own, which frees the object when the garbage collector finds it unreachable, as on the desktop.

The library does not use the network, and needs no permission.

## Documentation

- [Installation](./lindera-android/installation.md) -- Adding the library, the ABIs, R8, and building from the sources
- [Quick Start](./lindera-android/quickstart.md) -- Tokenizing in Kotlin and in Java
- [Dictionaries in an App](./lindera-android/dictionaries.md) -- A dictionary from the assets or from a release
