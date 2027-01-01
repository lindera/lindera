# アーキテクチャ

Linderaは複数のクレートで構成されるCargo workspaceとして構成されています。各クレートは、低レベルのCRF計算から高レベルのCLIや言語バインディングまで、それぞれ明確な責務を持っています。

## クレート依存関係図

```mermaid
graph TB
    CRF["lindera-crf\n(CRF Engine)"]
    DICT["lindera-dictionary\n(Dictionary Base)"]
    TRAINER["lindera-trainer\n(CRF Training)"]
    IPADIC["lindera-ipadic"]
    UNIDIC["lindera-unidic"]
    UNIDICCWJ["lindera-unidic-cwj"]
    UNIDICCSJ["lindera-unidic-csj"]
    SUDACHIDICT["lindera-sudachidict"]
    JUMANDIC["lindera-jumandic"]
    KODIC["lindera-ko-dic"]
    CCCEDICT["lindera-cc-cedict"]
    JIEBA["lindera-jieba"]
    NEOLOGD["lindera-ipadic-neologd"]
    SEGMENTER["lindera-segmenter\n(Segmenter)"]
    DEPENDENCY["lindera-dependency\n(Dependency Analysis)"]
    ANALYSIS["lindera-analysis\n(Analysis Chain)"]
    LIB["lindera\n(Facade)"]
    CLI["lindera-cli\n(CLI)"]
    BINDING["lindera-binding"]
    CAPI["lindera-c"]
    GO["lindera-go"]
    DOTNET["lindera-dotnet"]
    JAVA["lindera-java"]
    ANDROID["lindera-android"]
    PY["lindera-python"]
    NODEJS["lindera-nodejs"]
    RUBY["lindera-ruby"]
    PHP["lindera-php"]
    WASM["lindera-wasm"]

    CRF --> TRAINER
    DICT --> TRAINER
    TRAINER -.->|"train feature"| SEGMENTER
    DICT --> IPADIC
    DICT --> UNIDIC
    DICT --> UNIDICCWJ
    DICT --> UNIDICCSJ
    DICT --> SUDACHIDICT
    DICT --> JUMANDIC
    DICT --> KODIC
    DICT --> CCCEDICT
    DICT --> JIEBA
    DICT --> NEOLOGD
    DICT --> SEGMENTER
    IPADIC --> SEGMENTER
    UNIDIC --> SEGMENTER
    UNIDICCWJ --> SEGMENTER
    UNIDICCSJ --> SEGMENTER
    SUDACHIDICT --> SEGMENTER
    JUMANDIC --> SEGMENTER
    KODIC --> SEGMENTER
    CCCEDICT --> SEGMENTER
    JIEBA --> SEGMENTER
    NEOLOGD --> SEGMENTER
    SEGMENTER --> ANALYSIS
    DEPENDENCY -.->|"dependency feature"| ANALYSIS
    CRF -->|"console feature"| SEGMENTER
    SEGMENTER --> LIB
    ANALYSIS -.->|"analysis feature"| LIB
    LIB --> CLI
    CRF -->|"console feature"| CLI
    LIB --> BINDING
    BINDING --> CAPI
    CAPI --> GO
    CAPI --> DOTNET
    BINDING --> JAVA
    JAVA --> ANDROID
    BINDING --> PY
    BINDING --> NODEJS
    BINDING --> RUBY
    BINDING --> PHP
    BINDING --> WASM
```

## クレート一覧

| クレート | 種類 | 説明 |
| --- | --- | --- |
| `lindera-crf` | コア | Pure RustによるCRF（条件付き確率場）実装。`no_std`サポート。シリアライゼーションに`rkyv`を使用。`console` featureは、学習なしで、標準ストリームにpanicせずに書く機能を提供し、`lindera-segmenter`と`lindera-cli`が自身のメッセージに使う。 |
| `lindera-dictionary` | コア | 辞書ベースライブラリ。辞書の読み込みとビルドを提供。 |
| `lindera-trainer` | コア | CRFベースの辞書学習パイプライン。`lindera-crf`と`lindera-dictionary`の上に構築され、直接、または`lindera`facadeの`train` feature経由で利用される。 |
| `lindera-segmenter` | コア | 純粋な形態素セグメンター（v6 以前の `lindera` クレート）。辞書クレートを統合し、`Segmenter` APIを提供。 |
| `lindera-analysis` | コア | `lindera-segmenter`の上に構築されたLucene風の分析チェーン。文字フィルタ、トークンフィルタ、およびそれらを`Segmenter`の周りで組み合わせる`Tokenizer`を提供。`lindera::analysis`として参照できる。 |
| `lindera` | コア | ファサードクレート。Rustユーザーが追加する唯一の依存で、`lindera-segmenter`を再エクスポートし、デフォルトで有効な`analysis` featureにより`lindera-analysis`を`lindera::analysis`として提供。 |
| `lindera-cli` | アプリケーション | トークナイズ、辞書ビルド、CRF学習のためのコマンドラインインターフェース。 |
| `lindera-binding` | コア | `lindera-c`と、Java・Python・Node.js・Ruby・PHP・WebAssemblyのバインディングが共有するFFI非依存のヘルパー。`lindera`ファサードに依存。 |
| `lindera-dependency` | コア | 日本語の文節の係り受け解析。7.1.0 から公開。基本の型、CaboCha のラティス形式の読み書き、辞書のスキーマと文節の主辞・機能語、文節の区切り、係り先を求める解析器、学習データの作成・学習・評価を持つ。コマンドは`lindera-cli`の`lindera dependency`。既定のビルドは workspace のほかのクレートに依存しない。[Lindera Dependency](./lindera-dependency.md) を参照。 |
| `lindera-ipadic` | 辞書 | IPADICベースの日本語辞書。 |
| `lindera-ipadic-neologd` | 辞書 | IPADIC NEologdベースの日本語辞書（新語対応）。 |
| `lindera-unidic` | 辞書 | UniDicベースの日本語辞書。 |
| `lindera-unidic-cwj` | 辞書 | 現代書き言葉UniDic（UniDic CWJ）ベースの日本語辞書。 |
| `lindera-unidic-csj` | 辞書 | 現代話し言葉UniDic（UniDic CSJ）ベースの日本語辞書。 |
| `lindera-sudachidict` | 辞書 | SudachiDictベースの日本語辞書。 |
| `lindera-jumandic` | 辞書 | mecab-jumandicベースの日本語辞書。品詞はJUMANのもの。 |
| `lindera-ko-dic` | 辞書 | ko-dicベースの韓国語辞書。 |
| `lindera-cc-cedict` | 辞書 | CC-CEDICTベースの中国語辞書。 |
| `lindera-jieba` | 辞書 | Jiebaベースの中国語辞書。 |
| `lindera-c` | バインディング | cbindgen + cargo-cを利用したCのAPI（ヘッダーとライブラリ）。 |
| `lindera-go` | バインディング | cgoでCのAPIを呼び出すGoバインディング。Goのモジュールで、ワークスペースのクレートではない。 |
| `lindera-dotnet` | バインディング | ソース生成のP/InvokeでCのAPIを呼び出す.NETバインディング。NuGetのパッケージ`Lindera`で、ワークスペースのクレートではない。 |
| `lindera-java` | バインディング | JNI（`jni`クレート）によるJavaバインディング。Java、KotlinなどのJVMの言語から使う。クレートはJNIの層で、jar`dev.lindera:lindera`はMavenがビルドする。 |
| `lindera-android` | バインディング | `lindera-java`のJavaのソースとクレートから作るAndroidライブラリ。AAR`dev.lindera:lindera-android`はGradleとcargo-ndkがビルドする。ワークスペースのクレートではない。 |
| `lindera-python` | バインディング | PyO3を利用したPythonバインディング。 |
| `lindera-nodejs` | バインディング | NAPI-RSを利用したNode.jsバインディング。 |
| `lindera-ruby` | バインディング | Magnus + rb-sysを利用したRubyバインディング。 |
| `lindera-php` | バインディング | ext-php-rsを利用したPHPバインディング。 |
| `lindera-wasm` | バインディング | wasm-bindgenを利用したWebAssemblyバインディング。 |

## トークナイズパイプライン

Linderaは複数段階のパイプラインでテキストを処理します：

```text
Input Text
  |
  v
Character Filters    -- Normalize characters (e.g., Unicode normalization, mapping)
  |
  v
Segmenter            -- Segment text into tokens using a dictionary and the Viterbi algorithm
  |
  v
Token Filters        -- Transform tokens (e.g., POS filtering, stop words, stemming)
  |
  v
Output Tokens
```

**Segmenter**がコアコンポーネントです。辞書から候補トークンのラティスを構築し、Viterbiアルゴリズムを適用して最小コストのパスを見つけ、最も適切な分割結果を生成します。辞書検索は、所有権を持つ構造体へのデシリアライズを行わず、`dict.trie`のシリアライズ済みバイト列上を直接走査する文字単位のダブル配列トライ（`crawdad`でビルド）を使用します。繰り返しトークナイズを行う場合は、`Segmenter::new_worker()`が返す`SegmentWorker`がラティスとスクラッチバッファの割り当てを呼び出しをまたいで再利用し、保持メモリを自動収縮ポリシーで制限します。

## Featureフラグ

| Feature | 説明 | デフォルト |
| --- | --- | --- |
| `analysis` | `lindera-analysis`を`lindera::analysis`として再エクスポート（文字フィルタ、トークンフィルタ、`Tokenizer`） | 有効（`default-features = false`で無効） |
| `mmap` | ファイルシステム辞書読み込みのためのメモリマップドファイルサポート（辞書ディレクトリではデフォルトで有効で、`use_mmap: false`で無効にする。トライ・単語リストファイル・接続コスト行列はいずれもマップしたバイト列上で直接参照され、遅延読み込みされる） | 有効 |
| `train` | CRFベースの辞書学習機能（`lindera-trainer`と`lindera-crf`の`train` featureを追加） | CLI + C/Java/Python/Node.js/Ruby/PHPバインディング（デフォルト有効）／`lindera`ライブラリクレートではデフォルト無効（オプトイン）／`lindera-wasm`では利用不可 |
| `dependency` | トークンフィルタ`japanese_dependency`。`lindera-dependency`による文節の係り受け解析 | CLI + すべてのバインディング（デフォルト有効）／`lindera`・`lindera-analysis`ライブラリクレートではデフォルト無効（オプトイン） |
| `embed-dependency-ipadic`、`embed-dependency-unidic`、`embed-dependency-unidic-cwj`、`embed-dependency-unidic-csj` | その辞書用の`japanese_dependency`のモデルをバイナリに埋め込み（`dependency`も有効になる） | 無効 |
| `embed-ipadic` | IPADIC辞書をバイナリに埋め込み | 無効 |
| `embed-ipadic-neologd` | IPADIC NEologd辞書をバイナリに埋め込み | 無効 |
| `embed-unidic` | UniDic辞書をバイナリに埋め込み | 無効 |
| `embed-unidic-cwj` | UniDic CWJ辞書をバイナリに埋め込み（1.2 GB） | 無効 |
| `embed-unidic-csj` | UniDic CSJ辞書をバイナリに埋め込み（1.2 GB） | 無効 |
| `embed-sudachidict` | SudachiDict辞書をバイナリに埋め込み | 無効 |
| `embed-jumandic` | JUMAN辞書をバイナリに埋め込み | 無効 |
| `embed-ko-dic` | ko-dic辞書をバイナリに埋め込み | 無効 |
| `embed-cc-cedict` | CC-CEDICT辞書をバイナリに埋め込み | 無効 |
| `embed-jieba` | Jieba辞書をバイナリに埋め込み | 無効 |
| `embed-cjk` | IPADIC + ko-dic + Jieba辞書を埋め込み | 無効 |
| `embed-cjk2` | UniDic + ko-dic + Jieba辞書を埋め込み | 無効 |
| `embed-cjk3` | IPADIC NEologd + ko-dic + Jieba辞書を埋め込み | 無効 |
| `embed-cjk4` | SudachiDict + ko-dic + Jieba辞書を埋め込み | 無効 |

## 詳細

- [はじめに](./getting_started.md) -- インストールと最初のステップ
- [基本概念](./concepts.md) -- 辞書、トークナイズ、フィルター
- [Linderaライブラリ](./lindera.md) -- `lindera`ファサードとセグメンターAPI
- [Lindera Analysis](./lindera-analysis.md) -- 文字フィルタ、トークンフィルタ、`Tokenizer`
- [Lindera Dictionary](./lindera-dictionary.md) -- 辞書の読み込みとビルド
- [Lindera Trainer](./lindera-trainer.md) -- CRFベースの辞書学習
- [Lindera CRF](./lindera-crf.md) -- CRFエンジン
- [Lindera Dependency](./lindera-dependency.md) -- 文節の係り受け解析
- [Lindera CLI](./lindera-cli.md) -- コマンドラインインターフェース
- [開発ガイド](./development.md) -- ビルド、テスト、コントリビュート
