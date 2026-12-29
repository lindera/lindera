# Text Processing Pipeline

A tokenizer can change the text before it tokenizes it, and the tokens after: character filters run on the text, and token filters on the tokens. In Lindera .NET a filter is appended to a `TokenizerBuilder`, and the filters run in the order they were appended.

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
| `AppendCharacterFilter(string kind, string? argsJson = null)`, `AppendCharacterFilter(string kind, IReadOnlyDictionary<string, object?> args)` | Appends a character filter |
| `AppendTokenFilter(string kind, string? argsJson = null)`, `AppendTokenFilter(string kind, IReadOnlyDictionary<string, object?> args)` | Appends a token filter |

`kind` is the name of the filter. Its arguments are a JSON object as text, or null for none:

```csharp
using TokenizerBuilder builder = new TokenizerBuilder()
    .SetDictionary("embedded://ipadic")
    .AppendTokenFilter("japanese_stop_tags", """{"tags": ["助詞,係助詞", "助動詞"]}""");
using Tokenizer tokenizer = builder.Build();
Console.WriteLine(string.Join(" / ", tokenizer.Tokenize("東京は晴れです").Select(t => t.Surface)));
```

This prints `東京 / 晴れ`. (`embedded://ipadic` names the dictionary a library was built with; with the library of the package it is the path of a directory.)

They can also be a dictionary of values:

```csharp
using TokenizerBuilder builder = new TokenizerBuilder()
    .SetDictionary("embedded://ipadic")
    .AppendTokenFilter("japanese_stop_tags", new Dictionary<string, object?>
    {
        ["tags"] = new[] { "助詞,係助詞", "助動詞" },
    });
```

A value is a string, a number, a boolean, null, or a list or a dictionary of these; a `JsonElement` and a `JsonNode` of `System.Text.Json` are values too. The package writes them as JSON without reflection, so this works in a program that is trimmed or compiled with Native AOT. A value of another type, such as an object of a class of the program, is an `ArgumentException`: make it JSON with `System.Text.Json`, and pass the text.

JSON that is not valid is a `LinderaException` of the kind `InvalidArgument`, at once. A name that is no filter, and arguments a filter cannot work with, fail when `Build` builds the tokenizer.

A tokenizer made with [`Tokenizer.Create`](./tokenizer_api.md#a-tokenizer-from-a-dictionary) has no filters; a builder makes one with filters.

## Filters as Objects

A filter can also be made first, as a `CharacterFilter` or a `TokenFilter`, and given to the same methods:

```csharp
using var normalize = new CharacterFilter("unicode_normalize", """{"kind": "nfkc"}""");
using var stopTags = new TokenFilter("japanese_stop_tags", """{"tags": ["助詞,連体化"]}""");

using TokenizerBuilder builder = new TokenizerBuilder()
    .SetDictionary("embedded://ipadic")
    .AppendCharacterFilter(normalize)
    .AppendTokenFilter(stopTags);
using Tokenizer tokenizer = builder.Build();
Console.WriteLine(string.Join(" / ", tokenizer.Tokenize("㍿の本").Select(t => t.Surface)));
```

Expected output:

```text
株式会社 / 本
```

The tokenizer applies the filters in the order they were appended, whether they were given by name or as objects, and one builder takes both. One object can go into several builders.

A name that is no filter fails when the object is made, and so do arguments that the filter cannot work with, such as a `kind` that `unicode_normalize` does not have. For a filter given by name, they fail when `Build` builds the tokenizer. Some mistakes, such as an argument that the filter does not know, are ignored with a warning in v7, and will be errors in v8.0.0: see [Mistakes in a Configuration](../lindera-analysis/configuration.md#mistakes-in-a-configuration).

An object can also be applied without a tokenizer: see [Filters on Their Own](#filters-on-their-own).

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

A token filter that rewrites the surface (`lowercase`, `japanese_base_form`) leaves `Start` and `End` on the range of the original text, which is then not the surface.

## Complete Pipeline Example

The example below combines two character filters and three token filters into a single pipeline:

```csharp
using TokenizerBuilder builder = new TokenizerBuilder()
    .SetDictionary("embedded://ipadic")
    // Full-width letters become half-width (NFKC).
    .AppendCharacterFilter("unicode_normalize", """{"kind": "nfkc"}""")
    // Iteration marks become the characters they repeat.
    .AppendCharacterFilter("japanese_iteration_mark", """{"normalize_kanji": true, "normalize_kana": true}""")
    // An inflected word becomes its base form.
    .AppendTokenFilter("japanese_base_form")
    // Particles, auxiliary verbs and punctuation are removed.
    .AppendTokenFilter("japanese_stop_tags", """
        {"tags": ["助詞,格助詞,一般", "助詞,係助詞", "助詞,連体化", "助動詞", "記号,句点", "記号,読点"]}
        """)
    // Letters become lower case.
    .AppendTokenFilter("lowercase");
using Tokenizer tokenizer = builder.Build();

foreach (Token token in tokenizer.Tokenize("Ｌｉｎｄｅｒａは形態素解析を行うライブラリです。"))
{
    Console.WriteLine($"{token.Surface}\t{string.Join(',', token.Details)}");
}
Console.WriteLine("EOS");
```

Expected output:

```text
lindera	名詞,固有名詞,組織,*,*,*,*,*,*
形態素	名詞,一般,*,*,*,*,形態素,ケイタイソ,ケイタイソ
解析	名詞,サ変接続,*,*,*,*,解析,カイセキ,カイセキ
行う	動詞,自立,*,*,五段・ワ行促音便,基本形,行う,オコナウ,オコナウ
ライブラリ	名詞,一般,*,*,*,*,ライブラリ,ライブラリ,ライブラリ
EOS
```

In this pipeline:

1. `unicode_normalize` converts full-width characters to half-width (NFKC normalization)
2. `japanese_iteration_mark` resolves iteration marks
3. `japanese_base_form` converts inflected tokens to base form
4. `japanese_stop_tags` removes particles, auxiliary verbs, and punctuation
5. `lowercase` normalizes alphabetic characters to lowercase

The code above is a test of the package (`The_complete_pipeline` in `lindera-dotnet/tests/Lindera.Tests/DocsExamplesTests.cs`), which checks its output; the filters of the tables are checked by `PipelineTests.cs`.

## Filters on Their Own

A `CharacterFilter` and a `TokenFilter` are filters as objects. They can be applied one by one, to look at each step or to put something of your own between two of them, and the same objects can be appended to a builder.

```csharp
using Dictionary dictionary = Dictionary.Load("embedded://ipadic");

using var normalize = new CharacterFilter("unicode_normalize", new Dictionary<string, object?> { ["kind"] = "nfkc" });
using var baseForm = new TokenFilter("japanese_base_form");
using var stopTags = new TokenFilter("japanese_stop_tags", new Dictionary<string, object?>
{
    ["tags"] = new[] { "助詞,連体化", "助詞,格助詞,一般", "助動詞", "記号,句点" },
});
```

A name that is no filter, and arguments the filter cannot work with, fail here, and not when a tokenizer is built.

```csharp
// The character filter runs on the text, a tokenizer without
// filters splits it, and the token filters run on the tokens.
string text = "㍿リンデラの本を読んだ。";
FilteredText filtered = normalize.Apply(text);
using Tokenizer tokenizer = Tokenizer.Create(dictionary);
IReadOnlyList<Token> tokens = tokenizer.Tokenize(filtered.Text);
tokens = baseForm.Apply(tokens, dictionary);
tokens = stopTags.Apply(tokens, dictionary);

// The offsets of the tokens are those of the filtered text.
foreach (Token token in tokens)
{
    int start = filtered.CorrectStartOffset(token.Start);
    int end = filtered.CorrectEndOffset(token.End);
    Console.WriteLine($"{token.Surface}\t{start}-{end}\t{text[start..end]}");
}
```

Expected output:

```text
株式会社	0-1	㍿
リンデラ	1-5	リンデラ
本	6-7	本
読む	8-10	読ん
```

The offsets of the tokens are those of the filtered text, where `㍿` has become `株式会社`. `CorrectStartOffset` gives where a token starts in the text before the filter, and `CorrectEndOffset` where it ends. Correct the offsets after the token filters, and, with several character filters, by the text of the last one first.

`TokenFilter.Apply` takes the dictionary of the tokens, because the filters read its schema, which names the details. It returns new tokens, and leaves the ones it was given as they are.

Appended to a `TokenizerBuilder`, as in [Filters as Objects](#filters-as-objects), the same filters give the tokens above. The tokenizer corrects the offsets itself, so they are those of the original text.

One filter can be used any number of times, by several threads at the same time, and in several builders. The builder and its tokenizers do not need the filters and the dictionary afterwards, which can be disposed before them.

The code above is a test of the package (`Filters_on_their_own` in `DocsExamplesTests.cs`), which checks its output.
