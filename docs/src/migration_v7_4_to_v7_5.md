# Migrating from v7.4 to v7.5

This guide lists what v7.5.0 changes for existing code and configurations. v7.5 adds character filters and token filters as objects to the bindings ([#1699](https://github.com/lindera/lindera/issues/1699)): a filter can be made and applied on its own, and appended to a builder next to the filters given by their names. The filters given by their names work as before, except that a token starts after the characters that a character filter deleted before it (see [Deleted characters](#deleted-characters)), that the range of a token is right with two or more character filters, and that `lowercase` and `uppercase` change titlecase letters. Look first at [`fromFile()` of PHP](#php), which returns a new builder: code that is not changed runs on without an error, but without the settings of the file.

## Overview

| Change | Affects | What you do |
| --- | --- | --- |
| **`Token.to_dict()` of Python has the key `position_length`** | Python code that compares the whole dict, or that writes it where only the known keys are allowed | Expect the key, or remove it from the dict |
| **The tokens of Node.js have the property `positionLength`** | Node.js code that compares whole tokens, or that writes them where only the known properties are allowed; TypeScript code that makes a `Token` | Expect the property, or remove it from the token |
| **The tokens of WebAssembly have the property `positionLength`** | JavaScript code that compares whole tokens, or that writes them where only the known properties are allowed | Expect the property, or remove it from the token |
| **`Token#to_h` of Ruby has the key `:position_length`** | Ruby code that compares the whole Hash, or that writes it where only the known keys are allowed | Expect the key, or remove it from the Hash |
| **The methods of `Lindera::TokenizerBuilder` of Ruby return the builder** | Ruby code that uses the `nil` they returned | Do not use the value as `nil` |
| **lindera-php needs PHP 8.3 or later** ([#1672](https://github.com/lindera/lindera/issues/1672)) | Programs on PHP 8.1 or 8.2 | Move to PHP 8.3 or later, or stay with lindera-php of v7.4 |
| **`TokenizerBuilder::fromFile()` of PHP returns a new builder** | PHP code that calls `$builder->fromFile($path)` and goes on with `$builder` | Use the builder it returns: `$builder = Lindera\TokenizerBuilder::fromFile($path)` |
| **The methods of `Lindera\TokenizerBuilder` of PHP return the builder** | PHP code that uses the `null` they returned; a PHP class that extends `TokenizerBuilder` and overrides one of them | Do not use the value as `null`; declare the override with the new types |
| **`Token::toArray()` of PHP has the key `position_length`** | PHP code that compares the whole array, or that writes it where only the known keys are allowed | Expect the key, or remove it from the array |
| **`LinderaToken` of the C API has the field `position_length`**, and `LINDERA_ABI_VERSION` is 2 | Programs that use `lindera.h`, and programs in other languages that read the struct by its offsets | Compile the program again with the header of v7.5; use the [new offsets](#c) |
| **`Token` of Go has the field `PositionLength`** | Go code that writes a `Token` without the names of the fields, or that compares whole tokens with ones it made | Name the fields (`lindera.Token{Surface: "東京"}`), and set the new one, which is 1 for most tokens |
| **`Token` of .NET has the property `PositionLength`** | .NET code that writes whole tokens, for example as JSON, where only the known properties are allowed, or that compares what it wrote | Expect the property, or leave it out |
| **`AppendCharacterFilter` and `AppendTokenFilter` of .NET also take the arguments as values** | F# code, and C# code that is compiled as C# 12 or older, that passes the literal `null` as the arguments | Leave the argument out |
| **Methods of `TokenizerBuilder` of Java have more overloads** | Java and Kotlin code that refers to `setDictionary`, `setUserDictionary` or a method that appends a filter without a call (`builder::setDictionary`), where nothing else gives the type of the argument | Write a lambda with the type of its argument |
| **A list of filters without a value takes the filters a program appends** | A program that reads a configuration file with `character_filters:` or `token_filters:` and nothing after it, and appends filters to that builder by name | Remove the calls that append the filters, if the tokens are to stay as they were |
| **Mistakes in a configuration are warnings** ([#1728](https://github.com/lindera/lindera/issues/1728)) | Programs whose configuration, or arguments of a filter, have a key that Lindera does not know or a value of the wrong type, which v7.4 ignored without a word | Correct what the warning names, before it is an error in v8.0.0. See [Mistakes in a configuration](#mistakes-in-a-configuration) |
| **A token starts after the characters a character filter deleted before it** | Programs with a character filter that deletes characters (`regex`, `mapping`) that use the start of a token, for example to highlight it, or that keep it in a search index | Remove what the program does to leave these characters out, and build the index again. See [Deleted characters](#deleted-characters) |
| **The range of a token is right with two or more character filters** ([#1697](https://github.com/lindera/lindera/issues/1697)) | Programs with two or more character filters, where one after the first makes the text shorter, that use the range of a token or keep it in a search index | Build the index again. See [Two or more character filters](#two-or-more-character-filters) |
| **The token filters `lowercase` and `uppercase` change titlecase letters** ([#1723](https://github.com/lindera/lindera/issues/1723)) | Programs that use one of them on text with these letters, which hold an uppercase and a lowercase letter in one character (`ǅ`, `ǈ`, `ǋ`, `ǲ`, and Greek ones such as `ᾈ`), and keep the tokens in a search index: `lowercase` left `ǅungla` as it was, and gives `ǆungla` now | Build the index again |
| **`OffsetMapping::correct_offset` of Rust is deprecated** | Rust code that applies a character filter without a tokenizer and corrects offsets | Use `correct_start_offset` for the start of a token, and `correct_end_offset` for its end |
| **SudachiDict is the release of 2026-10-15** | Programs that use SudachiDict and keep its tokens, for example in a search index | Build the index again. See [SudachiDict](#sudachidict) for what changes |

## Python

`Token` has the property `position_length` ([#1700](https://github.com/lindera/lindera/issues/1700)): the number of positions the token spans, which is more than 1 for a token that a token filter made of several. `Token.to_dict()` has it too:

| v7.4 | v7.5 |
| --- | --- |
| `{'surface': '東京', 'byte_start': 0, 'byte_end': 6, 'position': 0, 'word_id': 250026, ...}` | `{'surface': '東京', 'byte_start': 0, 'byte_end': 6, 'position': 0, 'position_length': 1, 'word_id': 250026, ...}` |

`TokenizerBuilder.from_file(path)` can be called on the class. `TokenizerBuilder().from_file(path)` works as before.

See [Filters on Their Own](./lindera-python/text_processing_pipeline.md#filters-on-their-own) for the new objects.

## Node.js

A token has the property `positionLength` ([#1701](https://github.com/lindera/lindera/issues/1701)): the number of positions the token spans, which is more than 1 for a token that a token filter made of several.

| v7.4 | v7.5 |
| --- | --- |
| `{ surface: '東京', byteStart: 0, byteEnd: 6, position: 0, wordId: 250026, ... }` | `{ surface: '東京', byteStart: 0, byteEnd: 6, position: 0, positionLength: 1, wordId: 250026, ... }` |

In TypeScript, an object literal of the type `Token` needs the property too. For a token that a program makes, the type `TokenInit` requires only `surface`, `byteStart`, `byteEnd` and `position`.

`TokenizerBuilder.fromFile(path)` can be called on the class. `new TokenizerBuilder().fromFile(path)` works as before.

See [Filters on Their Own](./lindera-nodejs/text_processing_pipeline.md#filters-on-their-own) for the new objects.

## WebAssembly

A token has the property `positionLength` ([#1704](https://github.com/lindera/lindera/issues/1704)): the number of positions the token spans, which is more than 1 for a token that a token filter made of several.

| v7.4 | v7.5 |
| --- | --- |
| `{ surface: '東京', byteStart: 0, byteEnd: 6, position: 0, wordId: 250026, ... }` | `{ surface: '東京', byteStart: 0, byteEnd: 6, position: 0, positionLength: 1, wordId: 250026, ... }` |

`setDictionary` also takes a loaded `Dictionary`, and `appendTokenFilter("japanese_dependency", { model })` takes the bytes of the model. `setDictionaryInstance`, `setUserDictionaryInstance` and `appendDependencyFilter` work as before.

See [Filters on Their Own](./lindera-wasm/tokenizer_api.md#filters-on-their-own) for the new objects.

## Ruby

`Lindera::Token` has the method `position_length` ([#1702](https://github.com/lindera/lindera/issues/1702)): the number of positions the token spans, which is more than 1 for a token that a token filter made of several. `Token#to_h` has it too:

| v7.4 | v7.5 |
| --- | --- |
| `{surface: "東京", byte_start: 0, byte_end: 6, position: 0, word_id: 250026, ...}` | `{surface: "東京", byte_start: 0, byte_end: 6, position: 0, position_length: 1, word_id: 250026, ...}` |

The methods `set_*` and `append_*_filter` of `Lindera::TokenizerBuilder` returned `nil`. They return the builder now, so the calls can be chained:

```ruby
tokenizer = Lindera::TokenizerBuilder.new
                                     .set_dictionary('embedded://ipadic')
                                     .append_token_filter('lowercase')
                                     .build
```

The arguments of a filter can be left out, as for `lowercase` above. `append_token_filter('lowercase', nil)` works as before.

See [Filters on Their Own](./lindera-ruby/text_processing_pipeline.md#filters-on-their-own) for the new objects.

## PHP

lindera-php needs PHP 8.3 or later ([#1672](https://github.com/lindera/lindera/issues/1672)). PHP 8.1 no longer has security support, and that of PHP 8.2 ends on 2026-12-31. The prebuilt binaries are for PHP 8.3 to 8.6, NTS and ZTS; v7.4 had them for PHP 8.1 to 8.5.

`Lindera\TokenizerBuilder::fromFile($path)` is a static method that returns a new builder ([#1703](https://github.com/lindera/lindera/issues/1703)), as in the other languages. In v7.4 it was a method that changed its builder and returned nothing.

| v7.4 | v7.5 |
| --- | --- |
| `$builder = new Lindera\TokenizerBuilder();` `$builder->fromFile('config.yml');` | `$builder = Lindera\TokenizerBuilder::fromFile('config.yml');` |

`$builder->fromFile($path)` can still be called, without an error, but it leaves `$builder` as it is. Code that is not changed goes on with a builder without the settings of the file. The new builder is a `Lindera\TokenizerBuilder` also for a class that extends it, so such a class can no longer load a file into itself.

The methods `set*` and `append*Filter` returned `null`. They return the builder now, so the calls can be chained:

```php
$tokenizer = (new Lindera\TokenizerBuilder())
    ->setDictionary('embedded://ipadic')
    ->appendTokenFilter('lowercase')
    ->build();
```

A class that extends `Lindera\TokenizerBuilder` and overrides one of these methods has to declare the new types, or PHP stops with the fatal error `Declaration of ... must be compatible with ...` when it loads the class. The return type is `Lindera\TokenizerBuilder`, and `$kind` of `appendCharacterFilter` and `appendTokenFilter`, `$path` of `setDictionary` and `$uri` of `setUserDictionary` are `mixed`, since they also take an object:

```php
class MyBuilder extends Lindera\TokenizerBuilder
{
    // v7.4: public function setKeepWhitespace(bool $keep_whitespace): void
    public function setKeepWhitespace(bool $keep_whitespace): Lindera\TokenizerBuilder
    {
        return parent::setKeepWhitespace($keep_whitespace);
    }

    // v7.4: public function setDictionary(string $path): void
    public function setDictionary(mixed $path): Lindera\TokenizerBuilder
    {
        return parent::setDictionary($path);
    }
}
```

`Lindera\Token` has the property `position_length`: the number of positions the token spans, which is more than 1 for a token that a token filter made of several. `Token::toArray()` has it too:

| v7.4 | v7.5 |
| --- | --- |
| `['surface' => '東京', 'byte_start' => 0, 'byte_end' => 6, 'position' => 0, 'word_id' => 250026, ...]` | `['surface' => '東京', 'byte_start' => 0, 'byte_end' => 6, 'position' => 0, 'position_length' => 1, 'word_id' => 250026, ...]` |

See [Filters on Their Own](./lindera-php/text_processing_pipeline.md#filters-on-their-own) for the new objects.

## C

`LinderaToken` has the field `position_length` ([#1705](https://github.com/lindera/lindera/issues/1705)): the number of positions the token spans, which is more than 1 for a token that a token filter made of several. It comes after `position`, so the fields after it have other offsets. On a 64-bit system:

| | v7.4 | v7.5 |
| --- | --- | --- |
| `LINDERA_ABI_VERSION` | 1 | 2 |
| `position_length` | | 40 |
| `details` | 40 | 48 |
| `details_len` | 48 | 56 |
| `dependency` | 56 | 64 |
| `word_id` | 64 | 72 |
| `flags` | 68 | 76 |
| The size of `LinderaToken` | 72 | 80 |

Compile a program again with the header of v7.5. Its source needs no change. A program that was compiled with the header of v7.4 must not run with the library of v7.5, as it would read the tokens at the wrong places. `lindera_abi_version()` returns another value than the `LINDERA_ABI_VERSION` of that header, so a program that compares the two when it starts, as the one of the [quick start](./lindera-c/quickstart.md) does, stops there.

See [Filters on Their Own](./lindera-c/text_processing_pipeline.md#filters-on-their-own) for the new objects.

## Go

`Token` has the field `PositionLength` ([#1706](https://github.com/lindera/lindera/issues/1706)): the number of positions the token spans, which is more than 1 for a token that a token filter made of several. It comes after `Position`.

- A `Token` that is written without the names of its fields does not compile any more. Write the names.
- `reflect.DeepEqual` of a token of a tokenizer and one that was made without the field is false, as the field is 1 in the first and 0 in the second. Set it to 1.

The module calls new functions of the C API, so it needs the library of v7.5, as every version of the module needs the library of its own version.

See [Filters on Their Own](./lindera-go/text_processing_pipeline.md#filters-on-their-own) for the new objects.

## .NET

`Token` has the property `PositionLength` ([#1707](https://github.com/lindera/lindera/issues/1707)): the number of positions the token spans, which is more than 1 for a token that a token filter made of several. A serializer that writes all the properties of a token, such as `System.Text.Json`, writes it too.

`AppendCharacterFilter` and `AppendTokenFilter` also take the arguments of a filter as a dictionary of values, and `SetSpacePenalty` takes the left-space penalty as a value. The methods that take JSON work as before, except for one form in F# and in C# 12 and older: `AppendTokenFilter("lowercase", null)` does not compile any more, as the `null` could be either kind of arguments. Write `AppendTokenFilter("lowercase")`. C# 13 and later, which .NET 10 uses unless a project sets `LangVersion`, takes the `null` as the JSON.

The package calls new functions of the C API. A program that uses a library of its own (`LINDERA_LIBRARY_FILE`) needs the library of v7.5, as every version of the package needs a library that is not older.

See [Filters on Their Own](./lindera-dotnet/text_processing_pipeline.md#filters-on-their-own) for the new objects.

## Java

`setDictionary` and `setUserDictionary` of `TokenizerBuilder` also take a dictionary that is loaded, and `appendCharacterFilter` and `appendTokenFilter` a filter as an object, or its arguments as a map of values ([#1698](https://github.com/lindera/lindera/issues/1698)). The calls of these methods work as before. A reference to one of them does not compile any more where the compiler took the type of the argument from the method, such as `val set = builder::setDictionary` in Kotlin, or `builder::setDictionary` as an argument of a generic method in Java: there are two methods of that name now. Write a lambda that gives the type:

```java
Consumer<String> set = uri -> builder.setDictionary(uri);
```

A reference that is given to a type such as `Function<String, TokenizerBuilder>` compiles as before.

See [Filters on Their Own](./lindera-java/text_processing_pipeline.md#filters-on-their-own) for the new objects. They are in the library for Android too.

## A builder that does not read the environment

A new builder (`TokenizerBuilder()` of Python, `new TokenizerBuilder()` of Java and so on) reads the configuration file that the environment variable `LINDERA_CONFIG_FILE` names, as in v7.4. Every binding has a method now that makes a builder from a configuration instead, without reading the environment ([#1721](https://github.com/lindera/lindera/issues/1721)): `from_config` in Python and Ruby, `fromConfig` in Node.js, WebAssembly, PHP and Java, `FromConfig` in .NET, `NewTokenizerBuilderFromConfig` in Go, and `lindera_tokenizer_builder_from_config` in C. Rust has had `TokenizerBuilder::from_config` before.

A library that makes a tokenizer for itself should use it with an empty configuration, such as `TokenizerBuilder.from_config({})`. A library that loaded an empty file with `from_file` to leave the environment out can remove the file. See [Configuration in Code](./lindera-analysis/configuration.md#configuration-in-code).

## A list of filters without a value

In a configuration file, a key without a value is `null` in YAML:

```yaml
segmenter:
  mode: "normal"
  dictionary: "embedded://ipadic"

character_filters:

token_filters:
```

v7.4 took it as a list without filters, but dropped the filters that a program appended to it by name, without an error. v7.5 runs them. This is the same for Rust and for the bindings that read a configuration file.

## Mistakes in a configuration

v7.4 ignored a key that it did not know, and for many settings a value of the wrong type, without a word. v7.5 ignores them too, so the tokens are the same, but warns about each, in a configuration file, in `from_config` and in the arguments of a filter ([#1728](https://github.com/lindera/lindera/issues/1728)). For example, for `token_filter` instead of `token_filters`:

```text
Warning: unknown key `token_filter` in the tokenizer configuration, which takes `segmenter`, `character_filters` and `token_filters`; it is ignored, and will be an error in v8.0.0
```

Correct or remove what a warning names before v8.0.0, where it will be an error. A setting that was misspelled takes effect once it is corrected, so the tokens can change. A configuration from before v1.0.0 can have `kind` in the `args` of `japanese_compound_word`, which has had no effect since: remove it.

[Mistakes in a Configuration](./lindera-analysis/configuration.md#mistakes-in-a-configuration) lists the mistakes, and says where the warnings go.

## Deleted characters

A character filter can delete characters: `regex` and `mapping` do so when they replace a text by an empty string. In v7.4, the range of the token after the deleted characters started before them, and so had them in it. In v7.5 it starts after them ([#1722](https://github.com/lindera/lindera/issues/1722)). For `<b>東京</b>都` and a `regex` filter that deletes the tags (IPADIC):

| Token | v7.4 | v7.5 |
| --- | --- | --- |
| `東京` | 0 to 9: `<b>東京` | 3 to 9: `東京` |
| `都` | 9 to 16: `</b>都` | 13 to 16: `都` |

The numbers are `byte_start` and `byte_end`. The end of a token does not change, unless its range is empty, and neither do the starts of the other tokens. Characters that a filter deletes inside a token stay in its range, because a range is one piece: `東<br>京` is the range of `東京`.

## Two or more character filters

With two or more character filters, v7.4 could give a wrong range to a token near the end of the text, if a filter after the first made the text shorter. v7.5 gives the right one ([#1697](https://github.com/lindera/lindera/issues/1697)). For `東 京 都 の １２３` with `unicode_normalize` (NFKC) and then a `regex` filter that deletes the spaces (IPADIC):

| Token | v7.4 | v7.5 |
| --- | --- | --- |
| `123` | 15 to 15, which is empty | 16 to 25: `１２３` |

## SudachiDict

SudachiDict is built from the release of 2026-10-15 ([#1709](https://github.com/lindera/lindera/issues/1709)). v7.4 used the release of 2026-07-23. The new release adds words, removes words, and changes the part of speech, the reading, the normalized form, the context IDs or the cost of some words:

| Input (SudachiDict) | v7.4 | v7.5 |
| --- | --- | --- |
| `防災庁が発足した。` | `防災 / 庁 / が / 発足 / し / た / 。` | `防災庁 / が / 発足 / し / た / 。` |
| `この本が気に入った。` | `この / 本 / が / 気 / に / 入っ / た / 。` | `この / 本 / が / 気に入っ / た / 。` |
| `それは大間違いだ。` | `それ / は / 大 / 間違い / だ / 。` | `それ / は / 大間違い / だ / 。` |
| `10月1日に始まる。` | `1 / 0 / 月 / 1日 / に / 始まる / 。` | `1 / 0 / 月 / 1 / 日 / に / 始まる / 。` |

`一日`, `1日` and `ついたち`, read ツイタチ, are no longer words that text can match. The normalized form of `存じ` is `存じる`, which was `存ずる`, and so for other verbs of this kind (`弁じる`, `念じる`). On *Botchan* (`resources/bocchan.txt`), the surfaces or the parts of speech change on 8 of its 505 lines, and on 32 lines when the readings and the normalized forms count too.

The details `dictionary_form_id`, `split_a`, `split_b` and `word_structure` hold row numbers of the lexicons, so they also change for words that are otherwise the same. So does the word ID of a token. Do not compare them with values from v7.4.

A user dictionary built with the SudachiDict of v7.4 can be used with the new one. Check the detailed entries that copy the context IDs and the cost of a system entry to take its place (see [Tied entries](./concepts/user_dictionary.md#tied-entries)). If the new release changed those values, the entry no longer ties with the system entry, and the system entry can be chosen without an error: the cost of `へそ天` was 18162 and is 10000. Copy the values from the new lexicons, and build the user dictionary again.

## Rust

`OffsetMapping` has two methods to correct an offset. `correct_start_offset` is for the start of a token, and `correct_end_offset` for its end. The two differ where the filter deleted characters (see [Deleted characters](#deleted-characters)). `correct_offset` gives what `correct_end_offset` gives, as in v7.4. It is deprecated, and will be removed in v8.0.0:

```rust
// v7.4
let start = mapping.correct_offset(token.byte_start, text.len());
let end = mapping.correct_offset(token.byte_end, text.len());

// v7.5
let start = mapping.correct_start_offset(token.byte_start, text.len());
let end = mapping.correct_end_offset(token.byte_end, text.len());
```

`TokenizerBuilder::from_config` returns an error for a configuration that is not a mapping, and `from_config` and `from_file` for one whose `segmenter` is not a mapping ([#1721](https://github.com/lindera/lindera/issues/1721)). In v7.4, `from_config` panicked for the first, and for the second the methods that set something of the segmenter (`set_segmenter_dictionary` and so on) panicked.

`lindera::dictionary` exports `LexType`, which `WordId::new` takes, so a program can make the word ID of an unknown word with the crate `lindera` alone.
