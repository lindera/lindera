# Migrating from v7.1 to v7.2

This guide lists what v7.2.0 changes for existing code and files. All of it is in bunsetsu dependency analysis ([Lindera Dependency](./lindera-dependency.md)). There is one breaking change, in the Rust API of `lindera-dependency`, and it is in a minor version by a decision of the maintainer ([#1507](https://github.com/lindera/lindera/issues/1507)).

## Overview

| Change | Affects | What you do |
| --- | --- | --- |
| **`Schema` has a new field, `head_fallback`** | Rust code that builds a `lindera_dependency::Schema` with a struct expression that names every field | Add `head_fallback`, or end the expression with `..Schema::default()` |
| **The model file is version 4** | A program of v7.1 that is given a model file made by v7.2 | Give each program the model of its own version. v7.2 reads the model files of v7.1 |
| **A space is no word** | Code that counts on the bunsetsu of a text with full-width spaces | Nothing: a space is no longer a bunsetsu of its own or a head word |

Code that analyzes text with a model of this crate, with `lindera dependency parse` or with the token filter `japanese_dependency`, needs no change.

## `Schema` has a new field

`lindera_dependency::Schema` has the field `head_fallback: HeadFallback` ([#1507](https://github.com/lindera/lindera/issues/1507)): which morpheme is the head word of a bunsetsu in which the rule finds none, such as する alone in brackets (see [A bunsetsu without a head word](./lindera-dependency/head_and_function_word.md#a-bunsetsu-without-a-head-word)). `Schema` is not `#[non_exhaustive]`, so a struct expression that names every field no longer compiles:

```text
error[E0063]: missing field `head_fallback` in initializer of `lindera_dependency::Schema`
```

Add `head_fallback: HeadFallback::FirstMorpheme`, which is what every schema did before, or `HeadFallback::FirstWord`, which is what `Schema::ipadic()` and `Schema::unidic()` have from v7.2 on. Or end the expression with `..Schema::default()`, which later fields then do not break. Code that takes `Schema::ipadic()` or `Schema::unidic()`, that ends its expression with one of them (`..Schema::ipadic()`), or that takes the schema of a model file is not affected.

## The model file is version 4

The schema of a model file holds the new setting, so the format is version 4 (see [The format](./lindera-dependency/model_file.md#the-format)).

- **v7.2 reads the model files of v7.1** (version 3): the published ones, and the ones you trained. Their schema has no such setting, and a bunsetsu without a head word has its first morpheme as the head word, as in v7.1.
- **v7.1 refuses a model file of v7.2**, with `the model has the version 4, and this crate reads 3`. `lindera dependency download` gets the model of the version of the command, and a build that embeds a model takes the one of its own version, so this only happens when a file is carried from one version to the other by hand.

## A space is no word

A token whose surface is of white space alone, which is the full-width space (U+3000) and a half-width space when the tokenizer keeps white space, is no longer read by the chunker and the parser ([#1507](https://github.com/lindera/lindera/issues/1507)). This holds with the model files of v7.1 too.

- A space is in the bunsetsu of the word after it, and the spaces at the end of a sentence are in the last bunsetsu. In v7.1 a space could be a bunsetsu of its own, which changed the numbers of the bunsetsu after it.
- A space is neither the head word nor the function word of a bunsetsu. In v7.1 it could be the head word of the bunsetsu it started.
- The token filter `japanese_dependency` keeps the spaces after the end of a sentence in that sentence. In v7.1 they started the next one.
