# Dictionaries in an App

The AAR has no dictionary. An app gets one of the [pre-built dictionaries](https://github.com/lindera/lindera/releases) in one of two ways, and in both it loads the dictionary with `Dictionary.load` and the path of a directory:

| | From the assets | From a release |
| --- | --- | --- |
| The dictionary is there | When the app is installed | After a download, the first time |
| The app is larger by, for IPADIC | About 10.5 MB | Nothing |
| The app needs | A copy to its files | The permission `android.permission.INTERNET`, and a copy to its files |

IPADIC takes 47.5 MB in the files of the app either way.

Use the dictionary of the version of the library: a dictionary is in the format of the version of Lindera it was built with, which another version may not read.

## Why by a path

`Dictionary.load` maps the files of the dictionary into memory, so the system reads the parts that are used, and takes them back when it needs the memory. On an emulator of Android 8.0, an IPADIC that is loaded took 3.6 MiB of memory, and 16.9 MiB after a novel of 69,672 tokens; the same dictionary read into memory took 49.1 MiB. The files must stay as they are while the dictionary is in use.

## Where to put it

`Context.getNoBackupFilesDir()` is the directory for it. The system may remove the files of `getCacheDir()` at any time, and copies those of `getFilesDir()` to the backup of the user, which takes 25 MB for an app.

## From the assets

Extract the archive of the dictionary into the assets of the app, `src/main/assets/`, so that they have the directory `lindera-ipadic`:

```bash
curl -LO https://github.com/lindera/lindera/releases/download/v<version>/lindera-ipadic-<version>.zip
unzip lindera-ipadic-<version>.zip -d app/src/main/assets
```

An asset is a part of the package of the app, and not a file, so the app copies the dictionary to its files once:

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

They are files too: copy them out of the assets in the same way, and give their paths to `setUserDictionary`, or to the filter `japanese_dependency`.
