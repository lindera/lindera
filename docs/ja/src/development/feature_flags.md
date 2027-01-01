# Feature フラグ

Lindera は Cargo の feature フラグを使用して、オプション機能と辞書の埋め込みを制御します。

## コア Feature

| Feature | 説明 | デフォルト |
| --- | --- | --- |
| `analysis` | 分析チェーン（`lindera::analysis`: character filter・token filter・`Tokenizer`）。`lindera-analysis` を再エクスポート | 有効 |
| `mmap` | ファイルシステム辞書のメモリマップ読み込み。`use_mmap` のデフォルト値にもなる。無効にすると `memmap2` はリンクされず、`use_mmap = true` でもファイルを読み込む | 有効 |
| `train` | CRF ベースの辞書学習（`lindera-trainer` に依存。`lindera::dictionary::trainer`） | 下記参照 |
| `dependency` | トークンフィルター `japanese_dependency`。文節の係り受け解析で、`lindera-dependency` を使う（`analysis` を含む） | 下記参照 |
| `embed-dependency-ipadic` | そのフィルターの IPADIC のモデルをビルドに埋め込む。`model: "embedded://ipadic"` で使う（`dependency` を含む）。ビルドがモデルをどこから取るかは [IPADIC のモデル](../lindera-dependency/model_file.md#埋め込む)を参照 | 無効 |
| `embed-dependency-unidic`、`embed-dependency-unidic-cwj`、`embed-dependency-unidic-csj` | そのフィルターの UniDic の辞書のモデルをビルドに埋め込む。`model: "embedded://unidic"` などで使う（どれも `dependency` を含む）。[UniDic のモデル](../lindera-dependency/model_file.md#unidic-のモデル)を参照 | 無効 |

- `analysis` と `mmap` は `lindera` ファサードでどちらもデフォルト有効です。
  `default-features = false` にすると両方とも無効になり、純粋なセグメンター
  （`lindera-segmenter` クレート）だけになります。必要に応じて
  `features = ["mmap"]` や `features = ["analysis"]` で個別に有効にしてください。
- v7.0 以降、分析チェーンは再び `lindera` の一部です。`lindera::analysis` が
  `lindera-analysis` クレートを再エクスポートします。v5.x・v6.x では別の依存として
  追加する必要がありました。
- `train` は `lindera-cli`・`lindera-c`・`lindera-java`・`lindera-python`・`lindera-nodejs`・`lindera-ruby`・`lindera-php` ではデフォルトで有効です。`lindera` ライブラリクレートではデフォルトで無効なので、ライブラリとして使用する場合は `features = ["train"]` で明示的に有効にしてください。`lindera-wasm` では利用できません。
- `dependency` は、`lindera-c`・`lindera-java` と、7.1.0 からの `lindera-cli`・`lindera-python`・`lindera-nodejs`・`lindera-ruby`・`lindera-php`・`lindera-wasm` でデフォルトで有効です。パッケージにフィルターが入っています。モデルは入っておらず、利用者がダウンロードします（`lindera dependency download ipadic`）。ライブラリクレートの `lindera` と `lindera-analysis` では、デフォルトで無効です。

## 外部辞書の使用（推奨）

推奨される方法は、ビルド済み辞書を外部ファイルとして使用することです。[GitHub Releases](https://github.com/lindera/lindera/releases) から辞書をダウンロードし、実行時にそのパスを指定してください：

```rust
let dictionary = load_dictionary("/path/to/lindera-ipadic")?;
```

この使用方法では、追加の feature フラグは不要です。

## 辞書埋め込み Feature（上級者向け）

これらの feature はビルド済み辞書をバイナリに直接埋め込み、実行時に外部辞書ファイルを不要にします。自己完結型バイナリが必要な上級者向けの機能です。

| Feature | 辞書 | 言語 |
| --- | --- | --- |
| `embed-ipadic` | IPADIC | 日本語 |
| `embed-ipadic-neologd` | IPADIC NEologd | 日本語 |
| `embed-unidic` | UniDic | 日本語 |
| `embed-unidic-cwj` | UniDic CWJ | 日本語 |
| `embed-unidic-csj` | UniDic CSJ | 日本語 |
| `embed-sudachidict` | SudachiDict | 日本語 |
| `embed-jumandic` | JUMAN 辞書 | 日本語 |
| `embed-ko-dic` | ko-dic | 韓国語 |
| `embed-cc-cedict` | CC-CEDICT | 中国語 |
| `embed-jieba` | Jieba | 中国語 |

いずれもデフォルトでは無効です。必要に応じて有効にしてください：

```toml
[dependencies]
lindera = { version = "7", features = ["embed-ipadic"] }
```

埋め込みを有効にした場合、以下のように辞書を読み込めます：

```rust
let dictionary = load_dictionary("embedded://ipadic")?;
```

> [!NOTE]
> 辞書データには Lindera 本体とは別のライセンスが適用されます。辞書を埋め込んだ
> バイナリを配布する場合（またはビルド済み辞書を再配布する場合）は、対応する
> 辞書クレートの `NOTICE.txt`（例: `lindera-unidic/NOTICE.txt`）に記載された
> 帰属表示を、配布物に付属するドキュメントや資料に転載してください。

### 組み合わせ Feature

多言語アプリケーション向けに、複数の辞書を一度に有効にするメタ Feature です。

| Feature | 含まれる辞書 |
| --- | --- |
| `embed-cjk` | IPADIC + ko-dic + Jieba |
| `embed-cjk2` | UniDic + ko-dic + Jieba |
| `embed-cjk3` | IPADIC NEologd + ko-dic + Jieba |
| `embed-cjk4` | SudachiDict + ko-dic + Jieba |

### Feature フラグの組み合わせ

複数の feature フラグを組み合わせることができます。例えば、日本語と韓国語の辞書を両方埋め込む場合：

```toml
[dependencies]
lindera = { version = "7", features = ["embed-ipadic", "embed-ko-dic"] }
```

またはコマンドラインから：

```bash
cargo build --features embed-ipadic,embed-ko-dic
```

### 注意事項

- 辞書の埋め込みはバイナリサイズを大幅に増加させます。実際に必要な辞書のみを埋め込んでください。
- `train` feature は `lindera-trainer` と、`lindera-crf` の学習の部分（`argmin` による L-BFGS）への依存を追加し、コンパイル時間が増加します。トークナイズのみのユースケースでは不要です。`train` がなくても、`lindera-segmenter` は、一杯か閉じた標準エラー出力で panic せずに警告を書くために、`console` feature だけを有効にした `lindera-crf` に依存します。
- `mmap` feature は、ファイルシステム上の辞書のメモリマップド読み込みを有効にします。この feature を付けたビルドは、既定で辞書をメモリマップします。`segmenter` 設定の `"use_mmap": false` で、ファイルをメモリに読み込む動作に変えられます。CLI の `--mmap` は、既定と同じ動作を指定するオプションです。辞書フォーマットバージョン 2 以降、トライ（`dict.trie`/`dict.valsidx`）もシリアライズ済みバイト列上を直接走査するため、単語リストファイル（`dict.vals`/`dict.wordsidx`/`dict.words`）・接続コスト行列（`matrix.mtx`）と合わせて、大きなコンポーネントはすべて遅延読み込みされ、匿名メモリを消費しません。ロード時に全体がメモリに展開されるコンポーネントはありません。埋め込み辞書には影響しませんが、埋め込み辞書のトライと接続コスト行列もバイナリ内から直接参照されます。
