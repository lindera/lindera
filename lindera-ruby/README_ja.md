# lindera-ruby

[Lindera](https://github.com/lindera/lindera) の Ruby バインディング。CJK テキスト向け形態素解析エンジン。

## 概要

lindera-ruby は、Lindera 形態素解析エンジンへの Ruby インターフェースを提供し、日本語・韓国語・中国語のテキスト解析に対応しています。

- **多言語対応**: 日本語（IPADIC、IPADIC-NEologd、UniDic、JUMAN、SudachiDict）、韓国語（ko-dic）、中国語（CC-CEDICT、Jieba）
- **文字フィルタ**: マッピング、正規表現、Unicode 正規化、日本語踊り字処理によるテキスト前処理
- **トークンフィルタ**: 小文字化、長さフィルタリング、ストップワード、日本語固有フィルタなどの後処理フィルタ
- **柔軟な設定**: トークナイズモードやペナルティ設定のカスタマイズ
- **メタデータ対応**: 辞書スキーマとメタデータの完全な管理
- **Training & Export**（オプション）: コーパスデータからカスタム形態素解析モデルを学習

## 動作要件

- Ruby >= 3.1（ネイティブ gem のビルド用に C コンパイラと `make` が必要）
- Rust >= 1.89
- libclang（Debian/Ubuntu は `libclang-dev`、macOS は Xcode コマンドラインツール）

## インストール

v6.1.0 以降は RubyGems からインストールできます。インストール時にネイティブ拡張を
コンパイルするため、数分かかります:

```bash
gem install lindera
```

gem は辞書を埋め込みません（[辞書](#辞書)を参照）。辞書を埋め込む場合は、インストール時に
Cargo の feature を指定します（例: `LINDERA_FEATURES="embed-ipadic" gem install lindera`）。

### ソースからのビルド

```bash
cd lindera-ruby
bundle install
bundle exec rake compile
```

`bundle exec rake build` はソース gem を `pkg/` に出力します。`gem build` は Cargo
ワークスペースの外にクレートをパッケージできないため、代わりにこちらを使用してください。

## 辞書

ビルド済み辞書は [GitHub Releases](https://github.com/lindera/lindera/releases) から入手できます。
辞書アーカイブ（例: `lindera-ipadic-*.zip`）をダウンロードし、ローカルパスに展開してください。

## 使い方

```ruby
require "lindera"

# Load dictionary from a local path (download from GitHub Releases)
dictionary = Lindera.load_dictionary("/path/to/lindera-ipadic")

# Create a tokenizer
tokenizer = Lindera::Tokenizer.new(dictionary, Lindera::Mode.normal, nil)

# Tokenize text
tokens = tokenizer.tokenize("関西国際空港")
tokens.each do |token|
  puts "#{token.surface}: #{token.details&.join(', ')}"
end
```

### トークンをプレーンデータへ変換

`to_h` はトークンを Symbol をキーとするプレーンな Hash として返します。
各フィールドは Ruby の自然な型を保つため、独自のエンコーダなしで
シリアライズできます:

```ruby
require 'json'

data = tokens.first.to_h
# {surface: ..., byte_start: 0, byte_end: 9, position: 0,
#  position_length: 1, word_id: 12345, is_unknown: false,
#  details: [...], dependency: nil}

JSON.generate(tokens.map(&:to_h))
```

### TokenizerBuilder の使用

```ruby
require "lindera"

builder = Lindera::TokenizerBuilder.new
builder.set_mode(Lindera::Mode.normal)
builder.set_dictionary("/path/to/lindera-ipadic")

# Add filters
builder.append_character_filter("unicode_normalize", { "kind" => "nfkc" })
builder.append_token_filter("lowercase")

tokenizer = builder.build
tokens = tokenizer.tokenize("テスト")
```

### フィルターを単独で使う

フィルターはオブジェクトとしても作れます。トークナイザーなしで適用することも、ビルダーに追加することもできます:

```ruby
require "lindera"

dictionary = Lindera.load_dictionary("/path/to/lindera-ipadic")
normalize = Lindera::CharacterFilter.new("unicode_normalize", { "kind" => "nfkc" })
stop_tags = Lindera::TokenFilter.new("japanese_stop_tags", { "tags" => ["助詞,係助詞"] })

# 1 つずつ適用する
filtered = normalize.apply("㍿は本を読んだ。")
tokens = Lindera::Tokenizer.new(dictionary).tokenize(filtered.text)
tokens = stop_tags.apply(tokens, dictionary)
puts filtered.correct_end_offset(tokens[0].byte_end) # 3: フィルターを適用する前のテキストでの ㍿ の終わり

# トークナイザーに組み込む
tokenizer = Lindera::TokenizerBuilder.new
                                     .set_dictionary(dictionary)
                                     .append_character_filter(normalize)
                                     .append_token_filter(stop_tags)
                                     .build
```

### メモリからの辞書の読み込み

辞書は、ファイルの中身からも読み込めます。展開していないリリースのアーカイブの中の辞書などに使います（7.5.0 より後のリリースが必要です）。

```ruby
require "lindera"
require "zip" # The gem rubyzip

files = Zip::File.open("/path/to/lindera-ipadic.zip") do |zip|
  zip.select(&:file?).to_h { |entry| [File.basename(entry.name), entry.get_input_stream.read] }
end
dictionary = Lindera.load_dictionary_from_bytes(files)
tokenizer = Lindera::Tokenizer.new(dictionary)
```

ユーザー辞書には、`Lindera.load_user_dictionary_from_bytes_for`、`Lindera.load_user_dictionary_from_bytes`、`Lindera.load_user_dictionary_bin_from_bytes` があります。ディレクトリがある場合は、使うメモリが少ない `Lindera.load_dictionary` を使ってください。[メモリ上の辞書](https://lindera.github.io/lindera/ja/lindera-ruby/dictionary_management.html#メモリ上の辞書)を参照してください。

## テスト

```bash
bundle exec rake compile
bundle exec rake test
```

## ライセンス

MIT
