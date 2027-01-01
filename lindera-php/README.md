# Lindera PHP

PHP extension for [Lindera](https://github.com/lindera/lindera), a morphological analysis library for CJK text.

## Requirements

- PHP 8.3+ on Linux or macOS (Windows is not supported)
- Only to build from source: Rust toolchain (stable) and libclang

## Installation

### With PIE (recommended)

The extension is published on Packagist as `lindera/lindera` (from lindera v6.1.0) and installed with [PIE](https://github.com/php/pie), the PHP extension installer. Composer itself does not install `php-ext` packages, so `composer require lindera/lindera` is not the way in.

```bash
pie install lindera/lindera
```

PIE 1.4 or later is required (older versions cannot read the package metadata; run `pie self-update`), and PIE itself needs `unzip`. PIE downloads a prebuilt `lindera.so` from the GitHub release when one exists for your PHP (8.3 to 8.6, NTS or ZTS) and platform (Linux x86_64 or arm64 with glibc 2.35 or newer, macOS on Apple silicon), installs it into the extension directory and enables it. Nothing is compiled and no Rust toolchain is needed. Pass `--with-php-config=/path/to/php-config` to target another PHP.

On other platforms (Alpine and other musl systems, Intel Macs) the same command falls back to building from source, which needs a Rust toolchain (<https://rustup.rs/>), libclang (`libclang-dev` on Debian/Ubuntu; the Xcode command line tools or `brew install llvm` on macOS) and PIE's usual build tools (`autoconf`, `libtool`, `make`).

If a source build stops with `Unable to generate bindings for PHP` after errors in clang's `xmmintrin.h` or `emmintrin.h`, several LLVM versions are installed, and bindgen took libclang from one of them and clang's headers from another. Set `LIBCLANG_PATH` and `CLANG_PATH` to one version (on Debian and Ubuntu, for example `/usr/lib/llvm-21/lib` and `/usr/lib/llvm-21/bin/clang`) and build again.

PIE does not check the glibc version: on glibc older than 2.35 (e.g. Ubuntu 20.04, Debian 11, RHEL 8) it installs the prebuilt binary anyway, and the extension fails to load. Build from source there instead, with `pie install --suppress-download-url-method=pre-packaged-binary lindera/lindera` (PIE 1.5 or later) or manually as below.

### Manual build

```bash
git clone https://github.com/lindera/lindera.git
cd lindera
cargo build --release -p lindera-php
```

The shared library will be at `target/release/liblindera_php.so` (or `.dylib` on macOS). Either add it to `php.ini`:

```ini
extension=/path/to/lindera/target/release/liblindera_php.so
```

or pass it per invocation:

```bash
php -d extension=/path/to/liblindera_php.so your_script.php
```

Either way the extension registers as `lindera`: `php -m` lists `lindera`, and `extension_loaded('lindera')` is the check to use.

### Dictionaries

The extension does not embed a dictionary. Download a pre-built one (for example `lindera-ipadic-<version>.zip`) from [GitHub Releases](https://github.com/lindera/lindera/releases), extract it, and pass its path to `Lindera\Dictionary::load()` or `TokenizerBuilder::setDictionary()`. A self-built extension can embed dictionaries with the `embed-*` features instead (for example `--features embed-ipadic`), which are then loaded as `embedded://ipadic`.

## Usage

### Basic Tokenization

```php
$dictionary = Lindera\Dictionary::load('/path/to/lindera-ipadic');
$tokenizer = new Lindera\Tokenizer($dictionary, Lindera\Mode::normal());
$tokens = $tokenizer->tokenize('関西国際空港');

foreach ($tokens as $token) {
    echo $token->surface . ' [' . implode(',', $token->details) . "]\n";
}
```

### Converting Tokens to Plain Data

`toArray()` returns the token as an associative array, keeping each field's
natural PHP type, so it serializes without a custom encoder:

```php
$data = $tokens[0]->toArray();
// ['surface' => ..., 'byte_start' => 0, 'byte_end' => 9, 'position' => 0,
//  'position_length' => 1, 'word_id' => 12345, 'is_unknown' => false,
//  'details' => [...], 'dependency' => null]

echo json_encode(array_map(fn($t) => $t->toArray(), $tokens));
```

`Lindera\Token` does not implement `JsonSerializable`, so passing a token
object straight to `json_encode` does not produce these fields — call
`toArray()` first, as above. The extension is built with ext-php-rs, whose
`#[php_class]` cannot declare implemented interfaces yet (upstream
[ext-php-rs#326](https://github.com/davidcole1340/ext-php-rs/issues/326)).

### TokenizerBuilder

```php
$builder = new Lindera\TokenizerBuilder();
$builder->setDictionary('/path/to/lindera-ipadic');
$builder->setMode(Lindera\Mode::decompose());
$tokenizer = $builder->build();
```

### With Filters

```php
$builder = new Lindera\TokenizerBuilder();
$builder->setDictionary('/path/to/lindera-ipadic');
$builder->appendCharacterFilter('unicode_normalize', ['kind' => 'nfkc']);
$builder->appendTokenFilter('japanese_stop_tags', ['tags' => ['助詞,格助詞,一般', '助詞,係助詞', '助詞,連体化', '助動詞']]);
$tokenizer = $builder->build();
```

### Using Filters on Their Own

A filter is also an object, which can be applied without a tokenizer and appended to a builder:

```php
$dictionary = Lindera\Dictionary::load('/path/to/lindera-ipadic');
$normalize = new Lindera\CharacterFilter('unicode_normalize', ['kind' => 'nfkc']);
$stopTags = new Lindera\TokenFilter('japanese_stop_tags', ['tags' => ['助詞,係助詞']]);

// One by one
$filtered = $normalize->apply('㍿は本を読んだ。');
$tokens = (new Lindera\Tokenizer($dictionary))->tokenize($filtered->text);
$tokens = $stopTags->apply($tokens, $dictionary);
echo $filtered->correctEndOffset($tokens[0]->byte_end); // 3: the end of ㍿ in the text before the filter

// In a tokenizer
$tokenizer = (new Lindera\TokenizerBuilder())
    ->setDictionary($dictionary)
    ->appendCharacterFilter($normalize)
    ->appendTokenFilter($stopTags)
    ->build();
```

### N-Best Tokenization

```php
$tokenizer = new Lindera\Tokenizer(Lindera\Dictionary::load('/path/to/lindera-ipadic'));
$results = $tokenizer->tokenizeNbest('東京都', 3);

foreach ($results as $result) {
    echo "Cost: {$result->cost}\n";
    foreach ($result->tokens as $token) {
        echo "  {$token->surface}\n";
    }
}
```

### Loading a Dictionary from Memory

A dictionary can also be loaded from the contents of its files, such as those in a release archive that is not unpacked or in the PHAR of the application (in a release after 7.5.0):

```php
$directory = 'phar:///path/to/lindera-ipadic.zip/lindera-ipadic';
$files = [];
foreach (scandir($directory) as $name) {
    $files[$name] = file_get_contents("{$directory}/{$name}");
}
$dictionary = Lindera\Dictionary::loadFromBytes($files);
$tokenizer = new Lindera\Tokenizer($dictionary);
```

`loadUserFromBytesFor()`, `loadUserFromBytes()` and `loadUserBinFromBytes()` do the same for a user dictionary. Where there is a directory, prefer `load()`, which is faster and takes less memory. See [Dictionaries in Memory](https://lindera.github.io/lindera/lindera-php/dictionary_management.html#dictionaries-in-memory).

## API Reference

All classes live in the `Lindera` namespace; the extension registers no functions.

| Class | Description |
| --- | --- |
| `Lindera\TokenizerBuilder` | Builder for creating tokenizers |
| `Lindera\Tokenizer` | Morphological analyzer |
| `Lindera\Token` | Analysis result token |
| `Lindera\NbestResult` | N-best tokenization result |
| `Lindera\CharacterFilter` | A character filter on its own |
| `Lindera\FilteredText` | What a character filter made of a text |
| `Lindera\TokenFilter` | A token filter on its own |
| `Lindera\Dictionary` | Morphological dictionary: `load()`, `loadUser()`, `loadUserFor()`, `loadFromBytes()`, `loadUserFromBytes()`, `loadUserFromBytesFor()`, `loadUserBinFromBytes()`, `build()`, `buildUser()`, `buildUserFor()`, `version()` |
| `Lindera\UserDictionary` | User-defined dictionary |
| `Lindera\Mode` | Tokenization mode: `normal()`, `decompose()`, `fromStr()` |
| `Lindera\Penalty` | Decompose mode penalty, passed to `Mode::decompose()` |
| `Lindera\Metadata` | Dictionary metadata |
| `Lindera\Schema` | Dictionary schema |
| `Lindera\FieldDefinition` | Schema field definition |
| `Lindera\FieldType` | Schema field type |
| `Lindera\Trainer` | Model training: `train()`, `export()` (`train` feature, enabled by default) |

### Stubs for static analysis

[`stubs/lindera.stubs.php`](stubs/lindera.stubs.php) declares every class of the extension for IDEs, PHPStan and Psalm. It is generated from the compiled extension and the test suite fails when it is out of date, so it cannot drift from the Rust source. Point your analyser at a copy of the file, and never include it at runtime — the extension already declares the classes.

```neon
# phpstan.neon
parameters:
    stubFiles:
        - path/to/lindera/lindera-php/stubs/lindera.stubs.php
```

## Development

```bash
make test-lindera-php      # cargo test + build the extension + PHPUnit
make test-lindera-php-pie  # the phpize / configure / make path that PIE runs
make stubs-lindera-php     # regenerate stubs/lindera.stubs.php after changing the API
make build-lindera-php     # release build
```

`composer.json` lives at the repository root, not in this directory: Packagist reads it from there, and its `php-ext.build-path` points PIE back at `lindera-php/`, where `config.m4` and `Makefile.frag` run `cargo build`.

## License

MIT
