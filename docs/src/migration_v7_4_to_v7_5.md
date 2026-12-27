# Migrating from v7.4 to v7.5

This guide lists what v7.5.0 changes for existing code and configurations. v7.5 adds character filters and token filters as objects to the bindings ([#1699](https://github.com/lindera/lindera/issues/1699)): a filter can be made and applied on its own, and appended to a builder next to the filters given by their names. The filters given by their names work as before.

## Overview

| Change | Affects | What you do |
| --- | --- | --- |
| **`Token.to_dict()` of Python has the key `position_length`** | Python code that compares the whole dict, or that writes it where only the known keys are allowed | Expect the key, or remove it from the dict |
| **The tokens of Node.js have the property `positionLength`** | Node.js code that compares whole tokens, or that writes them where only the known properties are allowed; TypeScript code that makes a `Token` | Expect the property, or remove it from the token |
| **The tokens of WebAssembly have the property `positionLength`** | JavaScript code that compares whole tokens, or that writes them where only the known properties are allowed | Expect the property, or remove it from the token |
| **`Token#to_h` of Ruby has the key `:position_length`** | Ruby code that compares the whole Hash, or that writes it where only the known keys are allowed | Expect the key, or remove it from the Hash |
| **The methods of `Lindera::TokenizerBuilder` of Ruby return the builder** | Ruby code that uses the `nil` they returned | Do not use the value as `nil` |
| **A list of filters without a value takes the filters a program appends** | A program that reads a configuration file with `character_filters:` or `token_filters:` and nothing after it, and appends filters to that builder by name | Remove the calls that append the filters, if the tokens are to stay as they were |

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

## Rust

`lindera::dictionary` exports `LexType`, which `WordId::new` takes, so a program can make the word ID of an unknown word with the crate `lindera` alone.
