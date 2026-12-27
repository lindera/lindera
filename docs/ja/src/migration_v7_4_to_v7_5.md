# v7.4 から v7.5 への移行

このガイドは、v7.5.0 で、既存のコードと設定に影響する変更をまとめたものです。v7.5 では、バインディングで文字フィルターとトークンフィルターをオブジェクトとして使えるようになりました（[#1699](https://github.com/lindera/lindera/issues/1699)）。フィルターを単独で作って適用することも、名前で指定するフィルターと並べてビルダーに追加することもできます。名前で指定するフィルターは、これまでどおり動きます。

## 概要

| 変更 | 影響を受けるもの | すること |
| --- | --- | --- |
| **Python の `Token.to_dict()` に、キー `position_length` が増えた** | dict の全体を比べる Python のコードや、決まったキーしか受け取らないところに dict を書き出すコード | このキーがあるものとして扱うか、dict から取り除く |
| **Node.js のトークンに、プロパティ `positionLength` が増えた** | トークンの全体を比べる Node.js のコードや、決まったプロパティしか受け取らないところにトークンを書き出すコード。`Token` を作る TypeScript のコード | このプロパティがあるものとして扱うか、トークンから取り除く |
| **WebAssembly のトークンに、プロパティ `positionLength` が増えた** | トークンの全体を比べる JavaScript のコードや、決まったプロパティしか受け取らないところにトークンを書き出すコード | このプロパティがあるものとして扱うか、トークンから取り除く |
| **Ruby の `Token#to_h` に、キー `:position_length` が増えた** | Hash の全体を比べる Ruby のコードや、決まったキーしか受け取らないところに Hash を書き出すコード | このキーがあるものとして扱うか、Hash から取り除く |
| **Ruby の `Lindera::TokenizerBuilder` のメソッドが、ビルダーを返す** | これまでの戻り値の `nil` を使っている Ruby のコード | 戻り値を `nil` として使わない |
| **値の無いフィルターのリストにも、プログラムがフィルターを追加できる** | `character_filters:` や `token_filters:` の後に何も書いていない設定ファイルを読み込み、そのビルダーに名前でフィルターを追加するプログラム | トークンをこれまでと同じにするなら、フィルターを追加する呼び出しを消す |

## Python

`Token` に、プロパティ `position_length` が加わりました（[#1700](https://github.com/lindera/lindera/issues/1700)）。トークンが占める位置の数で、トークンフィルターが複数のトークンから作ったトークンでは 2 以上になります。`Token.to_dict()` にも入ります。

| v7.4 | v7.5 |
| --- | --- |
| `{'surface': '東京', 'byte_start': 0, 'byte_end': 6, 'position': 0, 'word_id': 250026, ...}` | `{'surface': '東京', 'byte_start': 0, 'byte_end': 6, 'position': 0, 'position_length': 1, 'word_id': 250026, ...}` |

`TokenizerBuilder.from_file(path)` を、クラスから直接呼べるようになりました。`TokenizerBuilder().from_file(path)` もこれまでどおり動きます。

新しいオブジェクトについては、[フィルタを単独で使う](./lindera-python/text_processing_pipeline.md#フィルタを単独で使う)を見てください。

## Node.js

トークンに、プロパティ `positionLength` が加わりました（[#1701](https://github.com/lindera/lindera/issues/1701)）。トークンが占める位置の数で、トークンフィルターが複数のトークンから作ったトークンでは 2 以上になります。

| v7.4 | v7.5 |
| --- | --- |
| `{ surface: '東京', byteStart: 0, byteEnd: 6, position: 0, wordId: 250026, ... }` | `{ surface: '東京', byteStart: 0, byteEnd: 6, position: 0, positionLength: 1, wordId: 250026, ... }` |

TypeScript では、型 `Token` のオブジェクトリテラルにもこのプロパティが要ります。プログラムが作るトークンには、`surface`、`byteStart`、`byteEnd`、`position` だけが必須の型 `TokenInit` を使えます。

`TokenizerBuilder.fromFile(path)` を、クラスから直接呼べるようになりました。`new TokenizerBuilder().fromFile(path)` もこれまでどおり動きます。

新しいオブジェクトについては、[フィルタを単独で使う](./lindera-nodejs/text_processing_pipeline.md#フィルタを単独で使う)を見てください。

## WebAssembly

トークンに、プロパティ `positionLength` が加わりました（[#1704](https://github.com/lindera/lindera/issues/1704)）。トークンが占める位置の数で、トークンフィルターが複数のトークンから作ったトークンでは 2 以上になります。

| v7.4 | v7.5 |
| --- | --- |
| `{ surface: '東京', byteStart: 0, byteEnd: 6, position: 0, wordId: 250026, ... }` | `{ surface: '東京', byteStart: 0, byteEnd: 6, position: 0, positionLength: 1, wordId: 250026, ... }` |

`setDictionary` に、読み込んだ `Dictionary` も渡せるようになりました。`appendTokenFilter("japanese_dependency", { model })` には、モデルのバイト列を渡せます。`setDictionaryInstance`、`setUserDictionaryInstance`、`appendDependencyFilter` もこれまでどおり動きます。

新しいオブジェクトについては、[フィルターを単独で使う](./lindera-wasm/tokenizer_api.md#フィルターを単独で使う)を見てください。

## Ruby

`Lindera::Token` に、メソッド `position_length` が加わりました（[#1702](https://github.com/lindera/lindera/issues/1702)）。トークンが占める位置の数で、トークンフィルターが複数のトークンから作ったトークンでは 2 以上になります。`Token#to_h` にも入ります。

| v7.4 | v7.5 |
| --- | --- |
| `{surface: "東京", byte_start: 0, byte_end: 6, position: 0, word_id: 250026, ...}` | `{surface: "東京", byte_start: 0, byte_end: 6, position: 0, position_length: 1, word_id: 250026, ...}` |

`Lindera::TokenizerBuilder` の `set_*` と `append_*_filter` は、これまで `nil` を返していました。v7.5 ではビルダーを返すので、呼び出しをつなげて書けます。

```ruby
tokenizer = Lindera::TokenizerBuilder.new
                                     .set_dictionary('embedded://ipadic')
                                     .append_token_filter('lowercase')
                                     .build
```

上の `lowercase` のように、フィルターの引数を省略できるようにもなりました。`append_token_filter('lowercase', nil)` もこれまでどおり動きます。

新しいオブジェクトについては、[フィルタを単独で使う](./lindera-ruby/text_processing_pipeline.md#フィルタを単独で使う)を見てください。

## 値の無いフィルターのリスト

設定ファイルの値の無いキーは、YAML では `null` です。

```yaml
segmenter:
  mode: "normal"
  dictionary: "embedded://ipadic"

character_filters:

token_filters:
```

v7.4 は、これをフィルターの無いリストとして扱いましたが、プログラムが名前で追加したフィルターを、エラーを出さずに捨てていました。v7.5 では、追加したフィルターが実行されます。Rust でも、設定ファイルを読み込むバインディングでも同じです。

## Rust

`WordId::new` に渡す `LexType` を、`lindera::dictionary` が公開するようになりました。未知語の単語 ID を、クレート `lindera` だけで作れます。
