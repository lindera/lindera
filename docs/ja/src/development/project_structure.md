# プロジェクト構成

Lindera は複数のクレートで構成される Cargo ワークスペースとして組織されています。

## ディレクトリ構成

```text
lindera/
├── lindera-crf/            # CRF エンジン（pure Rust、no_std）
├── lindera-dictionary/     # 辞書ベースライブラリ
├── lindera-trainer/        # CRF ベースの辞書学習
├── lindera/                # ファサードクレート（lindera-segmenter と lindera-analysis を再エクスポート）。tests・examples・benches を含む
├── lindera-segmenter/      # 形態素分割ライブラリ（Segmenter API）
├── lindera-analysis/       # 分析チェーン（character/token filter・tokenizer）
├── lindera-dependency/     # 文節の係り受け解析
├── lindera-cli/            # CLI ツール
├── lindera-binding/        # 言語バインディングが共有するFFI非依存のヘルパー
├── lindera-ipadic/         # IPADIC 辞書（日本語）
├── lindera-ipadic-neologd/ # IPADIC NEologd 辞書（日本語）
├── lindera-unidic/         # UniDic 辞書（日本語）
├── lindera-unidic-cwj/     # UniDic CWJ 辞書（日本語）
├── lindera-unidic-csj/     # UniDic CSJ 辞書（日本語）
├── lindera-sudachidict/    # SudachiDict 辞書（日本語）
├── lindera-jumandic/       # JUMAN 辞書（日本語）
├── lindera-ko-dic/         # ko-dic 辞書（韓国語）
├── lindera-cc-cedict/      # CC-CEDICT 辞書（中国語）
├── lindera-jieba/          # Jieba 辞書（中国語）
├── lindera-c/              # C の API（cbindgen + cargo-c）
├── lindera-go/             # C の API の上の Go バインディング（cgo）
├── lindera-dotnet/         # C の API の上の .NET バインディング（P/Invoke）
├── lindera-java/           # Java バインディング（JNI）
├── lindera-android/        # lindera-java のソースから作る Android ライブラリ（Gradle + cargo-ndk）
├── lindera-python/         # Python バインディング（PyO3）
├── lindera-nodejs/         # Node.js バインディング（NAPI-RS）
├── lindera-ruby/           # Ruby バインディング（Magnus + rb-sys）
├── lindera-php/            # PHP バインディング（ext-php-rs）
├── lindera-wasm/           # WebAssembly バインディング（wasm-bindgen）
├── ci/                     # 公開 API の基準の一覧
├── scripts/                # ビルド・検査・リリース・ベンチマークのスクリプト
├── resources/              # テストリソースとサンプルデータ
└── docs/                   # ドキュメント（mdBook）
```

## クレートの説明

### コアクレート

#### `lindera-crf`

条件付き確率場（CRF）の pure Rust 実装です。`no_std` 環境をサポートします。高速なゼロコピーシリアライゼーションに `rkyv` を使用します。辞書学習で使用される統計学習エンジンを提供します。

#### `lindera-dictionary`

辞書のベースライブラリです。辞書の読み込み、ビルド、クエリ機能を提供します。

#### `lindera-trainer`

カスタム辞書作成のための CRF 学習パイプラインです。`lindera-dictionary` のランタイム型と `lindera-crf` エンジンの上に構築されています。通常は `lindera` facade の `train` feature 経由で利用します（`lindera::dictionary::trainer` として再エクスポート）。

| モジュール | 役割 |
| --- | --- |
| `config.rs` | 設定管理（種辞書、char.def、feature.def、rewrite.def） |
| `corpus.rs` | 学習コーパスの処理 |
| `feature_extractor.rs` | 素性テンプレートの解析と素性 ID 管理 |
| `feature_rewriter.rs` | MeCab 互換の素性書き換え（3セクション形式） |
| `model.rs` | 学習済みモデルの保存、シリアライゼーション、辞書出力 |

#### `lindera-segmenter`

形態素分割ライブラリです（v6 までは `lindera` として公開）。辞書クレートを統合し、`Segmenter` API を提供します。`dictionary` モジュールからは `lindera-dictionary` の生モジュール（`builder`・`core`・`loader`・`viterbi` など）も再エクスポートされます。

#### `lindera`

ファサードクレートで、Rust ユーザーが追加する唯一の依存です。`lindera-segmenter` の全モジュールを再エクスポートし、デフォルトで有効な `analysis` feature により `lindera-analysis` を `lindera::analysis` として提供します。このディレクトリには公開パスを検証する統合テスト・サンプル・ベンチマークも置かれています。

#### `lindera-analysis`

`lindera-segmenter` の上に構築されたLucene風の分析チェーンです（ファサード経由では `lindera::analysis` として利用します）。文字フィルタ、トークンフィルタ、およびそれらを `Segmenter` の周りで組み合わせる `Tokenizer` を提供します。

#### `lindera-dependency`

日本語の文節の係り受け解析です（[#1417](https://github.com/lindera/lindera/issues/1417)）。7.1.0 から公開しています。解析の土台になる型（形態素の trait、文節、文）、CaboCha のラティス形式（`cabocha -f1`）の読み書き、係り受けの木の検査、辞書のスキーマ（どの素性の列が何を持つかと、文節の主辞・機能語を決め、記号を見分けるパターン。IPADIC 用と UniDic 用がある）、文節の区切り（条件付き確率場と、重みの表だけのモデルで、形態素を文節にまとめる）、辞書のモデルファイル（その場で読む）、解析器（shift-reduce と、素性とその対の上の分類器で、各文節の係り先を求める）があります。IPADIC、UniDic、UniDic CWJ、UniDic CSJ のモデルは Lindera のリリースが公開し、文節の区切りと解析器は、`lindera dependency` コマンドで学習することもできます。コマンドは `lindera-cli` にあり、このクレートは、バイナリを持たないライブラリです。既定のビルドは workspace のほかのクレートに依存せず、`wasm32-unknown-unknown` 向けにビルドできます（`make check-lindera-dependency`）。`train` feature を付けると、`lindera dependency convert` コマンドの本体も入ります。UD Japanese-GSD のような係り受けのコーパスを `lindera-segmenter` で解析し直して、学習データを作り、スキーマの主辞がコーパスの内容の主辞と一致する割合を報告します。`lindera dependency evaluate` と `lindera dependency split` コマンドも入り、文節の区切りと係り受けの精度を CaboCha・J.DepP と同じ数え方で数え、交差検証の分割を書き出します。`lindera dependency train-chunker` と `lindera dependency chunk` コマンドは、文節の区切りのモデルを `lindera-crf` で学習し、そのモデルでファイルを区切り直します。`lindera dependency instances` コマンドは、解析器の学習事例を書き出します（クレートの README を参照）。使い方は [Lindera Dependency](../lindera-dependency.md) の章にあります。このクレートの決定と、その根拠になった数字は[設計メモ](./dependency_design.md)に、数字を出すスクリプトは `scripts/dependency/` にあります。

#### `lindera-cli`

トークナイズ、辞書学習、エクスポート、ビルドのためのコマンドラインインターフェースです。デフォルトで `train` feature が有効です。

#### `lindera-binding`

C の API（`lindera-c`）と、クレートになっている 6 つの言語バインディング（`lindera-java`、`lindera-python`、`lindera-nodejs`、`lindera-ruby`、`lindera-php`、`lindera-wasm`）が共有するFFI非依存のヘルパーです。各バインディングがそれぞれの言語のネイティブAPIでラップするコアのトークナイザー・スキーマ・メタデータ層と、単独で適用できるオブジェクトとしての文字フィルターとトークンフィルター（テストの例は `tests/filter_cases.json`）と、`lindera-wasm` 以外のすべてが呼び出す、辞書の学習と `lindera-dependency` のモデルの学習（feature は `train`）を提供します。`lindera` ファサードに依存します。

### 辞書クレート

各辞書クレートには、特定の言語と辞書ソースのビルド済み辞書データが含まれます。

| クレート | 言語 | 辞書ソース |
| --- | --- | --- |
| `lindera-ipadic` | 日本語 | IPADIC |
| `lindera-ipadic-neologd` | 日本語 | IPADIC NEologd（拡張語彙） |
| `lindera-unidic` | 日本語 | UniDic |
| `lindera-unidic-cwj` | 日本語 | UniDic CWJ |
| `lindera-unidic-csj` | 日本語 | UniDic CSJ |
| `lindera-sudachidict` | 日本語 | SudachiDict |
| `lindera-jumandic` | 日本語 | mecab-jumandic |
| `lindera-ko-dic` | 韓国語 | ko-dic |
| `lindera-cc-cedict` | 中国語 | CC-CEDICT |
| `lindera-jieba` | 中国語 | Jieba |

### バインディング

#### `lindera-c`

C の API です。[cbindgen](https://github.com/mozilla/cbindgen) がソースから生成するヘッダー `lindera.h` と、[cargo-c](https://github.com/lu-zero/cargo-c) がビルドしてインストールする共有ライブラリと静的ライブラリからなります。C と C++ のプログラムのほか、C を呼び出せる言語から使えます。

#### `lindera-go`

Go バインディングです。Go のモジュール `github.com/lindera/lindera/lindera-go/v7` で、cgo で C の API を呼び出します。ワークスペースのクレートではなく、go コマンドが `lindera-c` のライブラリに対してビルドします。

#### `lindera-dotnet`

.NET バインディングです。NuGet のパッケージ `Lindera` で、ソース生成の P/Invoke で C の API を呼び出し、`lindera-c` のライブラリをプラットフォームごとに持ちます。ワークスペースのクレートではなく、.NET SDK がビルドし（`lindera-dotnet/Lindera.slnx`）、出力は `target/dotnet` に書かれます。

#### `lindera-java`

Java バインディングです。jar `dev.lindera:lindera` で、Java、Kotlin などの JVM の言語から使います。クレートは JNI の層で、[jni](https://github.com/jni-rs/jni-rs) で `lindera-binding` につなぎます。同じディレクトリの Maven のプロジェクト（`pom.xml`、`src/main/java`、`src/test`）が Java のライブラリで、クレートのライブラリをプラットフォームごとに jar に入れます。`src/desktop/java` には、Android ライブラリが別に持つクラスのデスクトップ版があります。

#### `lindera-android`

Android ライブラリです。AAR `dev.lindera:lindera-android` で、Kotlin と Java のアプリから使います。ワークスペースのクレートではなく、`lindera-java` の Java のソースと、Android で違う 2 つのクラスから Gradle がビルドし、クレート `lindera-java` は cargo-ndk が ABI ごとにビルドします。`example` はこれを使うアプリで、`example-test` はそのアプリのテストです。

#### `lindera-python`

[PyO3](https://pyo3.rs/) で構築された Python バインディングです。Lindera のトークナイザー API を Python アプリケーションに公開します。

#### `lindera-nodejs`

[NAPI-RS](https://napi.rs/) で構築された Node.js バインディングです。Lindera のトークナイザー API を Node.js アプリケーションに公開します。

#### `lindera-ruby`

[Magnus](https://github.com/matsadler/magnus) と `rb-sys` で構築された Ruby バインディングです。Lindera のトークナイザー API を Ruby gem として公開します。

#### `lindera-php`

[ext-php-rs](https://github.com/davidcole1340/ext-php-rs) で構築された PHP バインディングです。Lindera のトークナイザー API を PHP 拡張として公開します。拡張名は `lindera` で、[PIE](https://github.com/php/pie) 向けに Packagist へ `lindera/lindera` として公開します。パッケージの `composer.json` はリポジトリのルートにあり、PIE を `lindera-php/` に向けます。そこで `config.m4` と `Makefile.frag` が phpize ビルドの中で `cargo build` を実行します。

#### `lindera-wasm`

[wasm-bindgen](https://wasm-bindgen.github.io/wasm-bindgen/) で構築された WebAssembly バインディングです。ブラウザと Node.js でのトークナイズを可能にします。

### その他のディレクトリ

#### `resources/`

テストスイートで使用されるサンプル辞書、ユーザー辞書、テストコーパスなどのテストリソースです。

#### `docs/`

[mdBook](https://rust-lang.github.io/mdBook/) で構築されたユーザー向けドキュメントです。目次は `docs/src/SUMMARY.md` で定義されています。日本語翻訳は `docs/ja/` 配下にあります。

#### `lindera/examples/` と `lindera-analysis/examples/`

一般的な使用パターンを示す実行可能なサンプルプログラムです。以下のコマンドで実行できます：

```bash
cargo run -p lindera --features=embed-ipadic --example=segment
cargo run -p lindera-analysis --features=embed-ipadic --example=tokenize
```
