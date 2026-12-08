# Migrating from v7.3 to v7.4

This guide lists what v7.4.0 changes for existing code and configurations. There is one breaking change, in the Rust API of `lindera-binding`, the crate the bindings share, and it is in a minor version by a decision of the maintainer, as the one of v7.3 was ([#1605](https://github.com/lindera/lindera/issues/1605)). v7.4 also adds a C API and bindings for Go, C# and Java: they are new, and change nothing that exists.

## Overview

| Change | Affects | What you do |
| --- | --- | --- |
| **The surface and the details of a `TokenView` are methods** | Rust code that reads the fields `surface` or `details` of a `lindera_binding::TokenView`, or builds one with a struct expression | Call `surface()`, `details()`, `detail(index)` or `details_len()`; build one with `TokenView::from_token` or `TokenView::from_strings` |
| **`japanese_compound_word` after `japanese_dependency` keeps the bunsetsu and the roles** | Code that reads the dependency of a token that `japanese_compound_word` merged after the analysis, or the pairs made after them | Nothing: the merged token is in one bunsetsu and has the roles of the tokens it joined |
| **v7.3 ignores the arguments `compound` and `compound_number` of `japanese_dependency_pair`** | A program of v7.3 that is given a configuration with them | Give such a configuration to v7.4 |

Code that uses the bindings for Python, Node.js, Ruby, PHP or WASM needs no change: their tokens have the same properties and methods. A model file is still at version 4, and the published models are trained with the settings of v7.3.

## The surface and the details of a `TokenView` are methods

`lindera_binding::TokenView` keeps the surface and the details of a token in one string, which makes the tokens of the bindings faster to build ([#1582](https://github.com/lindera/lindera/issues/1582)). Its fields `surface: String` and `details: Vec<String>` are gone, and methods borrow them from the view:

| v7.3 | v7.4 |
| --- | --- |
| `view.surface` (`String`) | `view.surface()` (`&str`) |
| `view.details` (`Vec<String>`) | `view.details()`, an `ExactSizeIterator` of `&str` (`Details`) |
| `view.details[i]`, `view.details.get(i)` | `view.detail(i)` (`Option<&str>`) |
| `view.details.len()` | `view.details_len()` |

Code of v7.3 that reads the fields no longer compiles:

```text
error[E0615]: attempted to take value of method `surface` on type `&TokenView`
```

The compiler suggests `view.surface()`, which borrows. Where the code of v7.3 took a `String`, write `view.surface().to_string()`, and `view.details().map(str::to_string).collect::<Vec<_>>()` for the `Vec<String>` of the details.

A view has fields that code outside the crate cannot name, so a struct expression no longer builds one: `TokenView::from_token` makes one from a token of `lindera`, as before, and the new `TokenView::from_strings(surface, details)` makes one from strings, at the start of a text, with the word ID 0 and no dependency. A view also has a new public field, `position_length` ([#1542](https://github.com/lindera/lindera/issues/1542)): the number of positions the token spans, which is more than 1 for a token that a filter made of several.

## `japanese_compound_word` after `japanese_dependency`

The token filter `japanese_compound_word` can go after `japanese_dependency`, and `japanese_dependency_pair` after both ([#1592](https://github.com/lindera/lindera/issues/1592); see [Where the filter goes](./lindera-dependency/token_filter.md#where-the-filter-goes)). With v7.3, a merged token kept the role of its first token, and a run of tokens to merge could go on into the next bunsetsu. With v7.4, a run ends at the end of a bunsetsu, and the merged token has the roles of the tokens it joined: it is the head word when one of them is, and the function word when one of them is.

With IPADIC and its model, `japanese_dependency`, then `japanese_compound_word` for the numbers and their counters (`名詞,数` and `名詞,接尾,助数詞`), then `japanese_dependency_pair` with the form `word_particle`:

| Text | v7.3 | v7.4 |
| --- | --- | --- |
| 10個の荷物を運んだ。 | 10個 is `other`; `荷物/を>運ぶ` | 10個 is `head`; `10個/の>荷物` and `荷物/を>運ぶ` |
| 彼は3冊を読んだ。 | 3冊 is `other`; `彼/は>読む` | 3冊 is `head`; `彼/は>読む` and `3冊/を>読む` |

With v7.3, 10 (`other`) and 個 (`head`) became 10個 with the role `other`, so its bunsetsu had no head word, and `japanese_dependency_pair` made no pair of it. Where the chunker cuts a number from its counter, v7.4 does not join the two. For a compound noun in a pair, the argument `compound` of `japanese_dependency_pair` joins the nouns of a bunsetsu without merging its tokens.

## The arguments `compound` and `compound_number` with v7.3

`japanese_dependency_pair` has two new arguments, `compound` and `compound_number` ([#1595](https://github.com/lindera/lindera/issues/1595); see [Compound nouns](./lindera-dependency/token_filter.md#compound-nouns)). Without them, or with `none` and `keep`, it gives the pairs of v7.3. v7.3 does not refuse them: it ignores them, and gives the pairs of the head words. With `{"form": "word", "compound": "dependent"}`, 東西銀行の新宿支店が開業した。 gives `東西銀行>支店` and `新宿支店>開業` with v7.4, and `銀行>支店` and `支店>開業` with v7.3, without an error.
