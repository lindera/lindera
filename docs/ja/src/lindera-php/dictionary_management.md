# 辞書管理

Lindera PHP は、形態素解析で使用する辞書の読み込み、ビルド、管理のためのクラスを提供します。

## 辞書の読み込み

### システム辞書

`Lindera\Dictionary::load($uri)` を使用してシステム辞書を読み込みます。[GitHub Releases](https://github.com/lindera/lindera/releases) からビルド済み辞書をダウンロードし、展開したディレクトリのパスを指定してください：

```php
<?php

$dictionary = Lindera\Dictionary::load('/path/to/lindera-ipadic');
```

**埋め込み辞書（上級者向け）** -- `embed-*` feature フラグ付きでビルドした場合、埋め込み辞書を使用できます：

```php
<?php

$dictionary = Lindera\Dictionary::load('embedded://ipadic');
```

### ユーザー辞書

ユーザー辞書はシステム辞書にカスタム語彙を追加します。`Lindera\Dictionary::loadUserFor()` を使用して、組み合わせるシステム辞書に合わせて読み込みます。

```php
<?php

$dictionary = Lindera\Dictionary::load('/path/to/lindera-ipadic');
$userDictionary = Lindera\Dictionary::loadUserFor('/path/to/user_dictionary.csv', $dictionary);
```

`.csv` はシステム辞書のメタデータでビルドし、ビルドしながら接続コスト行列と
照らして確認します。文脈 ID が行列の範囲外にある行は、その CSV の行番号と表層形を
示す `ValueError` になります（[文脈 ID](../concepts/user_dictionary.md#文脈-id)
を参照）。`.bin` はビルドされたとおりに読み込みます。

`Lindera\Dictionary::loadUser($uri, $metadata)` は、メタデータだけでユーザー辞書を
読み込みます。この方法で読み込んだ `.csv` はシステム辞書と組み合わせるときに
確認し、エラーは見出し語をその単語 ID で示します：

```php
<?php

$dictionary = Lindera\Dictionary::load('/path/to/lindera-ipadic');
$metadata = $dictionary->metadata();
$userDictionary = Lindera\Dictionary::loadUser('/path/to/user_dictionary.csv', $metadata);
```

トークナイザーの作成時にユーザー辞書を渡します：

```php
<?php

$dictionary = Lindera\Dictionary::load('/path/to/lindera-ipadic');
$userDictionary = Lindera\Dictionary::loadUserFor('/path/to/user_dictionary.csv', $dictionary);

$tokenizer = new Lindera\Tokenizer($dictionary, Lindera\Mode::normal(), $userDictionary);
```

または、ビルダー経由で設定します：

```php
<?php

$builder = new Lindera\TokenizerBuilder();
$builder->setDictionary('/path/to/lindera-ipadic');
$builder->setUserDictionary('/path/to/user_dictionary.csv');
$tokenizer = $builder->build();
```

### Dictionary メソッド

| メソッド | 戻り値 | 説明 |
| --- | --- | --- |
| `Dictionary::load($uri)` | `Dictionary` | システム辞書を読み込む |
| `Dictionary::loadUser($path, $metadata)` | `UserDictionary` | ユーザー辞書を読み込む |
| `Dictionary::loadUserFor($path, $dictionary)` | `UserDictionary` | システム辞書に合わせてユーザー辞書を読み込む |
| `Dictionary::version()` | `string` | Lindera のバージョン文字列を返す |
| `Dictionary::build($source, $dest, $metadata, $context_id_freq = null)` | `void` | 辞書をビルドする |
| `Dictionary::buildUser($kind, $source, $dest, $metadata)` | `void` | ユーザー辞書をビルドする |
| `Dictionary::buildUserFor($source, $dest, $dictionary)` | `void` | システム辞書に合わせてユーザー辞書をビルドする |
| `$dictionary->metadata()` | `Metadata` | 辞書のメタデータを返す |
| `$dictionary->metadataName()` | `string` | 辞書名を返す |
| `$dictionary->metadataEncoding()` | `string` | 辞書のエンコーディングを返す |

## 辞書のビルド

### システム辞書のビルド

ソースファイルからシステム辞書をビルドします：

```php
<?php

$metadata = Lindera\Metadata::fromJsonFile('/path/to/metadata.json');
Lindera\Dictionary::build('/path/to/input_dir', '/path/to/output_dir', $metadata);
```

入力ディレクトリには辞書のソースファイル（CSV レキシコン、matrix.def など）が含まれている必要があります。

`Lindera\Metadata::fromJsonFile` で読み込んだメタデータは `metadata.json` の `space_penalty` ルールを保持し、ビルドした辞書にもそのルールが同梱されます。そのため ko-dic をビルドした場合も、左側空白ペナルティはデフォルトでオンのままです。トークナイザーごとにオフにするには `TokenizerBuilder::setSpacePenalty(false)` を使います（[Tokenizer API](./tokenizer_api.md#setspacepenaltyvalue) を参照）。コンストラクタで作成した `Metadata` はルールを持ちません。

`Lindera\Metadata::fromJsonFile` で読み込んだメタデータは、ko-dic・UniDic・UniDic CWJ・UniDic CSJ の `metadata.json` が有効にしている `connection_id_mapping` も保持します。このときビルドは、`lindera dictionary build` と同じく連接コスト行列の文脈 ID を参照頻度の順に付け替え、連接コストを引くときのキャッシュ局所性を高めます。トークナイズの結果は変わりません。4 番目の引数 `$context_id_freq` に文脈 ID の頻度表（辞書クレートの `context_id_freq.txt` など）を渡すと、`lindera dictionary build --context-id-freq` と同じく、コーパスでの頻度で ID を並べます。渡さなければ、辞書の項目の数で並べます。これは頻度の代わりとしてはずっと弱いものです。`connection_id_mapping` のない辞書は頻度表を読みません。

```php
<?php

$metadata = Lindera\Metadata::fromJsonFile('/path/to/lindera-ko-dic/metadata.json');
Lindera\Dictionary::build(
    '/path/to/mecab-ko-dic',
    '/path/to/output_dir',
    $metadata,
    '/path/to/lindera-ko-dic/context_id_freq.txt'
);
```

以下は IPADIC 辞書をダウンロードしてビルドする例です：

```php
<?php

$url = 'https://lindera.dev/mecab-ipadic-2.7.0-20070801.tar.gz';
$filename = '/tmp/mecab-ipadic-2.7.0-20070801.tar.gz';

// Download and extract dictionary source
file_put_contents($filename, file_get_contents($url));
$phar = new PharData($filename);
$phar->extractTo('/tmp/', null, true);

// Load metadata and build
$metadata = Lindera\Metadata::fromJsonFile('resources/ipadic_metadata.json');
Lindera\Dictionary::build(
    '/tmp/mecab-ipadic-2.7.0-20070801',
    '/tmp/lindera-ipadic',
    $metadata
);
```

### ユーザー辞書のビルド

組み合わせるシステム辞書に合わせて、CSV ファイルからユーザー辞書をビルドします：

```php
<?php

$dictionary = Lindera\Dictionary::load('/path/to/lindera-ipadic');
Lindera\Dictionary::buildUserFor('user_words.csv', '/path/to/user_dictionary.bin', $dictionary);
$userDict = Lindera\Dictionary::loadUserFor('/path/to/user_dictionary.bin', $dictionary);
```

CSV はシステム辞書のメタデータでビルドし、接続コスト行列と照らして確認します。
文脈 ID が行列の範囲外にある行は、その CSV の行番号と表層形を示す `ValueError`
になり、ファイルは書き出しません（[文脈 ID](../concepts/user_dictionary.md#文脈-id)
を参照）。2 番目の引数は書き出すファイルのパスです。ローダーは拡張子で
ユーザー辞書の読み込み方を決めるので、`.bin` で終えてください。

`Lindera\Dictionary::buildUser($kind, $input_file, $output_dir, $metadata)` は、
メタデータだけでユーザー辞書をビルドします。`$output_dir` も、名前に反して
ディレクトリではなく、書き出すファイルのパスです。各行はシステム辞書と
組み合わせるときに確認し、エラーは見出し語をその単語 ID で示します：

```php
<?php

$metadata = new Lindera\Metadata();
Lindera\Dictionary::buildUser('ipadic', 'user_words.csv', '/path/to/user_dictionary.bin', $metadata);
```

第一引数（`$kind`、上の例では `'ipadic'`）は現時点では未使用で、将来のために
予約されています。システム辞書に合わせてビルドするには
`Lindera\Dictionary::buildUserFor` を使います。

## Metadata

`Metadata` クラスは辞書のパラメータを設定します。

### Metadata の作成

```php
<?php

// デフォルトのメタデータ
$metadata = Lindera\Metadata::createDefault();

// カスタムメタデータ
$metadata = new Lindera\Metadata('my_dictionary', 'UTF-8', -10000);
```

### JSON からの読み込み

```php
$metadata = Lindera\Metadata::fromJsonFile('metadata.json');
```

### プロパティ

| プロパティ | 型 | デフォルト | 説明 |
| --- | --- | --- | --- |
| `name` | `string` | `"default"` | 辞書名 |
| `encoding` | `string` | `"UTF-8"` | 文字エンコーディング |
| `default_word_cost` | `int` | `-10000` | 未知語のデフォルトコスト |

### `toArray()`

メタデータを連想配列（値はすべて文字列）で返します。ko-dic のようにメタデータが左側空白ペナルティのルールを持つ場合は、そのルールを JSON 文字列で保持する `space_penalty` エントリも含まれます。ルールがなければこのキーはありません：

```php
<?php

$metadata = Lindera\Metadata::fromJsonFile('/path/to/ko-dic/metadata.json');
$rules = json_decode($metadata->toArray()['space_penalty'], true);
// ['rules' => [['pos' => ['EC', 'EF', ...], 'cost' => 3000], ...]]
```

## Schema

`Schema` クラスは辞書のフィールド構造を定義します。

### Schema の作成

```php
<?php

// デフォルトスキーマ（IPADIC 互換）
$schema = Lindera\Schema::createDefault();

// カスタムスキーマ
$schema = new Lindera\Schema(['surface', 'pos']);
```

### メソッド

| メソッド | 戻り値 | 説明 |
| --- | --- | --- |
| `fieldCount()` | `int` | フィールド数を返す |
| `getFieldIndex($name)` | `int` | フィールドのインデックスを返す（見つからない場合は `-1`） |
| `getFieldByName($name)` | `FieldDefinition` または `null` | フィールド情報を返す |
| `getCustomFields()` | `array<string>` | カスタムフィールド名の配列を返す |
| `validateRecord($record)` | `void` | レコードがスキーマに適合するか検証する |

### Schema プロパティ

| プロパティ | 型 | 説明 |
| --- | --- | --- |
| `fields` | `array<string>` | フィールド名の配列 |
