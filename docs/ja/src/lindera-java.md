# Lindera Java

Lindera Java は、Lindera 形態素解析エンジンの Java バインディングです。Maven Central のアーティファクト `dev.lindera:lindera` のパッケージ `dev.lindera` が、自前のネイティブライブラリを通して JNI で Lindera を呼び出します。Java、Kotlin などの JVM の言語から使えます。

> [!NOTE]
> このバインディングは作っている途中で（Issue 1542）、実験的です。今あるのは、ネイティブライブラリの読み込み、ライブラリの版と feature、例外です。トークナイズ、辞書、メタデータとスキーマ、辞書のビルド、学習は、[Lindera .NET](./lindera-dotnet.md) と同じく、これから足します。

## jar とネイティブライブラリ

jar は、バインディングのネイティブライブラリをプラットフォームごとに `dev/lindera/native/<os>-<arch>/` に持ち、プログラムが初めて Lindera を使うときに、動いているマシンのものを読み込みます（[インストール](./lindera-java/installation.md)）。ネイティブライブラリは、リポジトリのクレート `lindera-java` からビルドします。ほかのバインディングと同じ Rust のコードの上の JNI の層で、C の API は通りません。

jar の版は Lindera の版で、同じ版のネイティブライブラリを持ちます。Java 21 以降で動きます。

## バインディングの仕組み

### 読み込み

Lindera を初めて使うとき、jar からプラットフォームのネイティブライブラリを、版とライブラリの SHA-256 で名前を決めたディレクトリ（`java.io.tmpdir` の下か、システムプロパティ `dev.lindera.library.dir` の下）に写し、`System.load` で読み込みます。同じ中身の写しがすでにあれば、それをもう一度読み込みます。同時に起動したプログラムは 1 つの写しを共有し、使用中のライブラリを消せない Windows でも、起動のたびに写しが増えません。

Java 24 以降の JVM は、ネイティブアクセスを有効にしていないモジュールがライブラリを読み込むと警告します（[JEP 472](https://openjdk.org/jeps/472)）。jar をクラスパスに置くなら `--enable-native-access=ALL-UNNAMED`、モジュールパスに置くなら `--enable-native-access=dev.lindera`（jar は自動モジュール `dev.lindera`）で有効にします。実行可能な jar は、manifest に `Enable-Native-Access: ALL-UNNAMED` と書けます。

読み込めないライブラリは `UnsatisfiedLinkError` になり、そのライブラリと確かめることを文言に書きます。ネイティブライブラリの版が Java のライブラリの版と違うときは、ネイティブライブラリが読み込みを断り、それぞれの版を文言に書きます。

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
| `INCOMPATIBLE_LIBRARY` | 読み込んだライブラリが Java のライブラリのものではない |

ライブラリを呼ぶ前に Java で分かることは、Java の例外を投げます。null の引数は `NullPointerException`、対になっていないサロゲートを含む文字列（UTF-8 にできない）は `IllegalArgumentException`、閉じたオブジェクトは `IllegalStateException` です。

### null

パッケージは `@NullMarked`（[JSpecify](https://jspecify.dev/)）で、`@Nullable` の注釈がない型は null になりません。Kotlin はこの注釈を読むので、ライブラリの `String` は Kotlin の `String` になり、`String!` になりません。

## ドキュメント

- [インストール](./lindera-java/installation.md) -- jar の追加、プラットフォーム、自前のライブラリ
