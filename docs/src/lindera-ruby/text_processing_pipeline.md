# Text Processing Pipeline

Lindera Ruby supports a composable text processing pipeline that applies character filters before tokenization and token filters after tokenization. Filters are added to the `TokenizerBuilder` and executed in the order they are appended.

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

## Filters as Objects

The sections below append a filter by its name and its arguments. A filter can also be made first, as an object, and given to the same methods of the `TokenizerBuilder`:

```ruby
require 'lindera'

normalize = Lindera::CharacterFilter.new('unicode_normalize', { 'kind' => 'nfkc' })
stop_tags = Lindera::TokenFilter.new('japanese_stop_tags', { 'tags' => ['助詞,連体化'] })

tokenizer = Lindera::TokenizerBuilder.new
                                     .set_dictionary('embedded://ipadic')
                                     .append_character_filter(normalize)
                                     .append_token_filter(stop_tags)
                                     .build
puts tokenizer.tokenize('㍿の本').map(&:surface).join(' / ')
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

```ruby
require 'lindera'

builder = Lindera::TokenizerBuilder.new
builder.set_dictionary('embedded://ipadic')
builder.append_character_filter('unicode_normalize', { 'kind' => 'nfkc' })
tokenizer = builder.build
```

Supported normalization forms: `"nfc"`, `"nfkc"`, `"nfd"`, `"nfkd"`.

### mapping

Replaces characters or strings according to a mapping table.

```ruby
builder = Lindera::TokenizerBuilder.new
builder.set_dictionary('embedded://ipadic')
builder.append_character_filter('mapping', {
  'mapping' => {
    "\u30fc" => '-',
    "\uff5e" => '~'
  }
})
tokenizer = builder.build
```

### japanese_iteration_mark

Resolves Japanese iteration marks (odoriji) into their full forms.

```ruby
builder = Lindera::TokenizerBuilder.new
builder.set_dictionary('embedded://ipadic')
builder.append_character_filter('japanese_iteration_mark', {
  'normalize_kanji' => true,
  'normalize_kana' => true
})
tokenizer = builder.build
```

## Token Filters

Token filters transform or remove tokens after tokenization.

### lowercase

Converts token surface forms to lowercase.

```ruby
builder = Lindera::TokenizerBuilder.new
builder.set_dictionary('embedded://ipadic')
builder.append_token_filter('lowercase', nil)
tokenizer = builder.build
```

### japanese_base_form

Replaces inflected forms with their base (dictionary) form using the morphological details from the dictionary.

```ruby
builder = Lindera::TokenizerBuilder.new
builder.set_dictionary('embedded://ipadic')
builder.append_token_filter('japanese_base_form', nil)
tokenizer = builder.build
```

### japanese_stop_tags

Removes tokens whose part-of-speech matches any of the specified tags.

```ruby
builder = Lindera::TokenizerBuilder.new
builder.set_dictionary('embedded://ipadic')
builder.append_token_filter('japanese_stop_tags', {
  'tags' => ['助詞,格助詞,一般', '助詞,係助詞', '助詞,連体化', '助動詞']
})
tokenizer = builder.build
```

> [!NOTE]
> Tags are normalized to exactly four comma-separated levels (missing levels are padded with `*`)
> and compared for exact equality against the four part-of-speech details of each token, starting
> at the field named `part_of_speech` in the dictionary schema (or at the first detail when the
> schema has no such field). A bare `助詞` therefore never matches IPADIC particle tokens — they
> always carry a subcategory such as `助詞,係助詞` — while a bare `助動詞` does match, because
> auxiliary verbs have no subcategory (`助動詞,*,*,*`).

### japanese_keep_tags

Keeps only tokens whose part-of-speech matches one of the specified tags. All other tokens are removed. The following keeps only general nouns:

```ruby
builder = Lindera::TokenizerBuilder.new
builder.set_dictionary('embedded://ipadic')
builder.append_token_filter('japanese_keep_tags', {
  'tags' => ['名詞,一般']
})
tokenizer = builder.build
```

### japanese_katakana_stem

Removes trailing prolonged sound marks from katakana tokens that exceed a minimum length.

```ruby
builder = Lindera::TokenizerBuilder.new
builder.set_dictionary('embedded://ipadic')
builder.append_token_filter('japanese_katakana_stem', { 'min' => 3 })
tokenizer = builder.build
```

## Complete Pipeline Example

The following example combines multiple character filters and token filters into a single pipeline:

```ruby
require 'lindera'

builder = Lindera::TokenizerBuilder.new
builder.set_mode(Lindera::Mode.normal)
builder.set_dictionary('embedded://ipadic')

# Preprocessing
builder.append_character_filter('unicode_normalize', { 'kind' => 'nfkc' })
builder.append_character_filter('japanese_iteration_mark', {
  'normalize_kanji' => true,
  'normalize_kana' => true
})

# Postprocessing
builder.append_token_filter('japanese_base_form', nil)
builder.append_token_filter('japanese_stop_tags', {
  'tags' => ['助詞,格助詞,一般', '助詞,係助詞', '助詞,連体化', '助動詞', '記号,句点', '記号,読点']
})
builder.append_token_filter('lowercase', nil)

tokenizer = builder.build

tokens = tokenizer.tokenize('Ｌｉｎｄｅｒａは形態素解析を行うライブラリです。')
tokens.each do |token|
  puts "#{token.surface}\t#{token.details.join(',')}"
end
```

In this pipeline:

1. `unicode_normalize` converts full-width characters to half-width (NFKC normalization)
2. `japanese_iteration_mark` resolves iteration marks
3. `japanese_base_form` converts inflected tokens to base form
4. `japanese_stop_tags` removes particles, auxiliary verbs, and punctuation
5. `lowercase` normalizes alphabetic characters to lowercase

## Filters on Their Own

A filter is also an object: a [`Lindera::CharacterFilter`](./tokenizer_api.md#characterfilter) or a [`Lindera::TokenFilter`](./tokenizer_api.md#tokenfilter). It takes the same name and arguments as the methods of the builder, and can be applied without them:

```ruby
require 'lindera'

dictionary = Lindera.load_dictionary('embedded://ipadic')
normalize = Lindera::CharacterFilter.new('unicode_normalize', { 'kind' => 'nfkc' })
base_form = Lindera::TokenFilter.new('japanese_base_form')
stop_tags = Lindera::TokenFilter.new('japanese_stop_tags', {
  'tags' => ['助詞,連体化', '助詞,格助詞,一般', '助動詞', '記号,句点']
})

text = '㍿リンデラの本を読んだ。'
filtered = normalize.apply(text)
tokens = Lindera::Tokenizer.new(dictionary).tokenize(filtered.text)
tokens = base_form.apply(tokens, dictionary)
tokens = stop_tags.apply(tokens, dictionary)

tokens.each do |token|
  first = filtered.correct_start_offset(token.byte_start)
  last = filtered.correct_end_offset(token.byte_end)
  puts "#{token.surface}\t#{first}-#{last}\t#{text.byteslice(first...last)}"
end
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
