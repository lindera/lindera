# Text Processing Pipeline

A tokenizer can change the text before it tokenizes it, and the tokens after: character filters run on the text, and token filters on the tokens. In Lindera Java a filter is appended to a `TokenizerBuilder`, and the filters run in the order they were appended.

```text
Input Text
  --> Character Filters (preprocessing)
  --> Tokenization
  --> Token Filters (postprocessing)
  --> Output Tokens
```

> [!NOTE]
> This page shows a few commonly used filters as examples -- it is **not** the complete list.
> See [Filters](../lindera-analysis/filters.md) for the full, authoritative catalogue of every
> character and token filter that `lindera-analysis` ships, including parameters and examples.

## Appending a filter

| Method of `TokenizerBuilder` | What it does |
| --- | --- |
| `appendCharacterFilter(String kind)`, `appendCharacterFilter(String kind, String argsJson)` | Appends a character filter |
| `appendTokenFilter(String kind)`, `appendTokenFilter(String kind, String argsJson)` | Appends a token filter |

`kind` is the name of the filter, and `argsJson` its arguments as a JSON object:

```java
try (TokenizerBuilder builder = new TokenizerBuilder()
        .setDictionary("embedded://ipadic")
        .appendTokenFilter("japanese_stop_tags", "{\"tags\": [\"助詞,係助詞\", \"助動詞\"]}");
    Tokenizer tokenizer = builder.build()) {
  System.out.println(tokenizer.tokenize("東京は晴れです").stream()
      .map(Token::surface).collect(Collectors.joining(" / ")));
}
```

This prints `東京 / 晴れ`. (`embedded://ipadic` names the dictionary a native library was built with; with the library of the jar it is the path of a directory.)

A text block of Java writes the JSON without escaping its quotes:

```java
.appendTokenFilter("japanese_stop_tags", """
    {"tags": ["助詞,係助詞", "助動詞"]}
    """)
```

The jar takes JSON text, so that it needs no library of JSON; a program that has its arguments as values makes them JSON with the library it uses (Jackson, Gson). JSON that is not valid, or not an object, is a `LinderaException` of the kind `INVALID_ARGUMENT`, at once. A name that is no filter, and arguments a filter does not take, fail when `build` builds the tokenizer.

A tokenizer made with [`Tokenizer.create`](./tokenizer_api.md#a-tokenizer-from-a-dictionary) has no filters; a builder makes one with filters.

## Character Filters

Character filters transform the input text before tokenization. The last column is what the filter does to a text, with IPADIC.

| Filter | Arguments | What it does | Example |
| --- | --- | --- | --- |
| `unicode_normalize` | `{"kind": "nfkc"}` | Applies a Unicode normalization form: `nfc`, `nfkc`, `nfd` or `nfkd` | `Ｌｉｎｄｅｒａ` becomes `Lindera` |
| `mapping` | `{"mapping": {"リンデラ": "Lindera"}}` | Replaces the strings that are the keys of a table with their values | `リンデラは` becomes `Lindera` / `は` |
| `japanese_iteration_mark` | `{"normalize_kanji": true, "normalize_kana": true}` | Replaces the Japanese iteration marks (odoriji) with the characters they repeat | `時々` becomes `時時` |

## Token Filters

Token filters transform or remove tokens after tokenization. The last column is what the filter does to the tokens of a text, with IPADIC.

| Filter | Arguments | What it does | Example |
| --- | --- | --- | --- |
| `lowercase` | none | Converts the surfaces of the tokens to lower case | `Lindera` becomes `lindera` |
| `japanese_base_form` | none | Replaces an inflected form with its base (dictionary) form, from the details of the dictionary | `食べ` / `た` becomes `食べる` / `た` |
| `japanese_stop_tags` | `{"tags": ["助詞,格助詞,一般", "助詞,係助詞", "助詞,連体化", "助動詞"]}` | Removes the tokens whose part of speech is one of the tags | `東京` / `は` / `晴れ` / `です` becomes `東京` / `晴れ` |
| `japanese_keep_tags` | `{"tags": ["名詞,一般"]}` | Keeps only the tokens whose part of speech is one of the tags | `形態素` / `解析` / `を` / `行う` becomes `形態素` |
| `japanese_katakana_stem` | `{"min": 3}` | Removes a trailing prolonged sound mark from the katakana tokens longer than `min` characters | `ライブラリー` becomes `ライブラリ` |

> [!NOTE]
> Tags are normalized to exactly four comma-separated levels (missing levels are padded with `*`)
> and compared for exact equality against the four part-of-speech details of each token, starting
> at the field named `part_of_speech` in the dictionary schema (or at the first detail when the
> schema has no such field). A bare `助詞` therefore never matches IPADIC particle tokens — they
> always carry a subcategory such as `助詞,係助詞` — while a bare `助動詞` does match, because
> auxiliary verbs have no subcategory (`助動詞,*,*,*`).

A token filter that rewrites the surface (`lowercase`, `japanese_base_form`) leaves `start()` and `end()` on the range of the original text, which is then not the surface.

## Complete Pipeline Example

The example below combines two character filters and three token filters into a single pipeline:

```java
try (TokenizerBuilder builder = new TokenizerBuilder()
        .setDictionary("embedded://ipadic")
        // Full-width letters become half-width (NFKC).
        .appendCharacterFilter("unicode_normalize", "{\"kind\": \"nfkc\"}")
        // Iteration marks become the characters they repeat.
        .appendCharacterFilter(
            "japanese_iteration_mark",
            "{\"normalize_kanji\": true, \"normalize_kana\": true}")
        // An inflected word becomes its base form.
        .appendTokenFilter("japanese_base_form")
        // Particles, auxiliary verbs and punctuation are removed.
        .appendTokenFilter(
            "japanese_stop_tags",
            """
            {"tags": ["助詞,格助詞,一般", "助詞,係助詞", "助詞,連体化", "助動詞", "記号,句点", "記号,読点"]}
            """)
        // Letters become lower case.
        .appendTokenFilter("lowercase");
    Tokenizer tokenizer = builder.build()) {
  for (Token token : tokenizer.tokenize("Ｌｉｎｄｅｒａは形態素解析を行うライブラリです。")) {
    System.out.println(token.surface() + "\t" + String.join(",", token.details()));
  }
  System.out.println("EOS");
}
```

Expected output:

```text
lindera    名詞,固有名詞,組織,*,*,*,*,*,*
形態素    名詞,一般,*,*,*,*,形態素,ケイタイソ,ケイタイソ
解析    名詞,サ変接続,*,*,*,*,解析,カイセキ,カイセキ
行う    動詞,自立,*,*,五段・ワ行促音便,基本形,行う,オコナウ,オコナウ
ライブラリ    名詞,一般,*,*,*,*,ライブラリ,ライブラリ,ライブラリ
EOS
```

In this pipeline:

1. `unicode_normalize` converts full-width characters to half-width (NFKC normalization)
2. `japanese_iteration_mark` resolves iteration marks
3. `japanese_base_form` converts inflected tokens to base form
4. `japanese_stop_tags` removes particles, auxiliary verbs, and punctuation
5. `lowercase` normalizes alphabetic characters to lowercase

The code above is a test of the jar (`theCompletePipeline` in `lindera-java/src/test/java/dev/lindera/PipelineTest.java`), which checks its output; the filters of the tables are checked by the same test class.
