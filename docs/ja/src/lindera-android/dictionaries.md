# アプリで使う辞書

AAR に辞書は入っていません。アプリは[ビルド済みの辞書](https://github.com/lindera/lindera/releases)を次の 2 つの方法のどちらかで用意し、どちらの場合も `Dictionary.load` にディレクトリのパスを渡して読み込みます。

| | assets から | リリースから |
| --- | --- | --- |
| 辞書が使えるとき | アプリをインストールしたとき | 初回のダウンロードの後 |
| アプリが大きくなる量（IPADIC） | 約 10.5 MB | なし |
| アプリに要るもの | ファイルへの写し | 権限 `android.permission.INTERNET` と、ファイルへの写し |

どちらの場合も、IPADIC はアプリのファイルとして 47.5 MB を使います。

辞書は、ライブラリと同じ版のものを使ってください。辞書の形式はビルドした Lindera の版のもので、別の版では読めないことがあります。

## パスで読み込む理由

`Dictionary.load` は辞書のファイルをメモリに写像します。システムは使う部分だけを読み、メモリが足りなくなれば手放します。Android 8.0 のエミュレーターでは、読み込んだ IPADIC が使うメモリは 3.6 MiB で、69,672 トークンの小説をトークナイズした後は 16.9 MiB でした。同じ辞書を全部メモリに読むと 49.1 MiB でした。辞書を使っている間は、ファイルを変えないでください。

## 置き場所

置き場所には `Context.getNoBackupFilesDir()` を使います。`getCacheDir()` のファイルは、システムがいつでも消すことがあります。`getFilesDir()` のファイルは、アプリごとに 25 MB までのユーザーのバックアップに写されます。

## assets から

辞書のアーカイブをアプリの assets（`src/main/assets/`）に展開し、ディレクトリ `lindera-ipadic` がある状態にします。

```bash
curl -LO https://github.com/lindera/lindera/releases/download/v<version>/lindera-ipadic-<version>.zip
unzip lindera-ipadic-<version>.zip -d app/src/main/assets
```

assets はアプリのパッケージの一部で、ファイルではないので、アプリは辞書を 1 回だけファイルに写します。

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

アプリを更新しても、ファイルは残ります。別の版の辞書に替えるときは、assets のディレクトリを `lindera-ipadic-<version>` のような別の名前にし、古いものをファイルから消してください。

## リリースから

ライブラリはダウンロードしません。アプリが、通信に使っているものでダウンロードします。[例のアプリ](https://github.com/lindera/lindera/tree/main/lindera-android/example)は、ほかのライブラリを使わずに行います。[`DictionaryStore.kt`](https://github.com/lindera/lindera/blob/main/lindera-android/example/src/main/kotlin/dev/lindera/example/DictionaryStore.kt) は、辞書のアーカイブを `HttpURLConnection` でダウンロードしながら展開し、揃ってからディレクトリに名前を付けるので、途中で切れたダウンロードが半端な辞書を残すことはありません。展開する部分は次のとおりです。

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

## ネイティブライブラリの中の辞書

[ソースからビルドした](./installation.md#ソースから) AAR には辞書を埋め込めます。アプリは写さずに `embedded://ipadic` で読み込みます。ライブラリは、ABI ごとに辞書の分だけ大きくなります。

## ユーザー辞書と係り受けのモデル

どちらもファイルです。同じように assets から写し、そのパスを `setUserDictionary` やフィルター `japanese_dependency` に渡します。
