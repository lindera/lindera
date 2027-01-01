# Dictionaries in an App

The AAR has no dictionary. An app gets one of the [pre-built dictionaries](https://github.com/lindera/lindera/releases) in one of three ways:

| | Copied from the assets | Loaded from the assets | Downloaded from a release |
| --- | --- | --- | --- |
| The dictionary is there | When the app is installed | When the app is installed | After a download, the first time |
| The package of the app is larger by, for IPADIC | About 10.5 MB | About 10.5 MB | Nothing |
| The files of the app take, for IPADIC | 47.5 MB | Nothing | 47.5 MB |
| The app loads it with | `Dictionary.load`, by its path | `Dictionary.loadFromBytes`, into memory | `Dictionary.load`, by its path |
| The permission the app needs | None | None | `android.permission.INTERNET` |

Use the dictionary of the version of the library: a dictionary is in the format of the version of Lindera it was built with, which another version may not read.

## Which to take

Load the dictionary by its path, from the files of the app, unless the space on the device matters more than the memory.

`Dictionary.load` maps the files of the dictionary into memory, so the system reads the parts that are used, and takes them back when it needs the memory. The files must stay as they are while the dictionary is in use. A dictionary of `Dictionary.loadFromBytes` is in the memory of the app as a whole, and the app reads it from its package at every start. For IPADIC 7.5.0:

| | Copied once, and loaded by its path | Loaded from the assets |
| --- | --- | --- |
| Time to load, the first start | 84 ms, with the copy | 109 ms |
| Time to load, every later start | 1 ms | 109 ms |
| Memory, right after the load | Less than 1 MiB | 96 MiB, until the garbage collector frees the contents |
| Memory, after a novel of 69,672 tokens | 4 MiB | 49 MiB |
| Limit of the Java heap that the load needs | Any | 80 MB |
| Space on the device | 58 MB | 10.5 MB |

The times and the memory are medians of 7 runs on an emulator of API level 37 (x86_64) on a PC; a phone takes longer. The memory is what the app has more than before the load and the system cannot take back (private dirty); for the copy, it is that of a later start.

Loading from the assets suits a dictionary of about the size of IPADIC. It also leaves no copy to replace when an update of the app brings another version of the dictionary.

## Where to put it

`Context.getNoBackupFilesDir()` is the directory for a dictionary that is copied or downloaded. The system may remove the files of `getCacheDir()` at any time, and copies those of `getFilesDir()` to the backup of the user, which takes 25 MB for an app.

## From the assets

Extract the archive of the dictionary into the assets of the app, `src/main/assets/`, so that they have the directory `lindera-ipadic`:

```bash
curl -LO https://github.com/lindera/lindera/releases/download/v<version>/lindera-ipadic-<version>.zip
unzip lindera-ipadic-<version>.zip -d app/src/main/assets
```

An asset is a part of the package of the app, and not a file, so `Dictionary.load` cannot take one.

### With a copy

The app copies the dictionary to its files once, and gives the path of the copy to `Dictionary.load`:

```kotlin
/** Copies a dictionary from the assets of the app to its files, once, and returns its directory. */
fun dictionaryOfAssets(context: Context, name: String): File {
    val directory = File(context.noBackupFilesDir, name)
    if (!directory.exists()) {
        val files = context.assets.list(name)!!
        check(files.isNotEmpty()) { "The assets have no directory $name" }
        // It gets its name when it is complete.
        val part = File(context.noBackupFilesDir, "$name.part")
        part.deleteRecursively()
        check(part.mkdirs())
        for (file in files) {
            context.assets.open("$name/$file").use { input ->
                File(part, file).outputStream().use { output -> input.copyTo(output) }
            }
        }
        check(part.renameTo(directory))
    }
    return directory
}
```

An update of the app keeps its files. When the app gets a dictionary of another version, give its directory in the assets another name, such as `lindera-ipadic-<version>`, and remove the old one from the files.

### Without a copy

This way needs a release after 7.5.0. The app reads the files of the dictionary from its assets, and gives their contents to `Dictionary.loadFromBytes`:

```kotlin
/** Loads a dictionary from the assets of the app into memory, without a copy in its files. */
fun loadDictionaryOfAssets(context: Context, name: String): Dictionary {
    val files =
        context.assets.list(name)!!.associateWith { file ->
            context.assets.open("$name/$file").use { it.readBytes() }
        }
    return Dictionary.loadFromBytes(files)
}
```

The function takes the place of both `dictionaryOfAssets` and `Dictionary.load`. A tokenizer takes the dictionary as any other.

The contents of all the files are in the Java heap until they are loaded. Android limits the heap of an app, and `ActivityManager.getMemoryClass()` gives the limit in megabytes: 192 on the emulator of API level 37. An app that needs more ends with an `OutOfMemoryError`. IPADIC (47.5 MB) loads with a limit of 80 MB, and not with 72 MB. With 192 MB, ko-dic (85.6 MB) loads, and JUMANDIC (130.8 MB) and UniDic (199.3 MB) do not: copy a dictionary of that size.

## From a release

The library does not download: the app does, with what it uses for its requests. The [example](https://github.com/lindera/lindera/tree/main/lindera-android/example) needs no other library for it. Its [`DictionaryStore.kt`](https://github.com/lindera/lindera/blob/main/lindera-android/example/src/main/kotlin/dev/lindera/example/DictionaryStore.kt) downloads the archive of a dictionary with `HttpURLConnection` and extracts it on the way, into a directory that gets its name when it is complete, so that a download that breaks off leaves no half of a dictionary. The part that extracts:

```kotlin
fun unzip(archive: InputStream, directory: File) {
    val root = directory.canonicalFile
    val zip = ZipInputStream(archive)
    while (true) {
        val entry = zip.nextEntry ?: break
        val file = root.resolve(entry.name).canonicalFile
        if (!file.startsWith(root)) {
            throw IOException("${entry.name} is outside of the directory")
        }
        if (entry.isDirectory) {
            file.mkdirs()
        } else {
            file.parentFile?.mkdirs()
            file.outputStream().use { zip.copyTo(it) }
        }
    }
}
```

## A dictionary in the native library

An AAR [built from the sources](./installation.md#from-the-sources) can embed a dictionary, which the app then loads as `embedded://ipadic`, with no copy. Its library is larger by the dictionary for each ABI.

## User dictionaries and dependency models

A user dictionary is small, and needs no copy. `UserDictionary.loadFromBytesFor` loads the content of a CSV file, such as the asset `name`, for a `dictionary` that is loaded in either way:

```kotlin
val csv = context.assets.open(name).use { it.readBytes() }
val tokenizer =
    UserDictionary.loadFromBytesFor(csv, dictionary).use { words ->
        TokenizerBuilder().use { builder ->
            builder.setDictionary(dictionary).setUserDictionary(words).build()
        }
    }
```

`UserDictionary.loadBinFromBytes` loads that of a `.bin` file. Both methods need a release after 7.5.0. With 7.5.0, copy the file out of the assets in the same way as a dictionary, and give its path to `setUserDictionary`.

A dependency model is given by its path: copy it out of the assets in the same way as a dictionary, and give the path to the filter `japanese_dependency`.
