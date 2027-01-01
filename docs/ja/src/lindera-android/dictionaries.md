# アプリで使う辞書

AAR に辞書は入っていません。アプリは[ビルド済みの辞書](https://github.com/lindera/lindera/releases)を、次の 3 つの方法のどれかで用意します。

| | assets から写す | assets から直接読み込む | リリースからダウンロードする |
| --- | --- | --- | --- |
| 辞書が使えるとき | アプリをインストールしたとき | アプリをインストールしたとき | 初回のダウンロードの後 |
| アプリのパッケージが大きくなる量（IPADIC） | 約 10.5 MB | 約 10.5 MB | なし |
| アプリのファイルが使う量（IPADIC） | 47.5 MB | なし | 47.5 MB |
| 読み込むメソッド | `Dictionary.load`（パスを渡す） | `Dictionary.loadFromBytes`（メモリに読み込む） | `Dictionary.load`（パスを渡す） |
| アプリに要る権限 | なし | なし | `android.permission.INTERNET` |

辞書は、ライブラリと同じバージョンのものを使ってください。辞書の形式はビルドした Lindera のバージョンのもので、別のバージョンでは読めないことがあります。

## どれを使うか

端末の容量をメモリより優先したいときを除き、辞書をアプリのファイルに置き、パスで読み込んでください。

`Dictionary.load` は辞書のファイルをメモリに写像します。システムは使う部分だけを読み、メモリが足りなくなれば手放します。辞書を使っている間は、ファイルを変えないでください。`Dictionary.loadFromBytes` で読み込んだ辞書は、全体がアプリのメモリに載ります。アプリは、起動するたびにパッケージから辞書を読みます。IPADIC 7.5.0 では次のようになります。

| | 1 回写して、パスで読み込む | assets から直接読み込む |
| --- | --- | --- |
| 読み込みの時間（初回の起動） | 84 ms（写す時間を含む） | 109 ms |
| 読み込みの時間（2 回目からの起動） | 1 ms | 109 ms |
| メモリ（読み込んだ直後） | 1 MiB 未満 | 96 MiB（ガベージコレクターがファイルの中身を回収するまで） |
| メモリ（69,672 トークンの小説をトークナイズした後） | 4 MiB | 49 MiB |
| 読み込みに要る Java のヒープの上限 | 制限なし | 80 MB |
| 端末で使う容量 | 58 MB | 10.5 MB |

時間とメモリは、PC で動かした API レベル 37（x86_64）のエミュレーターで 7 回測った中央値です。スマートフォンではもっと時間がかかります。メモリは、読み込む前からの増加のうち、システムが手放せない分（private dirty）です。写す方法のメモリは、2 回目からの起動の値です。

assets から直接読み込む方法が向くのは、IPADIC ほどの大きさの辞書です。この方法には、アプリの更新で辞書のバージョンが変わっても、置き換える写しが無いという利点もあります。

## 置き場所

写した辞書やダウンロードした辞書の置き場所には、`Context.getNoBackupFilesDir()` を使います。`getCacheDir()` のファイルは、システムがいつでも消すことがあります。`getFilesDir()` のファイルは、アプリごとに 25 MB までのユーザーのバックアップに写されます。

## assets から

辞書のアーカイブをアプリの assets（`src/main/assets/`）に展開し、ディレクトリ `lindera-ipadic` がある状態にします。

```bash
curl -LO https://github.com/lindera/lindera/releases/download/v<version>/lindera-ipadic-<version>.zip
unzip lindera-ipadic-<version>.zip -d app/src/main/assets
```

assets はアプリのパッケージの一部で、ファイルではないので、`Dictionary.load` には渡せません。

### 写して読み込む

アプリは辞書を 1 回だけファイルに写し、写した先のパスを `Dictionary.load` に渡します。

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

アプリを更新しても、ファイルは残ります。別のバージョンの辞書に替えるときは、assets のディレクトリを `lindera-ipadic-<version>` のような別の名前にし、古いものをファイルから消してください。

### 写さずに読み込む

この方法には、7.5.0 より後のリリースが必要です。アプリは辞書のファイルを assets から読み、その中身を `Dictionary.loadFromBytes` に渡します。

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

この関数 1 つが、`dictionaryOfAssets` と `Dictionary.load` の代わりになります。読み込んだ辞書は、ほかの辞書と同じようにトークナイザーに渡せます。

読み込みが終わるまで、すべてのファイルの中身が Java のヒープに載ります。Android はアプリのヒープに上限を設けていて、`ActivityManager.getMemoryClass()` がその値をメガバイトで返します。API レベル 37 のエミュレーターでは 192 です。上限を超えると `OutOfMemoryError` になります。IPADIC（47.5 MB）は、上限が 80 MB なら読み込め、72 MB では読み込めません。上限が 192 MB のとき、ko-dic（85.6 MB）は読み込めますが、JUMANDIC（130.8 MB）と UniDic（199.3 MB）は読み込めません。この大きさの辞書は、写して読み込んでください。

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

ユーザー辞書は小さいので、写す必要はありません。`UserDictionary.loadFromBytesFor` は、CSV ファイル（次の例では assets の `name`）の中身を、読み込んだ辞書 `dictionary` に合わせて読み込みます。`dictionary` は、どちらの方法で読み込んだものでもかまいません。

```kotlin
val csv = context.assets.open(name).use { it.readBytes() }
val tokenizer =
    UserDictionary.loadFromBytesFor(csv, dictionary).use { words ->
        TokenizerBuilder().use { builder ->
            builder.setDictionary(dictionary).setUserDictionary(words).build()
        }
    }
```

`.bin` ファイルの中身は、`UserDictionary.loadBinFromBytes` で読み込みます。どちらのメソッドにも、7.5.0 より後のリリースが必要です。7.5.0 では、辞書と同じようにファイルを assets から写し、そのパスを `setUserDictionary` に渡してください。

係り受けのモデルは、パスで渡します。辞書と同じように assets から写し、そのパスをフィルター `japanese_dependency` に渡してください。
