# Configuration

Lindera is able to read YAML format configuration files.
Specify the path to the following file in the environment variable `LINDERA_CONFIG_FILE`. You can use it easily without having to code the behavior of the tokenizer in Rust code.

```yaml
segmenter:
  mode: "normal"
  dictionary: "embedded://ipadic"
  # user_dictionary: "./resources/user_dict/ipadic_simple_userdic.csv"
  # keep_whitespace: false
  # skip_whitespace: false # skip whitespace in the lattice, as MeCab does; on by default except for SudachiDict. false keeps whitespace nodes (pre-v7)
  # use_mmap: false # only meaningful for filesystem (non-embedded://) dictionaries
  # max_grouping_len: 24 # cap on unknown-word grouping; omit or 0 for unbounded
  # unknown_word_ladder: true # emit shorter unknown-word candidates (default: true)
  # break_characters: "・" # no unknown word, nor in decompose mode any system-dictionary word, crosses a boundary of these characters (default: "・"); "" splits as MeCab does
  # space_penalty: false # left-space penalty (Korean); on by default for dictionaries that ship rules (ko-dic). false turns it off, an object gives explicit rules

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

## Segmenter Options

| Key | Type | Default | Description |
| --- | --- | --- | --- |
| `mode` | string or object | `"normal"` | Segmentation mode: `"normal"` or `"decompose"`. An object sets the penalties of decompose mode: `{"decompose": {"kanji_penalty_length_threshold": 2, "kanji_penalty_length_penalty": 3000, "other_penalty_length_threshold": 7, "other_penalty_length_penalty": 1700}}`, which are the defaults |
| `dictionary` | string | *(required)* | Dictionary URI, e.g. `"embedded://ipadic"` |
| `user_dictionary` | string | *(none)* | Path to a user dictionary |
| `keep_whitespace` | bool | `false` | Emit whitespace tokens. Whitespace then also stays in the lattice, so the other tokens can differ from those of the default output, which skips whitespace as MeCab does |
| `skip_whitespace` | bool | *(the dictionary's: `true`, `false` for SudachiDict)* | With `keep_whitespace` false, skip whitespace in the lattice so the words on either side connect directly, as in MeCab. `false` keeps whitespace in the lattice as a node of its own (a whitespace dictionary entry or the `SPACE` unknown word), as before v7; with ko-dic, whose connection costs for that node are all zero, every space then resets the connection context. Omitted or `null` keeps the default from the dictionary's `metadata.json`. See [Segmenter](../lindera/segmenter.md#whitespace-handling) |
| `use_mmap` | bool | on when the `mmap` feature is compiled in (the default) | Memory-map the dictionary; only meaningful for filesystem (non-`embedded://`) dictionaries, and ignored without the `mmap` feature |
| `max_grouping_len` | integer | *(unbounded)* | Cap on unknown-word grouping, in characters **beyond the first**, matching MeCab's `max-grouping-size` (MeCab defaults to 24). Applied at each position: a run longer than the cap is not grouped there, the single-character candidate (plus the length ladder and dictionary words) remains, and the remaining tail is grouped again once it fits, so no unknown token exceeds cap+1 characters. Omitting the key, or setting `0`, leaves grouping unbounded |
| `unknown_word_ladder` | bool | `true` | Also emit the shorter unknown-word candidates up to the `LENGTH` field in `char.def` of the character's default category, as MeCab and Vibrato do. `false` leaves them out, as before v6; other changes since then, such as unknown words that start inside a grouped run, still apply. See [Segmenter](../lindera/segmenter.md#unknown-word-grouping) |
| `break_characters` | string | `"・"` | Break characters, each character of the string: no unknown word crosses a boundary between a break character and another character, in every mode, and in decompose mode no system-dictionary word does either (user-dictionary words and words of break characters only stay). An empty string gives MeCab's segmentation, which keeps `レノン・ジョン` whole while splitting `ジョン・レノン`. See [Break Characters](../lindera/segmenter.md#break-characters) |
| `space_penalty` | bool or object | *(the dictionary's rules, if any)* | Left-space penalty (mecab-ko's `left-space-penalty-factor`): a candidate that starts right after whitespace and whose first part-of-speech tag is listed gets the cost added. Omitted or `null` keeps the rules the dictionary ships in its `metadata.json` (ko-dic ships mecab-ko-dic's, so the penalty is on by default for ko-dic; the other bundled dictionaries ship none); `false` turns it off; `true` requires the dictionary's rules (an error when it ships none); an object `{"rules": [{"pos": [...], "cost": n}, ...]}` gives explicit rules. See [Segmenter](../lindera/segmenter.md#left-space-penalty-korean) |

```shell
% export LINDERA_CONFIG_FILE=./resources/config/lindera.yml
```

```rust
use std::path::PathBuf;

use lindera::analysis::tokenizer::TokenizerBuilder;
use lindera::LinderaResult;

fn main() -> LinderaResult<()> {
    // Load tokenizer configuration from file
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

## Configuration in Code

A program can give the same settings as a value, without a file. `TokenizerBuilder::from_config` takes them in Rust:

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

It prints:

```text
lindera
を
使う
```

Every binding has the same, with a value of the language or a JSON text:

| Language | Method | Without settings |
| --- | --- | --- |
| Rust | `TokenizerBuilder::from_config(json!({...}))` | `json!({})` |
| Python | `TokenizerBuilder.from_config({...})` | `{}` |
| Node.js, WebAssembly | `TokenizerBuilder.fromConfig({ ... })` | `{}` |
| Ruby | `Lindera::TokenizerBuilder.from_config({ ... })` | `{}` |
| PHP | `Lindera\TokenizerBuilder::fromConfig([...])` | `[]` |
| Go | `NewTokenizerBuilderFromConfig(config)` | `nil` |
| .NET | `TokenizerBuilder.FromConfig(config)` | An empty dictionary, or `"{}"` |
| Java, Kotlin, Android | `TokenizerBuilder.fromConfig(config)` | `Map.of()` or `"{}"` |
| C | `lindera_tokenizer_builder_from_config` | An empty text, or `"{}"` |

`from_config` does not read the environment, while a new builder (`TokenizerBuilder::new()`) reads the file that `LINDERA_CONFIG_FILE` names. A library that makes a tokenizer for itself, such as a plugin of a search engine, should start from an empty configuration and set what it needs: its tokens are then the same in every environment.

The configuration and its `segmenter` must be mappings, or `from_config` fails, and so does `from_file` for a file. Building the tokenizer reports a dictionary, a mode or a filter that is invalid.

## Mistakes in a Configuration

Lindera warns about these mistakes, in a file as in code, and ignores the setting. In v8.0.0 they will be errors:

- A key that Lindera does not know, also in the `args` of a filter and in `space_penalty`
- A value of another type than the tables of this page and of [Filters](./filters.md) say, such as the text `"true"` for `true`, or a negative `max_grouping_len`. Some settings, such as `skip_whitespace`, already fail for one
- `character_filters` or `token_filters` that is not a list, a filter without `kind`, and `args` that is not a mapping
- A value in the `mapping` of the filters `mapping` that is not a string, such as `1` without quotes. To delete a text, write an empty string (`""`), not `null`

Elsewhere there is no warning for a setting without a value, which is `null` in YAML. For most settings it is the same as leaving the key out. A few, such as `mode`, fail for it, and for `tags` of [`korean_number`](./filters.md#korean_number) it stands for every token.

For example, this configuration has three mistakes:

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

The warnings name them:

```text
Warning: unknown key `token_filter` in the tokenizer configuration, which takes `segmenter`, `character_filters` and `token_filters`; it is ignored, and will be an error in v8.0.0
Warning: `keep_whitespace` of `segmenter` must be a boolean, got "true"; it is ignored, and will be an error in v8.0.0
Warning: unknown argument `minimum` of the token filter `length`, which takes `min` and `max`; it is ignored, and will be an error in v8.0.0
```

The arguments of a filter are checked in the same way when it is appended to a builder by its name, when it is made on its own, and in the options `--char-filter` and `--token-filter` of the CLI.

The same warning is written once per process, however many tokenizers are made, and no more than 100 different ones are. Warnings go to standard error, in WebAssembly to `console.warn`, and on Android to the log (logcat) with the tag `lindera`.
