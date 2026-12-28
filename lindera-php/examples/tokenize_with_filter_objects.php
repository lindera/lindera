<?php

/**
 * Filters used as objects, on their own and in a tokenizer.
 *
 * Usage:
 *   cargo build -p lindera-php --features embed-ipadic
 *   php -d extension=target/debug/liblindera_php.so lindera-php/examples/tokenize_with_filter_objects.php
 */

$text = '㍿リンデラの本を読んだ。';
echo "text: {$text}\n";

$dictionary = Lindera\Dictionary::load('embedded://ipadic');

// A filter is an object, which can be used for any number of texts
$normalize = new Lindera\CharacterFilter('unicode_normalize', ['kind' => 'nfkc']);
$baseForm = new Lindera\TokenFilter('japanese_base_form');
$stopTags = new Lindera\TokenFilter(
    'japanese_stop_tags',
    ['tags' => ['助詞,連体化', '助詞,格助詞,一般', '助動詞', '記号,句点']]
);

// Use the filters one by one, around a tokenizer without filters
$filtered = $normalize->apply($text);
echo "filtered text: {$filtered->text}\n";

$tokens = (new Lindera\Tokenizer($dictionary))->tokenize($filtered->text);
$tokens = $baseForm->apply($tokens, $dictionary);
$tokens = $stopTags->apply($tokens, $dictionary);

// The offsets of these tokens are those of the filtered text
echo "\none by one:\n";
foreach ($tokens as $token) {
    $start = $filtered->correctStartOffset($token->byte_start);
    $end = $filtered->correctEndOffset($token->byte_end);
    echo "{$token->surface}\t{$start}-{$end}\t", substr($text, $start, $end - $start), "\n";
}

// Put the same filters together in a tokenizer, which corrects the offsets
$tokenizer = (new Lindera\TokenizerBuilder())
    ->setDictionary($dictionary)
    ->appendCharacterFilter($normalize)
    ->appendTokenFilter($baseForm)
    ->appendTokenFilter($stopTags)
    ->build();

echo "\nin a tokenizer:\n";
foreach ($tokenizer->tokenize($text) as $token) {
    $start = $token->byte_start;
    $end = $token->byte_end;
    echo "{$token->surface}\t{$start}-{$end}\t", substr($text, $start, $end - $start), "\n";
}
