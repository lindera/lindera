# Text Processing Pipeline

Lindera Python supports a composable text processing pipeline that applies character filters before tokenization and token filters after tokenization. Filters are added to the `TokenizerBuilder` and executed in the order they are appended.

```text
Input Text
  --> Character Filters (preprocessing)
  --> Tokenization
  --> Token Filters (postprocessing)
  --> Output Tokens
```

## Filters as Objects

The sections below append a filter by its name and its arguments. A filter can also be made first, as an object, and given to the same methods of the `TokenizerBuilder`:

```python
from lindera import CharacterFilter, TokenFilter, TokenizerBuilder

normalize = CharacterFilter("unicode_normalize", {"kind": "nfkc"})
stop_tags = TokenFilter("japanese_stop_tags", {"tags": ["助詞,連体化"]})

tokenizer = (
    TokenizerBuilder()
    .set_dictionary("embedded://ipadic")
    .append_character_filter(normalize)
    .append_token_filter(stop_tags)
    .build()
)
print(" / ".join(token.surface for token in tokenizer.tokenize("㍿の本")))
```

```text
株式会社 / 本
```

The tokenizer applies the filters in the order they were appended, whether they were given by name or as objects, and one builder takes both. One object can go into several builders.

A name that is no filter fails when the object is made, and so do arguments that the filter cannot work with, such as a `kind` that `unicode_normalize` does not have. For a filter given by name, they fail when `build` builds the tokenizer. Some mistakes, such as an argument that the filter does not know, are ignored with a warning in v7, and will be errors in v8.0.0: see [Mistakes in a Configuration](../lindera-analysis/configuration.md#mistakes-in-a-configuration).

An object can also be applied without a tokenizer: see [Filters on Their Own](#filters-on-their-own).

## Character Filters

Character filters transform the input text before tokenization.

### unicode_normalize

Applies Unicode normalization to the input text.

```python
from lindera import TokenizerBuilder

tokenizer = (
    TokenizerBuilder()
    .set_dictionary("embedded://ipadic")
    .append_character_filter("unicode_normalize", {"kind": "nfkc"})
    .build()
)
```

Supported normalization forms: `"nfc"`, `"nfkc"`, `"nfd"`, `"nfkd"`.

### mapping

Replaces characters or strings according to a mapping table.

```python
tokenizer = (
    TokenizerBuilder()
    .set_dictionary("embedded://ipadic")
    .append_character_filter("mapping", {
        "mapping": {
            "\u30fc": "-",
            "\uff5e": "~",
        }
    })
    .build()
)
```

### japanese_iteration_mark

Resolves Japanese iteration marks (odoriji) into their full forms.

```python
tokenizer = (
    TokenizerBuilder()
    .set_dictionary("embedded://ipadic")
    .append_character_filter("japanese_iteration_mark", {
        "normalize_kanji": True,
        "normalize_kana": True,
    })
    .build()
)
```

## Token Filters

Token filters transform or remove tokens after tokenization.

### lowercase

Converts token surface forms to lowercase.

```python
tokenizer = (
    TokenizerBuilder()
    .set_dictionary("embedded://ipadic")
    .append_token_filter("lowercase", {})
    .build()
)
```

### japanese_base_form

Replaces inflected forms with their base (dictionary) form using the morphological details from the dictionary.

```python
tokenizer = (
    TokenizerBuilder()
    .set_dictionary("embedded://ipadic")
    .append_token_filter("japanese_base_form", {})
    .build()
)
```

### japanese_stop_tags

Removes tokens whose part-of-speech matches any of the specified tags.

```python
tokenizer = (
    TokenizerBuilder()
    .set_dictionary("embedded://ipadic")
    .append_token_filter("japanese_stop_tags", {
        "tags": ["助詞,格助詞,一般", "助詞,係助詞", "助詞,連体化", "助動詞"],
    })
    .build()
)
```

Tags are normalized to exactly four comma-separated levels (missing levels are padded with `*`) and compared for exact equality against the four part-of-speech details of each token, starting at the field named `part_of_speech` in the dictionary schema (or at the first detail when the schema has no such field). A bare `助詞` therefore never matches IPADIC particle tokens — they always carry a subcategory such as `助詞,係助詞` — while a bare `助動詞` does match, because auxiliary verbs have no subcategory (`助動詞,*,*,*`).

### japanese_keep_tags

Keeps only tokens whose part-of-speech matches one of the specified tags. All other tokens are removed. The following keeps only general nouns:

```python
tokenizer = (
    TokenizerBuilder()
    .set_dictionary("embedded://ipadic")
    .append_token_filter("japanese_keep_tags", {
        "tags": ["名詞,一般"],
    })
    .build()
)
```

## Complete Pipeline Example

The following example combines multiple character filters and token filters into a single pipeline:

```python
from lindera import Mode, TokenizerBuilder

tokenizer = (
    TokenizerBuilder()
    .set_mode(Mode.normal())
    .set_dictionary("embedded://ipadic")
    # Preprocessing
    .append_character_filter("unicode_normalize", {"kind": "nfkc"})
    .append_character_filter("japanese_iteration_mark", {
        "normalize_kanji": True,
        "normalize_kana": True,
    })
    # Postprocessing
    .append_token_filter("japanese_base_form", {})
    .append_token_filter("japanese_stop_tags", {
        "tags": ["助詞,格助詞,一般", "助詞,係助詞", "助詞,連体化", "助動詞", "記号,句点", "記号,読点"],
    })
    .append_token_filter("lowercase", {})
    .build()
)

tokens = tokenizer.tokenize("Ｌｉｎｄｅｒａは形態素解析を行うライブラリです。")
for token in tokens:
    print(f"{token.surface}\t{','.join(token.details)}")
```

In this pipeline:

1. `unicode_normalize` converts full-width characters to half-width (NFKC normalization)
2. `japanese_iteration_mark` resolves iteration marks
3. `japanese_base_form` converts inflected tokens to base form
4. `japanese_stop_tags` removes particles, auxiliary verbs, and punctuation
5. `lowercase` normalizes alphabetic characters to lowercase

## Filters on Their Own

A filter is also an object: a [`CharacterFilter`](./tokenizer_api.md#characterfilter) or a [`TokenFilter`](./tokenizer_api.md#tokenfilter). It takes the same name and arguments as the methods of the builder, and can be applied without them:

```python
from lindera import CharacterFilter, TokenFilter, Tokenizer, load_dictionary

dictionary = load_dictionary("embedded://ipadic")
normalize = CharacterFilter("unicode_normalize", {"kind": "nfkc"})
base_form = TokenFilter("japanese_base_form")
stop_tags = TokenFilter("japanese_stop_tags", {
    "tags": ["助詞,連体化", "助詞,格助詞,一般", "助動詞", "記号,句点"],
})

text = "㍿リンデラの本を読んだ。"
filtered = normalize.apply(text)
tokens = Tokenizer(dictionary).tokenize(filtered.text)
tokens = base_form.apply(tokens, dictionary)
tokens = stop_tags.apply(tokens, dictionary)

original = text.encode()
for token in tokens:
    start = filtered.correct_start_offset(token.byte_start)
    end = filtered.correct_end_offset(token.byte_end)
    print(f"{token.surface}\t{start}-{end}\t{original[start:end].decode()}")
```

```text
株式会社	0-3	㍿
リンデラ	3-15	リンデラ
本	18-21	本
読む	24-30	読ん
```

`correct_start_offset` and `correct_end_offset` give the offsets in the text before the filter: the offsets of the tokens are those of `filtered.text`, where `㍿` has become `株式会社`. Correct them after the token filters, and, with several character filters, by the last one first.

Appended to a `TokenizerBuilder`, as in [Filters as Objects](#filters-as-objects), the same filters give the tokens above. The tokenizer corrects the offsets itself, so they are those of the original text.

One filter can be used any number of times, by several threads, and in several builders.
