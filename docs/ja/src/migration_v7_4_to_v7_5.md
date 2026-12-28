# v7.4 から v7.5 への移行

このガイドは、v7.5.0 で、既存のコードと設定に影響する変更をまとめたものです。v7.5 では、バインディングで文字フィルターとトークンフィルターをオブジェクトとして使えるようになりました（[#1699](https://github.com/lindera/lindera/issues/1699)）。フィルターを単独で作って適用することも、名前で指定するフィルターと並べてビルダーに追加することもできます。名前で指定するフィルターは、これまでどおり動きます。ただし、トークンの範囲は、文字フィルターが直前で消した文字の後ろから始まるようになりました（[消した文字](#消した文字)を参照）。文字フィルターを 2 つ以上使ったときに、範囲を誤ることもなくなりました。`lowercase` と `uppercase` は、タイトルケースの文字も変換するようになりました。最初に確かめるのは、新しいビルダーを返すようになった [PHP の `fromFile()`](#php) です。コードを直さないと、エラーにならないまま、ファイルの設定が効かなくなります。

## 概要

| 変更 | 影響を受けるもの | すること |
| --- | --- | --- |
| **Python の `Token.to_dict()` に、キー `position_length` が増えた** | dict の全体を比べる Python のコードや、決まったキーしか受け取らないところに dict を書き出すコード | このキーがあるものとして扱うか、dict から取り除く |
| **Node.js のトークンに、プロパティ `positionLength` が増えた** | トークンの全体を比べる Node.js のコードや、決まったプロパティしか受け取らないところにトークンを書き出すコード。`Token` を作る TypeScript のコード | このプロパティがあるものとして扱うか、トークンから取り除く |
| **WebAssembly のトークンに、プロパティ `positionLength` が増えた** | トークンの全体を比べる JavaScript のコードや、決まったプロパティしか受け取らないところにトークンを書き出すコード | このプロパティがあるものとして扱うか、トークンから取り除く |
| **Ruby の `Token#to_h` に、キー `:position_length` が増えた** | Hash の全体を比べる Ruby のコードや、決まったキーしか受け取らないところに Hash を書き出すコード | このキーがあるものとして扱うか、Hash から取り除く |
| **Ruby の `Lindera::TokenizerBuilder` のメソッドが、ビルダーを返す** | これまでの戻り値の `nil` を使っている Ruby のコード | 戻り値を `nil` として使わない |
| **lindera-php に PHP 8.3 以降が必要になった**（[#1672](https://github.com/lindera/lindera/issues/1672)） | PHP 8.1 か 8.2 で動くプログラム | PHP 8.3 以降に移るか、v7.4 の lindera-php を使い続ける |
| **PHP の `TokenizerBuilder::fromFile()` が、新しいビルダーを返す** | `$builder->fromFile($path)` を呼び、その後も `$builder` を使う PHP のコード | 返されたビルダーを使う（`$builder = Lindera\TokenizerBuilder::fromFile($path)`） |
| **PHP の `Lindera\TokenizerBuilder` のメソッドが、ビルダーを返す** | これまでの戻り値の `null` を使っている PHP のコード。`TokenizerBuilder` を継承し、これらのメソッドを上書きしている PHP のクラス | 戻り値を `null` として使わない。上書きするメソッドは、新しい型で宣言する |
| **PHP の `Token::toArray()` に、キー `position_length` が増えた** | 配列の全体を比べる PHP のコードや、決まったキーしか受け取らないところに配列を書き出すコード | このキーがあるものとして扱うか、配列から取り除く |
| **C の API の `LinderaToken` に、フィールド `position_length` が増えた**。`LINDERA_ABI_VERSION` は 2 になった | `lindera.h` を使うプログラムと、この構造体をオフセットで読むほかの言語のプログラム | v7.5 のヘッダーでコンパイルし直す。オフセットは[新しい値](#c)を使う |
| **Go の `Token` に、フィールド `PositionLength` が増えた** | フィールド名を書かずに `Token` を作る Go のコードや、自分で作ったトークンと全体を比べるコード | フィールド名を書き（`lindera.Token{Surface: "東京"}`）、新しいフィールドにも値を入れる。ほとんどのトークンで 1 |
| **.NET の `Token` に、プロパティ `PositionLength` が増えた** | 決まったプロパティしか受け取らないところに、トークンの全体を JSON などで書き出す .NET のコードや、書き出したものを比べるコード | このプロパティがあるものとして扱うか、書き出さない |
| **.NET の `AppendCharacterFilter` と `AppendTokenFilter` が、引数を値でも受け取る** | 引数に `null` をそのまま書いている F# のコードと、C# 12 以前としてコンパイルする C# のコード | 引数を省く |
| **Java の `TokenizerBuilder` のメソッドに、オーバーロードが増えた** | `setDictionary`、`setUserDictionary`、フィルターを追加するメソッドを、呼び出さずに参照する（`builder::setDictionary`）Java と Kotlin のコードのうち、引数の型がほかから決まらないもの | 引数の型が決まるラムダ式で書く |
| **値の無いフィルターのリストにも、プログラムがフィルターを追加できる** | `character_filters:` や `token_filters:` の後に何も書いていない設定ファイルを読み込み、そのビルダーに名前でフィルターを追加するプログラム | トークンをこれまでと同じにするなら、フィルターを追加する呼び出しを消す |
| **設定の書き間違いに警告が出る**（[#1728](https://github.com/lindera/lindera/issues/1728)） | Lindera が知らないキーや、型の違う値が、設定かフィルターの引数にあるプログラム。v7.4 は、何も知らせずに無視していた | v8.0.0 でエラーになる前に、警告が示すところを直す。[設定の書き間違い](#設定の書き間違い)を参照 |
| **トークンの範囲が、文字フィルターが直前で消した文字の後ろから始まる** | 文字を消す文字フィルター（`regex`、`mapping`）を使い、トークンの始まりの位置を強調表示などに使うプログラムや、検索のインデックスに保存しているプログラム | 消した文字を自分で取り除く処理があれば消し、インデックスを作り直す。[消した文字](#消した文字)を参照 |
| **文字フィルターを 2 つ以上使ったときに、トークンの範囲が正しくなった**（[#1697](https://github.com/lindera/lindera/issues/1697)） | 2 つ以上の文字フィルターを使い、2 つ目以降のフィルターでテキストが短くなるプログラムのうち、トークンの範囲を使うものや、検索のインデックスに保存しているもの | インデックスを作り直す。[2 つ以上の文字フィルター](#2-つ以上の文字フィルター)を参照 |
| **トークンフィルターの `lowercase` と `uppercase` が、タイトルケースの文字も変換する**（[#1723](https://github.com/lindera/lindera/issues/1723)） | どちらかのフィルターを、これらの文字（大文字と小文字を 1 文字に組み合わせたもの。`ǅ`、`ǈ`、`ǋ`、`ǲ` と、`ᾈ` などのギリシャ文字）を含むテキストに使い、検索のインデックスにトークンを保存しているプログラム。`lowercase` は、これまで `ǅungla` をそのまま残していたが、`ǆungla` に変えるようになった | インデックスを作り直す |
| **Rust の `OffsetMapping::correct_offset` が非推奨になった** | 文字フィルターをトークナイザーなしで適用し、位置を直している Rust のコード | トークンの始まりには `correct_start_offset`、終わりには `correct_end_offset` を使う |
| **SudachiDict が 2026-10-15 のリリースになった** | SudachiDict を使い、検索のインデックスなどにトークンを保存しているプログラム | インデックスを作り直す。変わるところは [SudachiDict](#sudachidict) を参照 |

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

## PHP

lindera-php には PHP 8.3 以降が必要です（[#1672](https://github.com/lindera/lindera/issues/1672)）。PHP 8.1 のセキュリティサポートはすでに終わり、PHP 8.2 のサポートも 2026-12-31 に終わります。ビルド済みのバイナリは PHP 8.3〜8.6 の NTS と ZTS 向けです。v7.4 では PHP 8.1〜8.5 向けでした。

`Lindera\TokenizerBuilder::fromFile($path)` は、ほかの言語と同じく、新しいビルダーを返す static メソッドになりました（[#1703](https://github.com/lindera/lindera/issues/1703)）。v7.4 では、呼んだビルダーを書き換え、何も返さないメソッドでした。

| v7.4 | v7.5 |
| --- | --- |
| `$builder = new Lindera\TokenizerBuilder();` `$builder->fromFile('config.yml');` | `$builder = Lindera\TokenizerBuilder::fromFile('config.yml');` |

`$builder->fromFile($path)` は今も呼べて、エラーになりませんが、`$builder` は変わりません。コードを直さないと、ファイルの設定が入っていないビルダーを使い続けることになります。継承したクラスから呼んでも、新しいビルダーは `Lindera\TokenizerBuilder` です。継承したクラスのオブジェクトに、ファイルの設定を読み込むことはできなくなりました。

`set*` と `append*Filter` は、これまで `null` を返していました。v7.5 ではビルダーを返すので、呼び出しをつなげて書けます。

```php
$tokenizer = (new Lindera\TokenizerBuilder())
    ->setDictionary('embedded://ipadic')
    ->appendTokenFilter('lowercase')
    ->build();
```

`Lindera\TokenizerBuilder` を継承し、これらのメソッドを上書きしているクラスは、新しい型で宣言する必要があります。直さないと、PHP はそのクラスを読み込むときに `Declaration of ... must be compatible with ...` という致命的エラーで止まります。戻り値の型は `Lindera\TokenizerBuilder` です。`appendCharacterFilter` と `appendTokenFilter` の `$kind`、`setDictionary` の `$path`、`setUserDictionary` の `$uri` は、オブジェクトも受け取るので `mixed` になりました。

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

`Lindera\Token` に、プロパティ `position_length` が加わりました。トークンが占める位置の数で、トークンフィルターが複数のトークンから作ったトークンでは 2 以上になります。`Token::toArray()` にも入ります。

| v7.4 | v7.5 |
| --- | --- |
| `['surface' => '東京', 'byte_start' => 0, 'byte_end' => 6, 'position' => 0, 'word_id' => 250026, ...]` | `['surface' => '東京', 'byte_start' => 0, 'byte_end' => 6, 'position' => 0, 'position_length' => 1, 'word_id' => 250026, ...]` |

新しいオブジェクトについては、[フィルタを単独で使う](./lindera-php/text_processing_pipeline.md#フィルタを単独で使う)を見てください。

## C

`LinderaToken` に、フィールド `position_length` が加わりました（[#1705](https://github.com/lindera/lindera/issues/1705)）。トークンが占める位置の数で、トークンフィルターが複数のトークンから作ったトークンでは 2 以上になります。`position` の後に入ったので、それより後のフィールドのオフセットが変わりました。64 ビットのシステムでは、次のとおりです。

| | v7.4 | v7.5 |
| --- | --- | --- |
| `LINDERA_ABI_VERSION` | 1 | 2 |
| `position_length` | | 40 |
| `details` | 40 | 48 |
| `details_len` | 48 | 56 |
| `dependency` | 56 | 64 |
| `word_id` | 64 | 72 |
| `flags` | 68 | 76 |
| `LinderaToken` の大きさ | 72 | 80 |

プログラムは、v7.5 のヘッダーでコンパイルし直してください。ソースコードの変更は要りません。v7.4 のヘッダーでコンパイルしたプログラムを、v7.5 のライブラリで動かしてはいけません。トークンを誤った場所から読んでしまいます。`lindera_abi_version()` は、そのヘッダーの `LINDERA_ABI_VERSION` と違う値を返します。[クイックスタート](./lindera-c/quickstart.md)のプログラムのように、起動時に 2 つを比べるプログラムは、そこで止まります。

新しいオブジェクトについては、[フィルタを単独で使う](./lindera-c/text_processing_pipeline.md#フィルタを単独で使う)を見てください。

## Go

`Token` に、フィールド `PositionLength` が加わりました（[#1706](https://github.com/lindera/lindera/issues/1706)）。トークンが占める位置の数で、トークンフィルターが複数のトークンから作ったトークンでは 2 以上になります。`Position` の後に入りました。

- フィールド名を書かずに `Token` を作るコードは、コンパイルできなくなります。フィールド名を書いてください。
- トークナイザーのトークンと、このフィールドを書かずに作ったトークンを `reflect.DeepEqual` で比べると、false になります。前者では 1、後者では 0 だからです。1 を入れてください。

モジュールは C の API の新しい関数を呼び出すので、v7.5 のライブラリが必要です。どのバージョンのモジュールも、同じバージョンのライブラリと組み合わせて使います。

新しいオブジェクトについては、[フィルタを単独で使う](./lindera-go/text_processing_pipeline.md#フィルタを単独で使う)を見てください。

## .NET

`Token` に、プロパティ `PositionLength` が加わりました（[#1707](https://github.com/lindera/lindera/issues/1707)）。トークンが占める位置の数で、トークンフィルターが複数のトークンから作ったトークンでは 2 以上になります。`System.Text.Json` のように、トークンのプロパティをすべて書き出すシリアライザーは、これも書き出します。

`AppendCharacterFilter` と `AppendTokenFilter` は、フィルターの引数を値の辞書でも受け取り、`SetSpacePenalty` は、左の空白のペナルティーを値で受け取ります。JSON を受け取るメソッドは、1 つの書き方を除いて、これまでどおり動きます。F# と C# 12 以前では、`AppendTokenFilter("lowercase", null)` をコンパイルできなくなります。`null` がどちらの引数なのか決まらないためです。`AppendTokenFilter("lowercase")` と書いてください。C# 13 以降では、`null` を JSON として扱います。プロジェクトで `LangVersion` を設定していなければ、.NET 10 は C# 13 以降を使います。

パッケージは C の API の新しい関数を呼び出します。自前のライブラリ（`LINDERA_LIBRARY_FILE`）を使うプログラムには、v7.5 のライブラリが必要です。どのバージョンのパッケージも、それより古くないライブラリと組み合わせて使います。

新しいオブジェクトについては、[フィルタを単独で使う](./lindera-dotnet/text_processing_pipeline.md#フィルタを単独で使う)を見てください。

## Java

`TokenizerBuilder` の `setDictionary` と `setUserDictionary` は、読み込んだ辞書も受け取ります。`appendCharacterFilter` と `appendTokenFilter` は、オブジェクトとして作ったフィルターと、`Map` で渡す引数も受け取ります（[#1698](https://github.com/lindera/lindera/issues/1698)）。これらのメソッドの呼び出しは、これまでどおり動きます。ただし、コンパイラーが引数の型をメソッドから決めていたところでは、メソッドの参照をコンパイルできなくなります。Kotlin の `val set = builder::setDictionary` や、Java でジェネリックなメソッドの引数に渡す `builder::setDictionary` です。同じ名前のメソッドが 2 つになり、どちらなのか決まらないためです。型が決まるラムダ式で書いてください。

```java
Consumer<String> set = uri -> builder.setDictionary(uri);
```

`Function<String, TokenizerBuilder>` のような型に渡す参照は、これまでどおりコンパイルできます。

新しいオブジェクトについては、[フィルターを単独で使う](./lindera-java/text_processing_pipeline.md#フィルターを単独で使う)を見てください。Android のライブラリにも入っています。

## 環境変数を読まないビルダー

新しいビルダー（Python の `TokenizerBuilder()`、Java の `new TokenizerBuilder()` など）は、v7.4 と同じく、環境変数 `LINDERA_CONFIG_FILE` が指す設定ファイルを読みます。これとは別に、環境変数を読まずに、値で渡した設定からビルダーを作るメソッドが、すべてのバインディングに加わりました（[#1721](https://github.com/lindera/lindera/issues/1721)）。Python と Ruby では `from_config`、Node.js、WebAssembly、PHP、Java では `fromConfig`、.NET では `FromConfig`、Go では `NewTokenizerBuilderFromConfig`、C では `lindera_tokenizer_builder_from_config` です。Rust には、前から `TokenizerBuilder::from_config` があります。

自分のためにトークナイザーを作るライブラリは、`TokenizerBuilder.from_config({})` のように、空の設定を渡して使ってください。環境変数の影響を避けるために空のファイルを `from_file` で読み込んでいたライブラリは、そのファイルを消せます。[コードで渡す設定](./lindera-analysis/configuration.md#コードで渡す設定)を参照してください。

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

## 設定の書き間違い

v7.4 は、知らないキーと、多くの設定では型の違う値を、何も知らせずに無視していました。v7.5 も無視するので、トークンは変わりませんが、それぞれについて警告を出します（[#1728](https://github.com/lindera/lindera/issues/1728)）。設定ファイルでも、`from_config` でも、フィルターの引数でも同じです。たとえば、`token_filters` を `token_filter` と書くと、次の警告が出ます。

```text
Warning: unknown key `token_filter` in the tokenizer configuration, which takes `segmenter`, `character_filters` and `token_filters`; it is ignored, and will be an error in v8.0.0
```

v8.0.0 ではエラーになるので、それまでに、警告が示すところを直すか消してください。綴りの違いを直すと、その設定が効くようになり、トークンが変わることがあります。v1.0.0 より前からの設定では、`japanese_compound_word` の `args` に `kind` が残っていることがあります。v1.0.0 からは効果が無いので、消してください。

間違いの一覧と、警告の出る場所は、[設定の書き間違い](./lindera-analysis/configuration.md#設定の書き間違い)にあります。

## 消した文字

文字フィルターは、文字を消すことがあります。`regex` と `mapping` で、テキストを空の文字列に置き換えたときです。v7.4 では、消した文字のすぐ後ろのトークンの範囲が、消した文字の前から始まり、消した文字を含んでいました。v7.5 では、消した文字の後ろから始まります（[#1722](https://github.com/lindera/lindera/issues/1722)）。`<b>東京</b>都` に、タグを消す `regex` フィルターを使うと、次のようになります（IPADIC）。

| トークン | v7.4 | v7.5 |
| --- | --- | --- |
| `東京` | 0〜9：`<b>東京` | 3〜9：`東京` |
| `都` | 9〜16：`</b>都` | 13〜16：`都` |

数は `byte_start` と `byte_end` です。トークンの終わりは、範囲が空のトークンを除いて変わりません。ほかのトークンの始まりも変わりません。トークンの途中で消した文字は、これまでどおり範囲に入ります。範囲は 1 続きなので、`東<br>京` は全体が `東京` の範囲です。

## 2 つ以上の文字フィルター

2 つ以上の文字フィルターを使い、2 つ目以降のフィルターでテキストが短くなると、v7.4 では、テキストの終わりに近いトークンの範囲を誤ることがありました。v7.5 では正しい範囲になります（[#1697](https://github.com/lindera/lindera/issues/1697)）。`東 京 都 の １２３` に、`unicode_normalize`（NFKC）と、空白を消す `regex` フィルターをこの順に使うと、次のようになります（IPADIC）。

| トークン | v7.4 | v7.5 |
| --- | --- | --- |
| `123` | 15〜15（空） | 16〜25：`１２３` |

## SudachiDict

SudachiDict を 2026-10-15 のリリースから組むようになりました（[#1709](https://github.com/lindera/lindera/issues/1709)）。v7.4 は 2026-07-23 のリリースを使っていました。新しいリリースでは、語の追加と削除があり、品詞・読み・正規化表記・文脈 ID・コストが変わった語もあります。

| 入力（SudachiDict） | v7.4 | v7.5 |
| --- | --- | --- |
| `防災庁が発足した。` | `防災 / 庁 / が / 発足 / し / た / 。` | `防災庁 / が / 発足 / し / た / 。` |
| `この本が気に入った。` | `この / 本 / が / 気 / に / 入っ / た / 。` | `この / 本 / が / 気に入っ / た / 。` |
| `それは大間違いだ。` | `それ / は / 大 / 間違い / だ / 。` | `それ / は / 大間違い / だ / 。` |
| `10月1日に始まる。` | `1 / 0 / 月 / 1日 / に / 始まる / 。` | `1 / 0 / 月 / 1 / 日 / に / 始まる / 。` |

ツイタチと読む `一日`・`1日`・`ついたち` は、本文に一致する語ではなくなりました。`存じ` の正規化表記は `存ずる` から `存じる` に変わり、同じ種類のほかの動詞（`弁じる`、`念じる`）も同様です。『坊っちゃん』（`resources/bocchan.txt`）の 505 行のうち、表層か品詞が変わるのは 8 行で、読みと正規化表記も数えると 32 行です。

詳細の `dictionary_form_id`・`split_a`・`split_b`・`word_structure` は語彙の行番号なので、ほかに変わったところのない語でも変わります。トークンの単語 ID も同じです。v7.4 での値と比べないでください。

v7.4 の SudachiDict で組んだユーザー辞書は、新しい SudachiDict でも使えます。ただし、システム辞書のエントリと置き換えるために、その文脈 ID とコストを写した詳細形式のエントリ（[同点の見出し語](./concepts/user_dictionary.md#同点の見出し語)を参照）は確かめてください。新しいリリースでこれらの値が変わっていると、同点にならず、エラーも出ないままシステム辞書のエントリが選ばれることがあります。たとえば `へそ天` のコストは 18162 から 10000 に変わりました。新しい語彙から値を写し、ユーザー辞書を組み直してください。

## Rust

`OffsetMapping` の位置を直すメソッドが 2 つになりました。`correct_start_offset` はトークンの始まり、`correct_end_offset` は終わりに使います。2 つの結果が違うのは、フィルターが文字を消したところです（[消した文字](#消した文字)を参照）。`correct_offset` の結果は、v7.4 と同じく `correct_end_offset` と同じです。非推奨になり、v8.0.0 で無くなります。

```rust
// v7.4
let start = mapping.correct_offset(token.byte_start, text.len());
let end = mapping.correct_offset(token.byte_end, text.len());

// v7.5
let start = mapping.correct_start_offset(token.byte_start, text.len());
let end = mapping.correct_end_offset(token.byte_end, text.len());
```

`TokenizerBuilder::from_config` は、設定がマッピングでないときにエラーを返します。`segmenter` がマッピングでないときは、`from_config` も `from_file` もエラーを返します（[#1721](https://github.com/lindera/lindera/issues/1721)）。v7.4 では、前者は `from_config` が、後者は `set_segmenter_dictionary` など、セグメンターの設定を変えるメソッドがパニックしました。

`WordId::new` に渡す `LexType` を、`lindera::dictionary` が公開するようになりました。未知語の単語 ID を、クレート `lindera` だけで作れます。
