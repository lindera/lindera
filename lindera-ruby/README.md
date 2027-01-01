# lindera-ruby

Ruby binding for [Lindera](https://github.com/lindera/lindera), a morphological analysis engine for CJK text.

## Overview

lindera-ruby provides a Ruby interface to the Lindera morphological analysis engine, supporting Japanese, Korean, and Chinese text analysis.

- **Multi-language Support**: Japanese (IPADIC, IPADIC-NEologd, UniDic, JUMAN, SudachiDict), Korean (ko-dic), Chinese (CC-CEDICT, Jieba)
- **Character Filters**: Text preprocessing with mapping, regex, Unicode normalization, and Japanese iteration mark handling
- **Token Filters**: Post-processing filters including lowercase, length filtering, stop words, and Japanese-specific filters
- **Flexible Configuration**: Configurable tokenization modes and penalty settings
- **Metadata Support**: Complete dictionary schema and metadata management
- **Training & Export** (optional): Train custom morphological analysis models from corpus data

## Requirements

- Ruby >= 3.1, with a C compiler and `make` for building native gems
- Rust >= 1.89
- libclang (`libclang-dev` on Debian/Ubuntu; the Xcode command line tools on macOS)

## Install

From v6.1.0 the gem installs from RubyGems. It compiles the native extension
during installation, which takes a few minutes:

```bash
gem install lindera
```

The gem embeds no dictionary (see [Dictionary](#dictionary)). To embed one,
pass the Cargo features at install time, e.g.
`LINDERA_FEATURES="embed-ipadic" gem install lindera`.

### Build from Source

```bash
cd lindera-ruby
bundle install
bundle exec rake compile
```

`bundle exec rake build` writes the source gem to `pkg/`. Use it instead of
`gem build`, which cannot package the crate outside the Cargo workspace.

## Dictionary

Pre-built dictionaries are available from [GitHub Releases](https://github.com/lindera/lindera/releases).
Download a dictionary archive (e.g. `lindera-ipadic-*.zip`) and extract it to a local path.

## Usage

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

### Converting Tokens to Plain Data

`to_h` returns the token as a plain Hash keyed by Symbols, keeping each
field's natural Ruby type, so it serializes without a custom encoder:

```ruby
require 'json'

data = tokens.first.to_h
# {surface: ..., byte_start: 0, byte_end: 9, position: 0,
#  position_length: 1, word_id: 12345, is_unknown: false,
#  details: [...], dependency: nil}

JSON.generate(tokens.map(&:to_h))
```

### Using TokenizerBuilder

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

### Using Filters on Their Own

A filter is also an object, which can be applied without a tokenizer and appended to a builder:

```ruby
require "lindera"

dictionary = Lindera.load_dictionary("/path/to/lindera-ipadic")
normalize = Lindera::CharacterFilter.new("unicode_normalize", { "kind" => "nfkc" })
stop_tags = Lindera::TokenFilter.new("japanese_stop_tags", { "tags" => ["助詞,係助詞"] })

# One by one
filtered = normalize.apply("㍿は本を読んだ。")
tokens = Lindera::Tokenizer.new(dictionary).tokenize(filtered.text)
tokens = stop_tags.apply(tokens, dictionary)
puts filtered.correct_end_offset(tokens[0].byte_end) # 3: the end of ㍿ in the text before the filter

# In a tokenizer
tokenizer = Lindera::TokenizerBuilder.new
                                     .set_dictionary(dictionary)
                                     .append_character_filter(normalize)
                                     .append_token_filter(stop_tags)
                                     .build
```

### Loading a Dictionary from Memory

A dictionary can also be loaded from the contents of its files, such as those in a release archive that is not unpacked (in a release after 7.5.0):

```ruby
require "lindera"
require "zip" # The gem rubyzip

files = Zip::File.open("/path/to/lindera-ipadic.zip") do |zip|
  zip.select(&:file?).to_h { |entry| [File.basename(entry.name), entry.get_input_stream.read] }
end
dictionary = Lindera.load_dictionary_from_bytes(files)
tokenizer = Lindera::Tokenizer.new(dictionary)
```

`Lindera.load_user_dictionary_from_bytes_for`, `Lindera.load_user_dictionary_from_bytes` and `Lindera.load_user_dictionary_bin_from_bytes` do the same for a user dictionary. Where there is a directory, prefer `Lindera.load_dictionary`, which takes less memory. See [Dictionaries in Memory](https://lindera.github.io/lindera/lindera-ruby/dictionary_management.html#dictionaries-in-memory).

## Test

```bash
bundle exec rake compile
bundle exec rake test
```

## License

MIT
