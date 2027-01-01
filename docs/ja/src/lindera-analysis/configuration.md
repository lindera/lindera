# 設定

LinderaはYAML形式の設定ファイルを読み込むことができます。
環境変数 `LINDERA_CONFIG_FILE` にファイルのパスを指定してください。Rustコードでトークナイザーの動作をコーディングすることなく、簡単に利用できます。

```yaml
segmenter:
  mode: "normal"
  dictionary: "embedded://ipadic"
  # user_dictionary: "./resources/user_dict/ipadic_simple_userdic.csv"
  # keep_whitespace: false
  # skip_whitespace: false # MeCab と同様に空白をラティス上で読み飛ばす。SudachiDict 以外はデフォルトでオン。false で空白ノードを残す（v7 より前の動作）
  # use_mmap: false # ファイルシステム辞書（embedded:// ではない辞書）にのみ意味がある
  # max_grouping_len: 24 # 未知語のグルーピング長の上限。省略または 0 で無制限
  # unknown_word_ladder: true # 短い未知語候補も生成する（デフォルト: true）
  # break_characters: "・" # この文字の境目を、未知語と、decompose モードではシステム辞書の語もまたがない（デフォルト: "・"）。"" で MeCab と同じ分割
  # space_penalty: false # 左側空白ペナルティ（韓国語）。ルールを同梱する辞書（ko-dic）ではデフォルトでオン。false でオフ、オブジェクトで明示的なルールを指定

character_filters:
  - kind: "unicode_normalize"
    args:
      kind: "nfkc"
  - kind: "japanese_iteration_mark"
    args:
      normalize_kanji: true
      normalize_kana: true
  - kind: mapping
    args:
       mapping:
         リンデラ: Lindera

token_filters:
  - kind: "japanese_compound_word"
    args:
      # Merge the numeral tokens only. A counter merged into the number token keeps japanese_number from converting it.
      tags:
        - "名詞,数"
      new_tag: "名詞,数"
  - kind: "japanese_number"
    args:
      tags:
        - "名詞,数"
  - kind: "japanese_stop_tags"
    args:
      tags:
        - "接続詞"
        - "助詞"
        - "助詞,格助詞"
        - "助詞,格助詞,一般"
        - "助詞,格助詞,引用"
        - "助詞,格助詞,連語"
        - "助詞,係助詞"
        - "助詞,副助詞"
        - "助詞,間投助詞"
        - "助詞,並立助詞"
        - "助詞,終助詞"
        - "助詞,副助詞／並立助詞／終助詞"
        - "助詞,連体化"
        - "助詞,副詞化"
        - "助詞,特殊"
        - "助動詞"
        - "記号"
        - "記号,一般"
        - "記号,読点"
        - "記号,句点"
        - "記号,空白"
        - "記号,括弧閉"
        - "その他,間投"
        - "フィラー"
        - "非言語音"
  - kind: "japanese_katakana_stem"
    args:
      min: 3
  - kind: "remove_diacritical_mark"
    args:
      japanese: false
```

## Segmenter のオプション

| キー | 型 | デフォルト | 説明 |
| --- | --- | --- | --- |
| `mode` | string または object | `"normal"` | 分割モード。`"normal"` または `"decompose"`。オブジェクトで decompose モードのペナルティを指定できる。`{"decompose": {"kanji_penalty_length_threshold": 2, "kanji_penalty_length_penalty": 3000, "other_penalty_length_threshold": 7, "other_penalty_length_penalty": 1700}}` で、この値は既定値 |
| `dictionary` | string | *(必須)* | 辞書 URI。例: `"embedded://ipadic"` |
| `user_dictionary` | string | *(なし)* | ユーザー辞書のパス |
| `keep_whitespace` | bool | `false` | 空白トークンを出力する。このとき空白はラティスにも残るため、他のトークンも、MeCab と同様に空白を読み飛ばすデフォルトの出力と変わることがある |
| `skip_whitespace` | bool | *(辞書の設定: `true`、SudachiDict は `false`)* | `keep_whitespace` が false のとき、MeCab と同様に空白をラティス上で読み飛ばし、前後の語を直接接続する。`false` で空白を独立したノード（空白の見出し語か `SPACE` の未知語）としてラティスに残す（v7 より前の動作）。そのノードの連接コストがすべて 0 の ko-dic では、空白のたびに連接の文脈が途切れる。省略または `null` で辞書の `metadata.json` のデフォルトを使う。[Segmenter](../lindera/segmenter.md#空白文字の扱い) を参照 |
| `use_mmap` | bool | `mmap` feature が有効なとき on（デフォルト） | 辞書をメモリマップする。ファイルシステム辞書（`embedded://` ではない辞書）にのみ意味があり、`mmap` feature なしでは無視される |
| `max_grouping_len` | integer | *(無制限)* | 未知語グルーピングの上限（**先頭の 1 文字を超えた**文字数）。MeCab の `max-grouping-size` に相当する（MeCab のデフォルトは 24）。上限は各位置で判定され、上限を超えるランはその位置ではグルーピングされず、1 文字候補（および候補ラダーと辞書語）が残る。残りの末尾は上限に収まった時点で再びグルーピングされるため、未知語トークンは最長で上限 + 1 文字になる。キーを省略するか `0` を指定すると無制限になる |
| `unknown_word_ladder` | bool | `true` | MeCab や Vibrato と同様に、文字の既定の文字種の `char.def` の `LENGTH` フィールドまでの短い未知語候補も生成する。`false` を指定すると v6 より前と同じくこれらの候補を作らない。ただし、グルーピングした未知語の内側から始まる未知語など、その後の変更による出力の違いは残る。[Segmenter](../lindera/segmenter.md#未知語のグルーピング) を参照 |
| `break_characters` | string | `"・"` | 区切り文字（文字列の各文字）。どのモードでも未知語は区切り文字と他の文字の境目をまたがず、decompose モードではシステム辞書の語もまたがない（ユーザー辞書の語と、区切り文字だけからなる語は残る）。空の文字列で MeCab と同じ分割になり、`ジョン・レノン` は区切っても `レノン・ジョン` は 1 語のまま。[区切り文字](../lindera/segmenter.md#区切り文字)を参照 |
| `space_penalty` | bool または object | *(辞書同梱のルール、あれば)* | 左側空白ペナルティ（mecab-ko の `left-space-penalty-factor`）。直前に空白があり、先頭品詞タグが一覧にある候補にコストを加算する。省略または `null` で辞書が `metadata.json` に同梱するルールを使用（ko-dic は mecab-ko-dic のルールを同梱するため ko-dic ではデフォルトでオン。他の同梱辞書はルールを持たない）、`false` でオフ、`true` で辞書のルールを要求（同梱しない辞書ではエラー）、オブジェクト `{"rules": [{"pos": [...], "cost": n}, ...]}` で明示的なルールを指定。[Segmenter](../lindera/segmenter.md#左側空白ペナルティ韓国語) を参照 |

```shell
% export LINDERA_CONFIG_FILE=./resources/config/lindera.yml
```

```rust
use std::path::PathBuf;

use lindera::analysis::tokenizer::TokenizerBuilder;
use lindera::LinderaResult;

fn main() -> LinderaResult<()> {
    // 設定ファイルからトークナイザーの設定を読み込む
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../resources")
        .join("config")
        .join("lindera.yml");

    let builder = TokenizerBuilder::from_file(&path)?;

    let tokenizer = builder.build()?;

    let text = "Ｌｉｎｄｅｒａは形態素解析ｴﾝｼﾞﾝです。ユーザー辞書も利用可能です。".to_string();
    println!("text: {text}");

    let tokens = tokenizer.tokenize(&text)?;

    for mut token in tokens {
        let details = token.details().join(",");
        println!(
            "token: {:?}, start: {}, end: {}, details: {details}",
            token.surface, token.byte_start, token.byte_end
        );
    }

    Ok(())
}
```

## コードで渡す設定

ファイルを使わずに、同じ設定をプログラムから値で渡せます。Rust では `TokenizerBuilder::from_config` を使います。

```rust
use lindera::LinderaResult;
use lindera::analysis::tokenizer::TokenizerBuilder;
use serde_json::json;

fn main() -> LinderaResult<()> {
    let tokenizer = TokenizerBuilder::from_config(json!({
        "segmenter": {"mode": "normal", "dictionary": "embedded://ipadic"},
        "character_filters": [{"kind": "unicode_normalize", "args": {"kind": "nfkc"}}],
        "token_filters": [{"kind": "lowercase"}],
    }))?
    .build()?;

    for token in tokenizer.tokenize("Ｌｉｎｄｅｒａを使う")? {
        println!("{}", token.surface);
    }
    Ok(())
}
```

次のように表示します。

```text
lindera
を
使う
```

どのバインディングにも同じものがあり、その言語の値か JSON のテキストを受け取ります。

| 言語 | メソッド | 何も設定しないとき |
| --- | --- | --- |
| Rust | `TokenizerBuilder::from_config(json!({...}))` | `json!({})` |
| Python | `TokenizerBuilder.from_config({...})` | `{}` |
| Node.js、WebAssembly | `TokenizerBuilder.fromConfig({ ... })` | `{}` |
| Ruby | `Lindera::TokenizerBuilder.from_config({ ... })` | `{}` |
| PHP | `Lindera\TokenizerBuilder::fromConfig([...])` | `[]` |
| Go | `NewTokenizerBuilderFromConfig(config)` | `nil` |
| .NET | `TokenizerBuilder.FromConfig(config)` | 空の辞書か `"{}"` |
| Java、Kotlin、Android | `TokenizerBuilder.fromConfig(config)` | `Map.of()` か `"{}"` |
| C | `lindera_tokenizer_builder_from_config` | 空のテキストか `"{}"` |

`from_config` は環境変数を読みません。新しいビルダー（`TokenizerBuilder::new()`）は、`LINDERA_CONFIG_FILE` が指すファイルを読みます。検索エンジンのプラグインのように、自分のためにトークナイザーを作るライブラリは、空の設定から始めて、必要なものだけを設定してください。こうすると、どの環境でも同じトークンになります。

設定と、その中の `segmenter` は、マッピングでなければなりません。そうでないときは `from_config` がエラーを返し、ファイルのときは `from_file` がエラーを返します。辞書・モード・フィルタの間違いは、トークナイザーを作るときに報告されます。

## 設定の書き間違い

次の間違いがあると、ファイルでもコードでも、Lindera は警告を出し、その設定を無視します。v8.0.0 ではエラーになります。

- Lindera が知らないキー。フィルタの `args` や `space_penalty` の中のキーも含む
- このページと[フィルタ](./filters.md)の表と違う型の値。`true` の代わりのテキスト `"true"` や、負の `max_grouping_len` など。`skip_whitespace` のように、今でもエラーになる設定もある
- リストでない `character_filters` や `token_filters`、`kind` の無いフィルタ、マッピングでない `args`
- フィルタ `mapping` の `mapping` にある、文字列でない値。引用符の無い `1` など。テキストを消すときは、`null` ではなく空の文字列（`""`）を書く

ほかの場所では、値の無い設定（YAML では `null`）に警告は出ません。ほとんどの設定では、キーを書かないのと同じです。`mode` のように `null` をエラーにする設定も一部にあり、[`korean_number`](./filters.md#korean_number) の `tags` では、すべてのトークンという意味になります。

たとえば、次の設定には間違いが 3 つあります。

```yaml
segmenter:
  mode: "normal"
  dictionary: "embedded://ipadic"
  keep_whitespace: "true"

token_filter:
  - kind: "lowercase"

token_filters:
  - kind: "length"
    args:
      minimum: 2
```

それぞれについて警告が出ます。

```text
Warning: unknown key `token_filter` in the tokenizer configuration, which takes `segmenter`, `character_filters` and `token_filters`; it is ignored, and will be an error in v8.0.0
Warning: `keep_whitespace` of `segmenter` must be a boolean, got "true"; it is ignored, and will be an error in v8.0.0
Warning: unknown argument `minimum` of the token filter `length`, which takes `min` and `max`; it is ignored, and will be an error in v8.0.0
```

フィルタの引数は、名前でビルダーに追加するとき、フィルタを単独で作るとき、CLI のオプション `--char-filter` と `--token-filter` で渡すときも、同じように調べます。

同じ警告は、トークナイザーをいくつ作っても、1 つのプロセスで 1 回だけ出ます。違う警告も 100 件までです。警告は標準エラー出力に書きます。WebAssembly では `console.warn` に、Android ではログ（logcat）にタグ `lindera` で書きます。
