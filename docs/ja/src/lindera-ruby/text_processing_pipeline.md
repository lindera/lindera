# テキスト処理パイプライン

Lindera Ruby は、トークナイズ前に文字フィルタを適用し、トークナイズ後にトークンフィルタを適用する、組み合わせ可能なテキスト処理パイプラインをサポートしています。フィルタは `Lindera::TokenizerBuilder` に追加され、追加された順序で実行されます。

```text
Input Text
  --> Character Filters (preprocessing)
  --> Tokenization
  --> Token Filters (postprocessing)
  --> Output Tokens
```

> [!NOTE]
> このページではよく使われる一部のフィルタのみを例として紹介しています。**これが全リストではありません。**
> `lindera-analysis` が提供する全フィルタ（パラメータ・使用例を含む）の正式なカタログについては[フィルタ](../lindera-analysis/filters.md)を参照してください。

## フィルタをオブジェクトで渡す

この後の節の例では、フィルタを名前と引数で指定しています。フィルタのオブジェクトを先に作り、`TokenizerBuilder` の同じメソッドに渡すこともできます：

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

トークナイザーは、名前で指定したフィルタも、オブジェクトで渡したフィルタも、追加した順に適用します。1 つのビルダーで両方を使えます。1 つのオブジェクトを、複数のビルダーに渡すこともできます。

フィルタでない名前と、フィルタが処理できない引数（`unicode_normalize` に無い `kind` など）は、オブジェクトを作るときに失敗します。名前で指定したフィルタでは、`build` がトークナイザーを作るときに失敗します。フィルタが知らない引数など、一部の誤りは、v7 では警告が出て無視され、v8.0.0 ではエラーになります。[設定の書き間違い](../lindera-analysis/configuration.md#設定の書き間違い)を参照してください。

オブジェクトは、トークナイザーなしで適用することもできます。[フィルタを単独で使う](#フィルタを単独で使う)を参照してください。

## 文字フィルタ

文字フィルタはトークナイズ前に入力テキストを変換します。

### unicode_normalize

入力テキストに Unicode 正規化を適用します。

```ruby
require 'lindera'

builder = Lindera::TokenizerBuilder.new
builder.set_dictionary('embedded://ipadic')
builder.append_character_filter('unicode_normalize', { 'kind' => 'nfkc' })
tokenizer = builder.build
```

サポートされる正規化形式: `"nfc"`、`"nfkc"`、`"nfd"`、`"nfkd"`。

### mapping

マッピングテーブルに従って文字や文字列を置換します。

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

日本語の踊り字（繰り返し記号）を完全な形に展開します。

```ruby
builder = Lindera::TokenizerBuilder.new
builder.set_dictionary('embedded://ipadic')
builder.append_character_filter('japanese_iteration_mark', {
  'normalize_kanji' => true,
  'normalize_kana' => true
})
tokenizer = builder.build
```

## トークンフィルタ

トークンフィルタはトークナイズ後にトークンを変換または除去します。

### lowercase

トークンの表層形を小文字に変換します。

```ruby
builder = Lindera::TokenizerBuilder.new
builder.set_dictionary('embedded://ipadic')
builder.append_token_filter('lowercase', nil)
tokenizer = builder.build
```

### japanese_base_form

辞書の形態素情報を使用して、活用形を基本形（辞書形）に置換します。

```ruby
builder = Lindera::TokenizerBuilder.new
builder.set_dictionary('embedded://ipadic')
builder.append_token_filter('japanese_base_form', nil)
tokenizer = builder.build
```

### japanese_stop_tags

指定されたタグに一致する品詞のトークンを除去します。

```ruby
builder = Lindera::TokenizerBuilder.new
builder.set_dictionary('embedded://ipadic')
builder.append_token_filter('japanese_stop_tags', {
  'tags' => ['助詞,格助詞,一般', '助詞,係助詞', '助詞,連体化', '助動詞']
})
tokenizer = builder.build
```

> [!NOTE]
> タグは 4 階層のカンマ区切りに正規化され（不足分は `*` で補完）、各トークンの品詞詳細 4 つ（辞書スキーマで `part_of_speech` という名前のフィールドから始まる 4 つ。スキーマにそのフィールドが無い場合は先頭の詳細から）と完全一致で比較されます。
> IPADIC の助詞トークンは必ず `助詞,係助詞` のようにサブカテゴリを持つため、`助詞` 単独では一致しません。
> 一方、助動詞はサブカテゴリを持たないため（`助動詞,*,*,*`）、`助動詞` 単独で一致します。

### japanese_keep_tags

指定されたタグに一致する品詞のトークンのみを保持します。その他のトークンはすべて除去されます。

```ruby
builder = Lindera::TokenizerBuilder.new
builder.set_dictionary('embedded://ipadic')
builder.append_token_filter('japanese_keep_tags', {
  'tags' => ['名詞,一般']
})
tokenizer = builder.build
```

### japanese_katakana_stem

カタカナ語の末尾にある長音記号を除去します。最小文字数を指定できます。

```ruby
builder = Lindera::TokenizerBuilder.new
builder.set_dictionary('embedded://ipadic')
builder.append_token_filter('japanese_katakana_stem', { 'min' => 3 })
tokenizer = builder.build
```

## パイプラインの完全な例

以下の例では、複数の文字フィルタとトークンフィルタを1つのパイプラインに組み合わせています：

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

このパイプラインでは：

1. `unicode_normalize` が全角文字を半角に変換（NFKC 正規化）
2. `japanese_iteration_mark` が踊り字を展開
3. `japanese_base_form` が活用形のトークンを基本形に変換
4. `japanese_stop_tags` が助詞（格助詞・係助詞・連体化）・助動詞・句読点を除去
5. `lowercase` がアルファベットを小文字に正規化

## フィルタを単独で使う

フィルタは、[`Lindera::CharacterFilter`](./tokenizer_api.md#characterfilter) と [`Lindera::TokenFilter`](./tokenizer_api.md#tokenfilter) のオブジェクトとしても作れます。名前と引数はビルダーのメソッドと同じで、ビルダーを使わずに適用できます：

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

トークンの位置は `filtered.text` での位置です。`㍿` が `株式会社` に変わっているので、`correct_start_offset` と `correct_end_offset` で、フィルタを適用する前のテキストでの位置に直します。位置は、トークンフィルタを適用した後に直してください。文字フィルタが複数あるときは、最後に適用したものから順に直します。

同じオブジェクトを `TokenizerBuilder` に渡すと（[フィルタをオブジェクトで渡す](#フィルタをオブジェクトで渡す)）、上と同じトークンが得られます。位置はトークナイザーが直すので、元のテキストでの位置になります。

1 つのフィルタは、何度でも、複数のスレッドからも、複数のビルダーでも使えます。
