# 各言語のフィルタ

フィルタは、Rust でもどのバインディングでもオブジェクトです。名前と引数から作り、単独で適用し、トークナイザーに追加できます。部品、引数、結果はどの言語でも同じなので、ある言語のプログラムは、ほかの言語でも読めて、書き直せます。このページは、それぞれの名前を並べて示します。フィルタが何をするかは、[フィルター](../lindera-analysis/filters.md)を参照してください。

## 部品

Python では、次のように書きます。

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

- **文字フィルタ**は、テキストを受け取り、適用した後のテキストを返します。返されるテキストは、その中の位置が、適用する前のテキストのどこに当たるかを知っています。
- **トークンフィルタ**は、トークンと、そのトークンの辞書を受け取り、新しいトークンを返します。渡したトークンは変わりません。
- **トークナイザービルダー**は、両方のフィルタをオブジェクトとして、名前で指定するフィルタと並べて受け取ります。読み込んだ辞書も受け取ります。ビルダーが作るトークナイザーは、追加した順にフィルタを適用し、位置を直します。

フィルタに無い名前と、フィルタが処理できない引数は、フィルタを作るときに失敗します。フィルタが知らない引数など、一部の誤りは、v7 では警告が出て無視され、v8.0.0 ではエラーになります。[設定の書き間違い](../lindera-analysis/configuration.md#設定の書き間違い)を参照してください。

フィルタは、作った後に変わりません。1 つのフィルタを、いくつのテキストにも、いくつのビルダーにも使えます。

## 単独のフィルタ

| 言語 | フィルタを作る | 文字フィルタを適用する | 適用した後のテキスト | トークンフィルタを適用する |
| --- | --- | --- | --- | --- |
| Python | `CharacterFilter(kind, args)`、`TokenFilter(kind, args)` | `filter.apply(text)` | `text`、`correct_start_offset(offset)`、`correct_end_offset(offset)` | `filter.apply(tokens, dictionary)` |
| Node.js、WebAssembly | `new CharacterFilter(kind, args)`、`new TokenFilter(kind, args)` | `filter.apply(text)` | `text`、`correctStartOffset(offset)`、`correctEndOffset(offset)` | `filter.apply(tokens, dictionary)` |
| Ruby | `Lindera::CharacterFilter.new(kind, args)`、`Lindera::TokenFilter.new(kind, args)` | `filter.apply(text)` | `text`、`correct_start_offset(offset)`、`correct_end_offset(offset)` | `filter.apply(tokens, dictionary)` |
| PHP | `new Lindera\CharacterFilter($kind, $args)`、`new Lindera\TokenFilter($kind, $args)` | `$filter->apply($text)` | `$text`、`correctStartOffset($offset)`、`correctEndOffset($offset)` | `$filter->apply($tokens, $dictionary)` |
| Go | `NewCharacterFilter(kind, args)`、`NewTokenFilter(kind, args)` | `filter.Apply(text)` | `Text`、`CorrectStartOffset(offset)`、`CorrectEndOffset(offset)` | `filter.Apply(tokens, dictionary)` |
| .NET | `new CharacterFilter(kind, args)`、`new TokenFilter(kind, args)` | `filter.Apply(text)` | `Text`、`CorrectStartOffset(offset)`、`CorrectEndOffset(offset)` | `filter.Apply(tokens, dictionary)` |
| Java、Kotlin、Android | `CharacterFilter.create(kind, args)`、`TokenFilter.create(kind, args)` | `filter.apply(text)` | `text()`、`correctStartOffset(offset)`、`correctEndOffset(offset)` | `filter.apply(tokens, dictionary)` |
| C | `lindera_character_filter_new`、`lindera_token_filter_new` | `lindera_character_filter_apply` | `lindera_filtered_text_text`、`lindera_filtered_text_correct_start_offset`、`lindera_filtered_text_correct_end_offset` | `lindera_token_filter_apply` |
| Rust | `CharacterFilterLoader::load_from_value(kind, &args)`、`TokenFilterLoader::load_from_value(kind, &args)`、または各フィルタの `new` | `filter.apply(&mut text)` | 渡した `text` と、戻り値の `OffsetMapping` の `correct_start_offset(offset, text.len())` と `correct_end_offset(offset, text.len())` | `filter.apply(&mut tokens)` |

引数の要らないフィルタでは、引数を省けます。省けない Go では `nil`、C では `NULL` を渡します。引数は、その言語の値（dict、オブジェクト、マップ）です。.NET と Java では JSON のテキストでも、Go では JSON のテキストを入れた `json.RawMessage` でも渡せます。C ではいつも JSON のテキストです。

Rust のフィルタは、渡したテキストとトークンをその場で書き換えます。`apply` に辞書を渡さないのは、Rust のトークンが辞書を持っているためです。

### トークンの始まりと終わり

トークンの始まりと終わりは、別のメソッドで直します。2 つの結果が違うのは、フィルタが文字を消したところです。そこでは、適用した後のテキストの 1 つの位置が、適用する前のテキストの 2 つの位置に当たります。`<b>東京</b>都` からタグを消した `東京都` では、位置 6 は、`東京` の終わりとしては `</b>` の前、`都` の始まりとしては `</b>` の後ろです。Python では次のようになります。

```python
without_tags = CharacterFilter("regex", {"pattern": "<[^>]*>", "replacement": ""})
filtered = without_tags.apply("<b>東京</b>都")
print(filtered.text, filtered.correct_end_offset(6), filtered.correct_start_offset(6))
```

```text
東京都 9 13
```

そのため、フィルタがトークンの前後で消した文字は、トークンの範囲に入りません。トークンの途中で消した文字は入ります。`東<br>京` は、全体が `東京` の範囲です。

文字フィルタが複数あるときは、最後に適用したものから順に直します。このとき、終わりが始まりより前になることがあります。フィルタが 1 文字の代わりに書いた文字の、一部だけのトークンで起きます。その場合は、トークナイザーと同じく、終わりも始まりの位置にしてください。

## プログラムが作るトークン

トークンフィルタには、プログラムが作ったトークンも渡せます。表層形、2 つのオフセット、位置が必要です。

| 言語 | トークン |
| --- | --- |
| Python | `Token(surface, byte_start, byte_end, position, details=[...])` |
| Node.js、WebAssembly | `{ surface, byteStart, byteEnd, position, details }` |
| Ruby | `Lindera::Token.new(surface, byte_start, byte_end, position, details: [...])` |
| PHP | `new Lindera\Token($surface, $byte_start, $byte_end, $position, details: [...])` |
| Go | `lindera.Token{Surface: surface, ByteStart: start, ByteEnd: end, Position: position, Details: details}` |
| .NET | `new Token(surface, start, end, position) { Details = [...] }` |
| Java、Kotlin、Android | `Token.builder(surface, start, end, position).details(details).build()` |
| C | `LinderaToken` |

残りは省けます。省くと、占める位置の数は 1、単語の ID は 0、未知語かどうかは「未知語でない」、詳細情報と係り受けは「なし」になります。C では、プログラムがほかのフィールドを 0 か `NULL` に、`position_length` を 1 にします。

## トークナイザービルダーでの使い方

| 言語 | 名前で指定するフィルタ | オブジェクトのフィルタ | 読み込んだ辞書とユーザー辞書 |
| --- | --- | --- | --- |
| Python、Ruby | `append_character_filter(kind, args)`、`append_token_filter(kind, args)` | `append_character_filter(filter)`、`append_token_filter(filter)` | `set_dictionary(dictionary)`、`set_user_dictionary(user_dictionary)` |
| Node.js、WebAssembly、PHP | `appendCharacterFilter(kind, args)`、`appendTokenFilter(kind, args)` | `appendCharacterFilter(filter)`、`appendTokenFilter(filter)` | `setDictionary(dictionary)`、`setUserDictionary(userDictionary)` |
| Go | `AppendCharacterFilter(kind, args)`、`AppendTokenFilter(kind, args)` | `AppendCharacterFilterInstance(filter)`、`AppendTokenFilterInstance(filter)` | `SetDictionaryInstance(dictionary)`、`SetUserDictionaryInstance(userDictionary)` |
| .NET | `AppendCharacterFilter(kind, args)`、`AppendTokenFilter(kind, args)` | `AppendCharacterFilter(filter)`、`AppendTokenFilter(filter)` | `SetDictionary(dictionary)`、`SetUserDictionary(userDictionary)` |
| Java、Kotlin、Android | `appendCharacterFilter(kind, args)`、`appendTokenFilter(kind, args)` | `appendCharacterFilter(filter)`、`appendTokenFilter(filter)` | `setDictionary(dictionary)`、`setUserDictionary(userDictionary)` |
| C | `lindera_tokenizer_builder_append_character_filter`、`lindera_tokenizer_builder_append_token_filter` | 同じ名前に `_instance` を付けたもの | `lindera_tokenizer_builder_set_dictionary_instance`、`lindera_tokenizer_builder_set_user_dictionary_instance` |
| Rust | `TokenizerBuilder` の `append_character_filter(kind, &args)`、`append_token_filter(kind, &args)` | `Tokenizer` の `append_character_filter(filter)`、`append_token_filter(filter)` | `Segmenter::new(mode, dictionary, user_dictionary)` と `Tokenizer::new(segmenter)` |

メソッドはビルダーを返すので、呼び出しをつなげて書けます。C では、それぞれの関数がステータスを返します。設定ファイルの内容を持つビルダーは、`from_file`（Python、Ruby）、`fromFile`（Node.js、PHP、Java）、`FromFile`（.NET）、`NewTokenizerBuilderFromFile`（Go）、`lindera_tokenizer_builder_from_file`（C）で作ります。WebAssembly にはファイルが無いので、これもありません。フィルターも含めて同じ設定を、どの言語でも値で渡せます。[コードで渡す設定](../lindera-analysis/configuration.md#コードで渡す設定)を参照してください。

## 言語ごとに違うところ

- **オフセット**：テキストの UTF-8 のバイト数で数えます。.NET と Java では、その言語の文字列（UTF-16）の添字です。
- **エラー**：フィルタに無い名前は、Python と PHP では `ValueError`、Ruby では `RuntimeError`、Node.js では `Error`、.NET と Java では `LinderaException` になります。WebAssembly は文字列を投げます。Go と C は、エラーを戻り値で返します。
- **フィルタの解放**：Go は `Close`、.NET は `Dispose`、Java は `close`、C は `lindera_character_filter_free` と `lindera_token_filter_free` を呼びます。ほかの言語では、オブジェクトと一緒に解放されます。
- **スレッド**：1 つのフィルタを、同時に複数のスレッドから適用できます。Node.js と WebAssembly では、フィルタは作ったスレッドから出せないので、ワーカーごとに作ります。
- **ファイル**：`japanese_dependency` のモデルのようにファイルを読むフィルタには、パスを渡します。WebAssembly では、中身のバイト列を渡します。

## 各言語のページ

どのページにも、このページと同じ形の例と、その出力があります。

- [Python](../lindera-python/text_processing_pipeline.md#フィルタを単独で使う)
- [Node.js](../lindera-nodejs/text_processing_pipeline.md#フィルタを単独で使う)
- [WebAssembly](../lindera-wasm/tokenizer_api.md#フィルターを単独で使う)
- [Ruby](../lindera-ruby/text_processing_pipeline.md#フィルタを単独で使う)
- [PHP](../lindera-php/text_processing_pipeline.md#フィルタを単独で使う)
- [Go](../lindera-go/text_processing_pipeline.md#フィルタを単独で使う)
- [.NET](../lindera-dotnet/text_processing_pipeline.md#フィルタを単独で使う)
- [Java と Kotlin](../lindera-java/text_processing_pipeline.md#フィルターを単独で使う)
- [C](../lindera-c/text_processing_pipeline.md#フィルタを単独で使う)
