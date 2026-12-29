# Text Processing Pipeline

Lindera PHP supports a composable text processing pipeline that applies character filters before tokenization and token filters after tokenization. Filters are added to the `TokenizerBuilder` and executed in the order they are appended.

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

```php
<?php

$normalize = new Lindera\CharacterFilter('unicode_normalize', ['kind' => 'nfkc']);
$stopTags = new Lindera\TokenFilter('japanese_stop_tags', ['tags' => ['助詞,連体化']]);

$tokenizer = (new Lindera\TokenizerBuilder())
    ->setDictionary('embedded://ipadic')
    ->appendCharacterFilter($normalize)
    ->appendTokenFilter($stopTags)
    ->build();
echo implode(' / ', array_column($tokenizer->tokenize('㍿の本'), 'surface')), "\n";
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

```php
<?php

$builder = new Lindera\TokenizerBuilder();
$builder->setDictionary('embedded://ipadic');
$builder->appendCharacterFilter('unicode_normalize', ['kind' => 'nfkc']);
$tokenizer = $builder->build();
```

Supported normalization forms: `"nfc"`, `"nfkc"`, `"nfd"`, `"nfkd"`.

### mapping

Replaces characters or strings according to a mapping table.

```php
<?php

$builder = new Lindera\TokenizerBuilder();
$builder->setDictionary('embedded://ipadic');
$builder->appendCharacterFilter('mapping', [
    'mapping' => [
        'リンデラ' => 'lindera',
    ],
]);
$tokenizer = $builder->build();
```

### japanese_iteration_mark

Resolves Japanese iteration marks (odoriji) into their full forms.

```php
<?php

$builder = new Lindera\TokenizerBuilder();
$builder->setDictionary('embedded://ipadic');
$builder->appendCharacterFilter('japanese_iteration_mark', [
    'normalize_kanji' => 'true',
    'normalize_kana' => 'true',
]);
$tokenizer = $builder->build();
```

## Token Filters

Token filters transform or remove tokens after tokenization.

### lowercase

Converts token surface forms to lowercase.

```php
<?php

$builder = new Lindera\TokenizerBuilder();
$builder->setDictionary('embedded://ipadic');
$builder->appendTokenFilter('lowercase');
$tokenizer = $builder->build();
```

### japanese_base_form

Replaces inflected forms with their base (dictionary) form using the morphological details from the dictionary.

```php
<?php

$builder = new Lindera\TokenizerBuilder();
$builder->setDictionary('embedded://ipadic');
$builder->appendTokenFilter('japanese_base_form', []);
$tokenizer = $builder->build();
```

### japanese_katakana_stem

Removes the trailing long sound mark from katakana words to normalize spelling variants, stemming only words at least `min` characters long.

```php
<?php

$builder = new Lindera\TokenizerBuilder();
$builder->setDictionary('embedded://ipadic');
$builder->appendTokenFilter('japanese_katakana_stem', ['min' => 3]);
$tokenizer = $builder->build();
```

### japanese_stop_tags

Removes tokens whose part-of-speech matches any of the specified tags.

```php
<?php

$builder = new Lindera\TokenizerBuilder();
$builder->setDictionary('embedded://ipadic');
$builder->appendTokenFilter('japanese_stop_tags', [
    'tags' => ['助詞,格助詞,一般', '助詞,係助詞', '助詞,連体化', '助動詞'],
]);
$tokenizer = $builder->build();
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

```php
<?php

$builder = new Lindera\TokenizerBuilder();
$builder->setDictionary('embedded://ipadic');
$builder->appendTokenFilter('japanese_keep_tags', [
    'tags' => ['名詞,一般'],
]);
$tokenizer = $builder->build();
```

## Complete Pipeline Example

The following example combines multiple character filters and token filters into a single pipeline:

```php
<?php

$builder = new Lindera\TokenizerBuilder();

// Set mode and dictionary
$builder->setMode(Lindera\Mode::normal());
$builder->setDictionary('embedded://ipadic');

// Preprocessing
$builder->appendCharacterFilter('unicode_normalize', ['kind' => 'nfkc']);
$builder->appendCharacterFilter(
    'japanese_iteration_mark',
    ['normalize_kanji' => 'true', 'normalize_kana' => 'true']
);
$builder->appendCharacterFilter('mapping', ['mapping' => ['リンデラ' => 'lindera']]);

// Postprocessing
$builder->appendTokenFilter('japanese_katakana_stem', ['min' => 3]);
$builder->appendTokenFilter('japanese_stop_tags', [
    'tags' => [
        '接続詞',
        '助詞',
        '助詞,格助詞,一般',
        '助詞,格助詞,一般',
        '助詞,係助詞',
        '助詞,副助詞',
        '助詞,終助詞',
        '助詞,連体化',
        '助動詞',
        '記号',
        '記号,一般',
        '記号,読点',
        '記号,句点',
        '記号,空白',
    ],
]);
$builder->appendTokenFilter('lowercase');

// Build the tokenizer
$tokenizer = $builder->build();

// Tokenize
$text = 'Ｌｉｎｄｅｒａは形態素解析ｴﾝｼﾞﾝです。';
$tokens = $tokenizer->tokenize($text);

foreach ($tokens as $token) {
    echo $token->surface . "\t" . implode(',', $token->details) . "\n";
}
```

In this pipeline:

1. `unicode_normalize` converts full-width characters to half-width (NFKC normalization)
2. `japanese_iteration_mark` resolves iteration marks
3. `mapping` replaces the specified strings
4. `japanese_katakana_stem` stems katakana words
5. `japanese_stop_tags` removes particles, auxiliary verbs, and symbols
6. `lowercase` normalizes alphabetic characters to lowercase

## Filters on Their Own

A filter is also an object: a [`Lindera\CharacterFilter`](./tokenizer_api.md#characterfilter) or a [`Lindera\TokenFilter`](./tokenizer_api.md#tokenfilter). It takes the same name and arguments as the methods of the builder, and can be applied without them:

```php
<?php

$dictionary = Lindera\Dictionary::load('embedded://ipadic');
$normalize = new Lindera\CharacterFilter('unicode_normalize', ['kind' => 'nfkc']);
$baseForm = new Lindera\TokenFilter('japanese_base_form');
$stopTags = new Lindera\TokenFilter('japanese_stop_tags', [
    'tags' => ['助詞,連体化', '助詞,格助詞,一般', '助動詞', '記号,句点'],
]);

$text = '㍿リンデラの本を読んだ。';
$filtered = $normalize->apply($text);
$tokens = (new Lindera\Tokenizer($dictionary))->tokenize($filtered->text);
$tokens = $baseForm->apply($tokens, $dictionary);
$tokens = $stopTags->apply($tokens, $dictionary);

foreach ($tokens as $token) {
    $start = $filtered->correctStartOffset($token->byte_start);
    $end = $filtered->correctEndOffset($token->byte_end);
    echo "{$token->surface}\t{$start}-{$end}\t", substr($text, $start, $end - $start), "\n";
}
```

```text
株式会社	0-3	㍿
リンデラ	3-15	リンデラ
本	18-21	本
読む	24-30	読ん
```

`correctStartOffset` and `correctEndOffset` give the offsets in the text before the filter: the offsets of the tokens are those of `$filtered->text`, where `㍿` has become `株式会社`. Correct them after the token filters, and, with several character filters, by the last one first.

Appended to a `TokenizerBuilder`, as in [Filters as Objects](#filters-as-objects), the same filters give the tokens above. The tokenizer corrects the offsets itself, so they are those of the original text.

One filter can be used any number of times and in several builders.
