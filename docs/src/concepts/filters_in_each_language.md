# Filters in Each Language

A filter is an object in Rust and in every binding: it is made from its name and its arguments, applied on its own, and appended to a tokenizer. The parts, their arguments and their results are the same everywhere, so a program in one language can be read, and written again, in another. This page puts the names next to each other. For what the filters do, see [Filters](../lindera-analysis/filters.md).

## The parts

In Python:

```python
from lindera import CharacterFilter, TokenFilter, Tokenizer, TokenizerBuilder, load_dictionary

dictionary = load_dictionary("embedded://ipadic")
normalize = CharacterFilter("unicode_normalize", {"kind": "nfkc"})
stop_tags = TokenFilter("japanese_stop_tags", {"tags": ["助詞,連体化"]})

# On their own
text = "㍿の本"
filtered = normalize.apply(text)
tokens = Tokenizer(dictionary).tokenize(filtered.text)
tokens = stop_tags.apply(tokens, dictionary)
print([(token.surface, filtered.correct_start_offset(token.byte_start)) for token in tokens])

# In a tokenizer
tokenizer = (
    TokenizerBuilder()
    .set_dictionary(dictionary)
    .append_character_filter(normalize)
    .append_token_filter(stop_tags)
    .build()
)
print([(token.surface, token.byte_start) for token in tokenizer.tokenize(text)])
```

```text
[('株式会社', 0), ('本', 6)]
[('株式会社', 0), ('本', 6)]
```

- A **character filter** takes a text and gives a filtered text, which knows where its offsets are in the text before the filter.
- A **token filter** takes the tokens and the dictionary they are of, and gives new tokens. The tokens it was given stay as they are.
- A **tokenizer builder** takes both kinds as objects, next to filters given by their names, and a dictionary that is loaded. The tokenizer it builds applies the filters in the order they were appended and corrects the offsets.

A name that is no filter, and arguments the filter cannot work with, fail when the filter is made. Some mistakes, such as an argument that the filter does not know, are ignored with a warning in v7, and will be errors in v8.0.0: see [Mistakes in a Configuration](../lindera-analysis/configuration.md#mistakes-in-a-configuration).

A filter does not change after it is made: one filter serves any number of texts and builders.

## Filters on their own

| Language | Make a filter | Apply a character filter | The filtered text | Apply a token filter |
| --- | --- | --- | --- | --- |
| Python | `CharacterFilter(kind, args)`, `TokenFilter(kind, args)` | `filter.apply(text)` | `text`, `correct_start_offset(offset)`, `correct_end_offset(offset)` | `filter.apply(tokens, dictionary)` |
| Node.js, WebAssembly | `new CharacterFilter(kind, args)`, `new TokenFilter(kind, args)` | `filter.apply(text)` | `text`, `correctStartOffset(offset)`, `correctEndOffset(offset)` | `filter.apply(tokens, dictionary)` |
| Ruby | `Lindera::CharacterFilter.new(kind, args)`, `Lindera::TokenFilter.new(kind, args)` | `filter.apply(text)` | `text`, `correct_start_offset(offset)`, `correct_end_offset(offset)` | `filter.apply(tokens, dictionary)` |
| PHP | `new Lindera\CharacterFilter($kind, $args)`, `new Lindera\TokenFilter($kind, $args)` | `$filter->apply($text)` | `$text`, `correctStartOffset($offset)`, `correctEndOffset($offset)` | `$filter->apply($tokens, $dictionary)` |
| Go | `NewCharacterFilter(kind, args)`, `NewTokenFilter(kind, args)` | `filter.Apply(text)` | `Text`, `CorrectStartOffset(offset)`, `CorrectEndOffset(offset)` | `filter.Apply(tokens, dictionary)` |
| .NET | `new CharacterFilter(kind, args)`, `new TokenFilter(kind, args)` | `filter.Apply(text)` | `Text`, `CorrectStartOffset(offset)`, `CorrectEndOffset(offset)` | `filter.Apply(tokens, dictionary)` |
| Java, Kotlin, Android | `CharacterFilter.create(kind, args)`, `TokenFilter.create(kind, args)` | `filter.apply(text)` | `text()`, `correctStartOffset(offset)`, `correctEndOffset(offset)` | `filter.apply(tokens, dictionary)` |
| C | `lindera_character_filter_new`, `lindera_token_filter_new` | `lindera_character_filter_apply` | `lindera_filtered_text_text`, `lindera_filtered_text_correct_start_offset`, `lindera_filtered_text_correct_end_offset` | `lindera_token_filter_apply` |
| Rust | `CharacterFilterLoader::load_from_value(kind, &args)`, `TokenFilterLoader::load_from_value(kind, &args)`, or the `new` of a filter | `filter.apply(&mut text)` | The `text` that was passed, and `correct_start_offset(offset, text.len())` and `correct_end_offset(offset, text.len())` of the `OffsetMapping` it returns | `filter.apply(&mut tokens)` |

The arguments can be left out for a filter that needs none; Go takes `nil` there, and C `NULL`. They are values of the language (a dict, an object, a map). In .NET and Java they can also be JSON text, in Go a `json.RawMessage` that holds JSON text, and in C they always are JSON text.

In Rust the filters change the text and the tokens in place, and `apply` takes no dictionary, because a token of Rust has it.

### The start and the end of a token

One method corrects the start of a token, and another its end. The two differ where a filter deleted characters. There, one offset of the filtered text stands for two offsets of the text before the filter. In `東京都`, made from `<b>東京</b>都`, the offset 6 is the end of `東京`, which is before `</b>`, and the start of `都`, which is after it. In Python:

```python
without_tags = CharacterFilter("regex", {"pattern": "<[^>]*>", "replacement": ""})
filtered = without_tags.apply("<b>東京</b>都")
print(filtered.text, filtered.correct_end_offset(6), filtered.correct_start_offset(6))
```

```text
東京都 9 13
```

So the characters a filter deletes before or after a token are not in the range of the token. Those it deletes inside a token are: `東<br>京` is the range of `東京`.

With several character filters, correct the offsets by the last filter first. An end can then come out before its start, when a token is a small part of what a filter wrote for one character. Take the start for both, as a tokenizer does.

## Tokens of a program

A token filter also takes tokens the program makes. The surface, the two offsets and the position are required:

| Language | A token |
| --- | --- |
| Python | `Token(surface, byte_start, byte_end, position, details=[...])` |
| Node.js, WebAssembly | `{ surface, byteStart, byteEnd, position, details }` |
| Ruby | `Lindera::Token.new(surface, byte_start, byte_end, position, details: [...])` |
| PHP | `new Lindera\Token($surface, $byte_start, $byte_end, $position, details: [...])` |
| Go | `lindera.Token{Surface: surface, ByteStart: start, ByteEnd: end, Position: position, Details: details}` |
| .NET | `new Token(surface, start, end, position) { Details = [...] }` |
| Java, Kotlin, Android | `Token.builder(surface, start, end, position).details(details).build()` |
| C | A `LinderaToken` |

The rest can be left out: the number of positions the token spans (1), the ID of the word (0), whether the word is unknown (no), the details (none) and the dependency (none). In C the program sets the other fields to 0 or `NULL`, and `position_length` to 1.

## In a tokenizer builder

| Language | A filter by its name | A filter as an object | A dictionary and a user dictionary that are loaded |
| --- | --- | --- | --- |
| Python, Ruby | `append_character_filter(kind, args)`, `append_token_filter(kind, args)` | `append_character_filter(filter)`, `append_token_filter(filter)` | `set_dictionary(dictionary)`, `set_user_dictionary(user_dictionary)` |
| Node.js, WebAssembly, PHP | `appendCharacterFilter(kind, args)`, `appendTokenFilter(kind, args)` | `appendCharacterFilter(filter)`, `appendTokenFilter(filter)` | `setDictionary(dictionary)`, `setUserDictionary(userDictionary)` |
| Go | `AppendCharacterFilter(kind, args)`, `AppendTokenFilter(kind, args)` | `AppendCharacterFilterInstance(filter)`, `AppendTokenFilterInstance(filter)` | `SetDictionaryInstance(dictionary)`, `SetUserDictionaryInstance(userDictionary)` |
| .NET | `AppendCharacterFilter(kind, args)`, `AppendTokenFilter(kind, args)` | `AppendCharacterFilter(filter)`, `AppendTokenFilter(filter)` | `SetDictionary(dictionary)`, `SetUserDictionary(userDictionary)` |
| Java, Kotlin, Android | `appendCharacterFilter(kind, args)`, `appendTokenFilter(kind, args)` | `appendCharacterFilter(filter)`, `appendTokenFilter(filter)` | `setDictionary(dictionary)`, `setUserDictionary(userDictionary)` |
| C | `lindera_tokenizer_builder_append_character_filter`, `lindera_tokenizer_builder_append_token_filter` | The same with `_instance` | `lindera_tokenizer_builder_set_dictionary_instance`, `lindera_tokenizer_builder_set_user_dictionary_instance` |
| Rust | `append_character_filter(kind, &args)`, `append_token_filter(kind, &args)` of `TokenizerBuilder` | `append_character_filter(filter)`, `append_token_filter(filter)` of `Tokenizer` | `Segmenter::new(mode, dictionary, user_dictionary)`, and `Tokenizer::new(segmenter)` |

The methods return the builder, so that the calls can be chained; in C each function returns a status. A builder with the settings of a configuration file comes from `from_file` (Python, Ruby), `fromFile` (Node.js, PHP, Java), `FromFile` (.NET), `NewTokenizerBuilderFromFile` (Go) or `lindera_tokenizer_builder_from_file` (C). WebAssembly has none, as it has no files. The same settings, filters included, can be given as a value in every language: see [Configuration in Code](../lindera-analysis/configuration.md#configuration-in-code).

## What a language does its own way

- **Offsets**: they count the bytes of the UTF-8 of the text, except in .NET and in Java, where they are indexes of a string of the language (UTF-16).
- **Errors**: a name that is no filter is a `ValueError` in Python and in PHP, a `RuntimeError` in Ruby, an `Error` in Node.js, a string that is thrown in WebAssembly, and a `LinderaException` in .NET and in Java. Go and C return the error.
- **Freeing a filter**: `Close` in Go, `Dispose` in .NET, `close` in Java, `lindera_character_filter_free` and `lindera_token_filter_free` in C. The other languages free it with the object.
- **Threads**: several threads can apply one filter at the same time. In Node.js and in WebAssembly a filter stays in the thread that made it, and each worker makes its own.
- **Files**: a filter that reads a file, as `japanese_dependency` reads its model, takes a path; in WebAssembly it takes the bytes.

## The pages of the languages

Each has the example of this page in its language, with the output:

- [Python](../lindera-python/text_processing_pipeline.md#filters-on-their-own)
- [Node.js](../lindera-nodejs/text_processing_pipeline.md#filters-on-their-own)
- [WebAssembly](../lindera-wasm/tokenizer_api.md#filters-on-their-own)
- [Ruby](../lindera-ruby/text_processing_pipeline.md#filters-on-their-own)
- [PHP](../lindera-php/text_processing_pipeline.md#filters-on-their-own)
- [Go](../lindera-go/text_processing_pipeline.md#filters-on-their-own)
- [.NET](../lindera-dotnet/text_processing_pipeline.md#filters-on-their-own)
- [Java and Kotlin](../lindera-java/text_processing_pipeline.md#filters-on-their-own)
- [C](../lindera-c/text_processing_pipeline.md#filters-on-their-own)
