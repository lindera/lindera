# Lindera Java

Lindera Java は、Lindera 形態素解析エンジンの Java バインディングです。Maven Central のアーティファクト `dev.lindera:lindera` のパッケージ `dev.lindera` が、自前のネイティブライブラリを通して JNI で Lindera を呼び出します。Java、Kotlin などの JVM の言語から使えます。

> [!NOTE]
> このバインディングは実験的です。C の API と同じことができます。トークナイズ（ビルダーか読み込んだ辞書から、モード、ユーザー辞書、文字フィルター、トークンフィルターを使って。フィルターは単独でも適用できます。表層だけ、上位 N 個、複数のテキストを 1 回の呼び出しで、という形もあります）、辞書のメタデータとスキーマの読み書き、辞書のビルド、コーパスからの辞書の学習、係り受けのモデルの学習です。jar は、7.4.0 から Maven Central にあります。

## jar とネイティブライブラリ

jar は、バインディングのネイティブライブラリをプラットフォームごとに `dev/lindera/native/<os>-<arch>/` に持ち、プログラムが初めて Lindera を使うときに、動いているマシンのものを読み込みます（[インストール](./lindera-java/installation.md)）。ネイティブライブラリは、リポジトリのクレート `lindera-java` からビルドします。ほかのバインディングと同じ Rust のコードの上の JNI の層で、C の API は通りません。

jar の版は Lindera の版で、同じ版のネイティブライブラリを持ちます。Java 21 以降で動きます。

## バインディングの仕組み

### 読み込み

Lindera を初めて使うとき、jar からプラットフォームのネイティブライブラリを、版とライブラリの SHA-256 で名前を決めたディレクトリ（`java.io.tmpdir` の下か、システムプロパティ `dev.lindera.library.dir` の下）に写し、`System.load` で読み込みます。同じ中身の写しがすでにあれば、それをもう一度読み込みます。同時に起動したプログラムは 1 つの写しを共有し、使用中のライブラリを消せない Windows でも、起動のたびに写しが増えません。

Java 24 以降の JVM は、ネイティブアクセスを有効にしていないモジュールがライブラリを読み込むと警告します（[JEP 472](https://openjdk.org/jeps/472)）。jar をクラスパスに置くなら `--enable-native-access=ALL-UNNAMED`、モジュールパスに置くなら `--enable-native-access=dev.lindera`（jar は自動モジュール `dev.lindera`）で有効にします。実行可能な jar は、manifest に `Enable-Native-Access: ALL-UNNAMED` と書けます。

読み込めないライブラリは `UnsatisfiedLinkError` になり、そのライブラリと確かめることを文言に書きます。ネイティブライブラリの版が Java のライブラリの版と違うときは、ネイティブライブラリが読み込みを断り、それぞれの版を文言に書きます。

### 寿命

`Tokenizer`、`TokenizerBuilder`、`CharacterFilter`、`TokenFilter`、`Dictionary`、`UserDictionary`、`Metadata`、`Schema` はネイティブライブラリのメモリを持ち、`close` がそれを解放します。`AutoCloseable` なので、リソース付きの `try`（Kotlin では `use`）で閉じられます。閉じなかったものは、ガベージコレクターが到達できないと見つけたときに `Cleaner` が解放しますが、ガベージコレクターにはライブラリのメモリが見えないので、たくさん作るプログラムは閉じてください。`close` の後の呼び出しは `IllegalStateException` を投げ、2 回目の `close` は何もしません。

結果のトークンは Java の値です。文字フィルターが返す `FilteredText` も同じです。ライブラリの結果は `tokenize` が戻る前に解放されます。トークンの詳細（`details()`）は、最初に読まれたときに文字列になります。それまでのあいだ、トークンはそのテキストのトークンのバイト列を持ちます。このバイト列は、1 回の呼び出しのトークンで共有します。

### 位置

トークンの `start()` と `end()` は Java の文字列の添字（UTF-16 のコード単位）で、`byteStart()` と `byteEnd()` は、ライブラリが返す UTF-8 での位置です。`text.substring(token.start(), token.end())` は、トークナイズしたテキストの中でのトークンの範囲です。フィルターが表層を書き換えない限り、表層と一致します。文字フィルターが範囲を置き換えると、位置が文字の途中を指すことがあります。そのときは、始まりをその文字の先頭に、終わりをその文字の末尾に動かします。

`position()` はトークンの位置で、`positionLength()` はトークンがまたがる位置の数です。普通は 1 です。フィルター（`japanese_compound_word` など）が複数のトークンをまとめたトークンと、`korean_decompound` の `mixed` が部分と一緒に残す複合語では、それより大きくなります。

### スレッド

複数のスレッドが、1 つの `Tokenizer` で同時にトークナイズでき、その呼び出しは並列に動きます。ライブラリのトークナイザーは一度に 1 つの呼び出ししか受けないので、`Tokenizer` はその複製を持ちます。複製は辞書を共有します。空いた複製がない呼び出しが来ると複製を 1 つ作り、プロセッサの数（トークナイザーを作ったときの `Runtime.availableProcessors()`）まで増やします。それを超える呼び出しは、複製が空くのを待ちます。トークナイザーを閉じたときに動いている呼び出しは最後まで動き、複製を待っている呼び出しは `IllegalStateException` を投げます。

複数のテキストを 1 回でトークナイズするメソッド（`tokenizeBatch` など）は、ライブラリのスレッドで動きます。動くのは、そのスレッドを持つライブラリの最初のトークナイザーなので、1 つのトークナイザーの一括の処理は順番に動きます。

複数のスレッドが 1 つの `Dictionary`、`UserDictionary`、`Schema`、`CharacterFilter`、`TokenFilter` を同時に使えます。1 つの `TokenizerBuilder` や `Metadata` も共有でき、その呼び出しは順番に動きます。`Mode`、`Penalty`、設定の型は値で、ライブラリのものを持ちません。

### 版と feature

`Lindera.packageVersion()` は Java のライブラリの版で、`Lindera.version()` はプログラムが使っているネイティブライブラリの版です。ネイティブライブラリは、この 2 つが同じときだけ読み込まれます。

`Lindera.hasFeature` は、ネイティブライブラリがその feature つきでビルドされたかを返します（`"train"`、`"dependency"`、`"embed-ipadic"` など）。

```java
import dev.lindera.Lindera;

System.out.println(Lindera.version());
System.out.println(Lindera.hasFeature("train"));
```

### エラー

ライブラリの失敗は `LinderaException` になります。非検査例外で、失敗の種類（`kind()`）とライブラリの文言（`getMessage()`）を持ちます。

| 種類 | 意味 |
| --- | --- |
| `INVALID_ARGUMENT` | 引数が正しくない |
| `DICTIONARY` | 辞書が見つからない、読み込めない、解決できない |
| `BUILD` | トークナイザーなどを組み立てられない |
| `IO` | 入出力に失敗した |
| `PARSE` | データを解析・復号できない |
| `VALIDATION` | スキーマやレコードが正しくない |
| `RUNTIME` | ほかの種類に当たらない失敗と、ライブラリがその feature なしでビルドされたこと |
| `PANIC` | ライブラリが panic した（ライブラリの不具合） |
| `INCOMPATIBLE_LIBRARY` | 投げられない。バージョンの違うネイティブライブラリは、読み込むときに `UnsatisfiedLinkError` になる |

ライブラリを呼ぶ前に Java で分かることは、Java の例外を投げます。null の引数は `NullPointerException`、対になっていないサロゲートを含む文字列（UTF-8 にできない）と、JSON にできない引数の値は `IllegalArgumentException`、閉じたオブジェクトは `IllegalStateException` です。

### null

パッケージは `@NullMarked`（[JSpecify](https://jspecify.dev/)）で、`@Nullable` の注釈がない型は null になりません。Kotlin はこの注釈を読むので、ライブラリの `String` は Kotlin の `String` になり、`String!` になりません。

## ドキュメント

- [インストール](./lindera-java/installation.md) -- jar の追加、プラットフォーム、自前のライブラリ
- [クイックスタート](./lindera-java/quickstart.md) -- トークナイズするプログラム
- [トークナイザー API](./lindera-java/tokenizer_api.md) -- 辞書、モード、ビルダー、トークナイザー、トークン
- [辞書管理](./lindera-java/dictionary_management.md) -- 辞書のビルド、メモリからの読み込み、メタデータ、スキーマ
- [テキスト処理パイプライン](./lindera-java/text_processing_pipeline.md) -- 文字フィルターとトークンフィルター
- [学習](./lindera-java/training.md) -- コーパスからの辞書の学習と、係り受けのモデルの学習
