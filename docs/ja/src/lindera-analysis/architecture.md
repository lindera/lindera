# アーキテクチャ

## モジュール構成

```text
lindera-analysis/src/
├── lib.rs                          # パブリックAPIの再エクスポート、CLIフラグ解析ヘルパー
├── character_filter.rs              # CharacterFilter trait、OffsetMapping、CharacterFilterLoader
├── character_filter/
│   ├── unicode_normalize.rs         # Unicode正規化（NFC/NFD/NFKC/NFKD）
│   ├── japanese_iteration_mark.rs   # 日本語の踊り字（繰り返し記号）正規化
│   ├── mapping.rs                   # マッピングによるテキスト置換
│   └── regex.rs                     # 正規表現によるテキスト置換
├── token_filter.rs                  # TokenFilter trait、TokenFilterLoader
├── token_filter/
│   ├── case.rs                      # 大文字・小文字の変換で変わる文字の判定（非公開）
│   ├── compound.rs                  # 複合語フィルタが共有する結合ヘルパー（非公開）
│   ├── japanese_base_form.rs
│   ├── japanese_compound_word.rs
│   ├── japanese_dependency.rs       # `dependency` feature が必要
│   ├── japanese_dependency_pair.rs
│   ├── japanese_kana.rs
│   ├── japanese_katakana_stem.rs
│   ├── japanese_keep_tags.rs
│   ├── japanese_number.rs
│   ├── japanese_reading_form.rs
│   ├── japanese_stop_tags.rs
│   ├── keep_words.rs
│   ├── korean_compound_word.rs
│   ├── korean_decompound.rs
│   ├── korean_keep_tags.rs
│   ├── korean_number.rs
│   ├── korean_reading_form.rs
│   ├── korean_stop_tags.rs
│   ├── length.rs
│   ├── lowercase.rs
│   ├── mapping.rs
│   ├── numeral.rs                   # 数値フィルタが共有する変換エンジン（非公開）
│   ├── remove_diacritical_mark.rs
│   ├── stop_words.rs
│   ├── tags.rs                      # keep/stop系タグフィルタが共有するヘルパー（非公開）
│   └── uppercase.rs
├── tokenizer.rs                     # Tokenizer、TokenizerBuilder
├── worker.rs                        # AnalysisWorker（繰り返し使えるトークナイズのセッション）
└── worker_pool.rs                   # AnalysisWorkerPool（テキストの一覧を複数のスレッドでトークナイズ）
```

## 主要コンポーネント

### CharacterFilter

セグメンテーション前にテキストを前処理するフィルタのtraitです。各実装は`name()`と、`text`をその場で書き換えて実施した変換内容を`OffsetMapping`として返す`apply(&self, text: &mut String) -> LinderaResult<OffsetMapping>`を提供します。

`OffsetMapping`（`Transformation`レコードのリストから構築される）により、複数のフィルタを順に適用した後でも、`Tokenizer`はフィルタ後のテキストに対して計算されたトークンのバイトオフセットを、元の入力テキストにおけるバイトオフセットへ変換できます。トークンの始まりと終わりは、別のメソッド（`correct_start_offset`と`correct_end_offset`）で変換します。フィルタが文字を消したところでは、トークンは消した文字の後ろから始まり、前で終わるためです。`BoxCharacterFilter`は任意の`CharacterFilter`実装をボックス化・クローン可能なトレイトオブジェクトとしてラップし、`CharacterFilterLoader`は`kind`文字列と`serde_json::Value`の引数からフィルタを構築します（YAML設定の読み込みとCLIフラグ解析の両方で利用されます）。

### TokenFilter

Segmenterが生成したトークンを後処理するフィルタのtraitです。各実装は`name()`と、トークンをその場で変換・結合・並べ替え・除去する`apply(&self, tokens: &mut Vec<Token<'_>>) -> LinderaResult<()>`を提供します。`BoxTokenFilter`は任意の`TokenFilter`実装をボックス化・クローン可能なトレイトオブジェクトとしてラップし、`TokenFilterLoader`は`CharacterFilterLoader`と同様に、`kind`文字列と`serde_json::Value`の引数からフィルタを構築します。

### Tokenizer / TokenizerBuilder

`Tokenizer`は、文字フィルタ、[`lindera::segmenter::Segmenter`](../lindera/segmenter.md)、トークンフィルタを1つの解析パイプラインとして組み合わせます。`tokenize`を呼び出すと、入力テキストに文字フィルタを適用し、フィルタ後のテキストをセグメンテーションし、得られたトークンにトークンフィルタを適用したうえで、記録済みの`OffsetMapping`を使って各トークンのバイトオフセットを元のテキストに対する値へ補正します。

`TokenizerBuilder`は`TokenizerConfig`（`serde_json::Value`）から`Tokenizer`を組み立てます。この設定はプログラムから直接構築すること（`TokenizerBuilder::from_config`）も、YAMLファイルから読み込むこと（`TokenizerBuilder::from_file`、または環境変数`LINDERA_CONFIG_FILE`経由で自動的に読み込む`TokenizerBuilder::new`）も、`set_segmenter_mode`・`set_segmenter_dictionary`・`append_character_filter`・`append_token_filter`で段階的に組み立てることもできます。YAMLファイルの形式は[設定](./configuration.md)を、フィルタの完全なリファレンスは[フィルタ](./filters.md)を参照してください。

`TokenizerBuilder::build`は、設定が指す辞書を読み込みます。`TokenizerBuilder::build_with_dictionaries`（と`Tokenizer::from_config_with_dictionaries`）は、代わりにバイト列から読み込んだ辞書などの読み込み済みの辞書を受け取り、フィルタを含む設定のほかの項目をすべてその辞書に適用します。渡した辞書が設定の辞書をどう置き換えるかは[Config からの構築](../lindera/segmenter.md#config-からの構築)を参照してください。WASMバインディングの`TokenizerBuilder`は、`setDictionaryInstance()`と`setUserDictionaryInstance()`で設定した辞書を渡して、この方法でトークナイザーをビルドします。

### AnalysisWorker

`AnalysisWorker`（`Tokenizer::new_worker`または`Tokenizer::into_worker`で作成）は、解析チェーン全体に対する再利用可能なセッションです。呼び出しごとのバッファ — Viterbiラティスとバックトレース用スクラッチ（`SegmentWorker`経由）、文字フィルタが操作する正規化テキストバッファ、オフセットマッピング用スクラッチ — をすべて所有するため、`tokenize`を繰り返し呼び出しても`Tokenizer::tokenize`が支払う呼び出しごとのアロケーションを回避できます。文字フィルタが設定されている場合、トークンのsurfaceはトークンごとの`String`にコピーされる代わりにワーカーのバッファを借用します。返されるトークンはワーカーを借用するため、次の呼び出しの前に消費する必要があります。マルチスレッドで使う場合はスレッドごとにワーカーを作成してください（あるいは`lindera-binding`のように`Mutex`で保護します）。テキストの一覧をトークナイズするなら、[`AnalysisWorkerPool`](#analysisworkerpool)も使えます。基盤となる`SegmentWorker`と自動メモリ縮小ポリシーについては[Segmenter](../lindera/segmenter.md)のページを参照してください。

`AnalysisWorker`の主なpublicメソッド:

- `tokenize(&mut self, text: &str)` — ワーカーの内部バッファを再利用しながら、解析チェーン全体を通して`text`をトークナイズします。同じ入力・設定であれば`Tokenizer::tokenize`とまったく同じトークンを返します。
- `tokenize_nbest(&mut self, text: &str, n, unique, cost_threshold)` — ワーカーの内部バッファを再利用しながら、コスト付きの上位N件の結果をトークナイズして返します。`Tokenizer::tokenize_nbest`とまったく同じ結果を返します。
- `set_mode(&mut self, mode: Mode)` — 以降の呼び出しで使用するセグメンテーションモードを設定します。
- `set_keep_whitespace(&mut self, keep: bool)` — 以降の呼び出しで空白トークンを出力に残すかどうかを設定します。残した空白はラティスにも残るため、他のトークンも変わることがあります。
- `set_skip_whitespace(&mut self, skip: bool)` — 空白トークンを残さないとき、以降の呼び出しで空白をラティス上で読み飛ばすかどうかを設定します（デフォルトは辞書の設定）。
- `set_max_grouping_len(&mut self, max_grouping_len: Option<usize>)`・`set_unknown_word_ladder(&mut self, unknown_word_ladder: bool)` — 以降の呼び出しで使う未知語グルーピングの上限と候補ラダーを設定します。
- `set_break_characters(&mut self, chars: &str)` — 以降の呼び出しで使う区切り文字を設定します（既定は `・`。空の文字列で MeCab と同じ分割）。
- `set_space_penalty(&mut self, space_penalty: Option<SpacePenaltyConfig>)`・`set_space_penalty_from_dictionary(&mut self)` — 以降の呼び出しで使う左側空白ペナルティのルールを設定するか、辞書のルールに戻します。
- `shrink_to(&mut self, text_len_hint: usize)` — ワーカーの内部バッファを、`text_len_hint`バイトの入力に必要なサイズまで直ちに縮小します。
- `reset(&mut self)` — すべての内部バッファを破棄し、新しいバッファに置き換えます。（例えばワーカーを保持する`Mutex`がパニックでpoisonedになった場合の）リカバリ用途を想定しており、設定（辞書・フィルタ・モード）は保持されます。
- `to_tokenizer(&self)` — ワーカーの設定（上の setter で変えた設定も含む）を持つ`Tokenizer`を返します。ここから、このワーカーと同じようにトークナイズするワーカーを作れます。ユーザー辞書があれば複製します。

### AnalysisWorkerPool

`AnalysisWorkerPool`（`Tokenizer::new_worker_pool`または`Tokenizer::into_worker_pool`で作成）は、テキストの一覧を複数のスレッドでトークナイズします。各テキストは`AnalysisWorker::tokenize`と同じく 1 回の呼び出しとしてトークナイズされ、結果はテキストの順に返るので、スレッドの数によらず同じ結果になります。文書の行の一覧を渡すと、各行を別々にトークナイズする`lindera tokenize`と同じトークンになります。文書全体を 1 つのテキストとしてトークナイズした結果とは違います（そちらのオフセット、位置、N-best の結果は行をまたぎます）。

```rust
use std::num::NonZeroUsize;

let mut pool = tokenizer.into_worker_pool();
let threads = std::thread::available_parallelism().unwrap_or(NonZeroUsize::MIN);
let surfaces: Vec<Vec<String>> = pool.tokenize_batch(&lines, threads, |tokens| {
    tokens.into_iter().map(|token| token.surface.into_owned()).collect()
})?;
```

クロージャは、テキストをトークナイズしたスレッドで、その直後に動きます。トークンはそのスレッドのワーカーを借用しているので、呼び出し側が残すもの（`String`、件数、整形した出力など）に変えるのはクロージャの役目です。この変換も並列に動きます。

- `tokenize_batch(&mut self, texts, max_threads, f)` — 呼び出したスレッドを含めて最大`max_threads`個のスレッドで各テキストをトークナイズし、`f`の結果を`texts`の順に返します。
- `tokenize_nbest_batch(&mut self, texts, n, unique, cost_threshold, max_threads, f)` — 同じことを`AnalysisWorker::tokenize_nbest`で行います。`f`は 1 つのテキストの`(tokens, cost)`の組を受け取ります。
- `tokenize_batch_with_text(&mut self, texts, max_threads, f)`・`tokenize_nbest_batch_with_text(&mut self, texts, n, unique, cost_threshold, max_threads, f)` — 同じことを行い、`f`にテキストも渡します。渡すテキストは`texts`に与えたまま（文字フィルターをかける前）で、トークンのバイトの位置はこのテキストの中の位置です。トークンを自分の文字列の位置（Java の UTF-16 の位置）に直すバインディングは、そのスレッドでテキストを要します。
- `worker_count(&self)`・`truncate_workers(&mut self, max_workers)` — プールが持つワーカーの数と、`max_workers`を超えるワーカーの解放です。
- `shrink_to(&mut self, text_len_hint)`・`reset(&mut self)` — `AnalysisWorker`の同名のメソッドを全ワーカーに行います。

一括の処理の動き方:

- プールはワーカー 1 つで始まり、持っているワーカーより多いスレッドで動くときに、そこから（`to_tokenizer`で）ワーカーを作ります。各ワーカーは次の一括の処理のためにバッファを保持し、ユーザー辞書があればそれぞれ複製を持ちます。システム辞書は共有します。
- スレッドが 1 つのとき、テキストが 1 つのとき、入力が短いとき（スレッド 1 つあたり 16 KiB 以上が要ります）、スレッドのない wasm では、呼び出したスレッドだけで動きます。それ以外は`std::thread::scope`でスレッドを起こし、テキストをチャンクに分けて配ります。
- テキストが失敗したときは、入力の順で最初に失敗したテキストのエラーを返します（テキストを順にループで処理したときと同じエラーです）。その後ろのテキストはトークナイズされないことがあります。トークナイズや`f`の panic も同じ規則で呼び出したスレッドで再開し、panic したワーカーはリセットするので、プールはそのまま使えます。
- ワーカーは 1 つのトークナイザーの複製なので、インスタンスごとに状態を持つ自作のフィルタは、ワーカーごとに別の状態を持ちます。

## Feature フラグ

| Feature | 説明 | デフォルト |
| --- | --- | --- |
| `mmap` | 辞書をメモリマップで読み込む（`lindera-segmenter/mmap`へ委譲） | Yes |
| `dependency` | トークンフィルタ `japanese_dependency` | No |
| `embed-ipadic` | IPADIC辞書をバイナリに埋め込む（`lindera-segmenter/embed-ipadic`へ委譲） | No |
| `embed-ipadic-neologd` | IPADIC-NEologd辞書をバイナリに埋め込む（`lindera-segmenter/embed-ipadic-neologd`へ委譲） | No |
| `embed-unidic` | UniDic辞書をバイナリに埋め込む（`lindera-segmenter/embed-unidic`へ委譲） | No |
| `embed-unidic-cwj` | UniDic CWJ辞書をバイナリに埋め込む（`lindera-segmenter/embed-unidic-cwj`へ委譲） | No |
| `embed-unidic-csj` | UniDic CSJ辞書をバイナリに埋め込む（`lindera-segmenter/embed-unidic-csj`へ委譲） | No |
| `embed-sudachidict` | SudachiDict辞書をバイナリに埋め込む（`lindera-segmenter/embed-sudachidict`へ委譲） | No |
| `embed-jumandic` | JUMAN辞書をバイナリに埋め込む（`lindera-segmenter/embed-jumandic`へ委譲） | No |
| `embed-ko-dic` | ko-dic辞書をバイナリに埋め込む（`lindera-segmenter/embed-ko-dic`へ委譲） | No |
| `embed-cc-cedict` | CC-CEDICT辞書をバイナリに埋め込む（`lindera-segmenter/embed-cc-cedict`へ委譲） | No |
| `embed-jieba` | Jieba辞書をバイナリに埋め込む（`lindera-segmenter/embed-jieba`へ委譲） | No |
| `embed-dependency-ipadic`, `embed-dependency-unidic`, `embed-dependency-unidic-cwj`, `embed-dependency-unidic-csj` | その辞書用の係り受けのモデルをバイナリに埋め込む（`dependency`も有効になる） | No |
