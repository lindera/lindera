# テキスト処理パイプライン

Lindera Node.js は、トークナイズ前に文字フィルタを適用し、トークナイズ後にトークンフィルタを適用する、組み合わせ可能なテキスト処理パイプラインをサポートしています。フィルタは `TokenizerBuilder` に追加され、追加された順序で実行されます。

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

```javascript
const { CharacterFilter, TokenFilter, TokenizerBuilder } = require("lindera");

const normalize = new CharacterFilter("unicode_normalize", { kind: "nfkc" });
const stopTags = new TokenFilter("japanese_stop_tags", { tags: ["助詞,連体化"] });

const tokenizer = new TokenizerBuilder()
  .setDictionary("embedded://ipadic")
  .appendCharacterFilter(normalize)
  .appendTokenFilter(stopTags)
  .build();
console.log(tokenizer.tokenize("㍿の本").map((token) => token.surface).join(" / "));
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

```javascript
const { TokenizerBuilder } = require("lindera");

const builder = new TokenizerBuilder();
builder.setDictionary("embedded://ipadic");
builder.appendCharacterFilter("unicode_normalize", { kind: "nfkc" });
const tokenizer = builder.build();
```

サポートされる正規化形式: `"nfc"`、`"nfkc"`、`"nfd"`、`"nfkd"`。

### mapping

マッピングテーブルに従って文字や文字列を置換します。

```javascript
const builder = new TokenizerBuilder();
builder.setDictionary("embedded://ipadic");
builder.appendCharacterFilter("mapping", {
  mapping: {
    "\u30fc": "-",
    "\uff5e": "~",
  },
});
const tokenizer = builder.build();
```

### japanese_iteration_mark

日本語の踊り字（繰り返し記号）を完全な形に展開します。

```javascript
const builder = new TokenizerBuilder();
builder.setDictionary("embedded://ipadic");
builder.appendCharacterFilter("japanese_iteration_mark", {
  normalize_kanji: true,
  normalize_kana: true,
});
const tokenizer = builder.build();
```

## トークンフィルタ

トークンフィルタはトークナイズ後にトークンを変換または除去します。

### lowercase

トークンの表層形を小文字に変換します。

```javascript
const builder = new TokenizerBuilder();
builder.setDictionary("embedded://ipadic");
builder.appendTokenFilter("lowercase", {});
const tokenizer = builder.build();
```

### japanese_base_form

辞書の形態素情報を使用して、活用形を基本形（辞書形）に置換します。

```javascript
const builder = new TokenizerBuilder();
builder.setDictionary("embedded://ipadic");
builder.appendTokenFilter("japanese_base_form", {});
const tokenizer = builder.build();
```

### japanese_stop_tags

指定されたタグに一致する品詞のトークンを除去します。

```javascript
const builder = new TokenizerBuilder();
builder.setDictionary("embedded://ipadic");
builder.appendTokenFilter("japanese_stop_tags", {
  tags: ["助詞,格助詞,一般", "助詞,係助詞", "助詞,連体化", "助動詞"],
});
const tokenizer = builder.build();
```

> [!NOTE]
> タグは 4 階層のカンマ区切りに正規化され（不足分は `*` で補完）、各トークンの品詞詳細 4 つ（辞書スキーマで `part_of_speech` という名前のフィールドから始まる 4 つ。スキーマにそのフィールドが無い場合は先頭の詳細から）と完全一致で比較されます。
> IPADIC の助詞トークンは必ず `助詞,係助詞` のようにサブカテゴリを持つため、`助詞` 単独では一致しません。
> 一方、助動詞はサブカテゴリを持たないため（`助動詞,*,*,*`）、`助動詞` 単独で一致します。

### japanese_keep_tags

指定されたタグに一致する品詞のトークンのみを保持します。その他のトークンはすべて除去されます。

```javascript
const builder = new TokenizerBuilder();
builder.setDictionary("embedded://ipadic");
builder.appendTokenFilter("japanese_keep_tags", {
  tags: ["名詞,一般"],
});
const tokenizer = builder.build();
```

## パイプラインの完全な例

以下の例では、複数の文字フィルタとトークンフィルタを1つのパイプラインに組み合わせています：

```javascript
const { Mode, TokenizerBuilder } = require("lindera");

const builder = new TokenizerBuilder();
builder.setMode(Mode.normal());
builder.setDictionary("embedded://ipadic");
// Preprocessing
builder.appendCharacterFilter("unicode_normalize", { kind: "nfkc" });
builder.appendCharacterFilter("japanese_iteration_mark", {
  normalize_kanji: true,
  normalize_kana: true,
});
// Postprocessing
builder.appendTokenFilter("japanese_base_form", {});
builder.appendTokenFilter("japanese_stop_tags", {
  tags: ["助詞,格助詞,一般", "助詞,係助詞", "助詞,連体化", "助動詞", "記号,句点", "記号,読点"],
});
builder.appendTokenFilter("lowercase", {});
const tokenizer = builder.build();

const tokens = tokenizer.tokenize("Ｌｉｎｄｅｒａは形態素解析を行うライブラリです。");
for (const token of tokens) {
  console.log(`${token.surface}\t${token.details.join(",")}`);
}
```

このパイプラインでは：

1. `unicode_normalize` が全角文字を半角に変換（NFKC 正規化）
2. `japanese_iteration_mark` が踊り字を展開
3. `japanese_base_form` が活用形のトークンを基本形に変換
4. `japanese_stop_tags` が助詞（格助詞・係助詞・連体化）・助動詞・句読点を除去
5. `lowercase` がアルファベットを小文字に正規化

## フィルタを単独で使う

フィルタは、[`CharacterFilter`](./tokenizer_api.md#characterfilter) と [`TokenFilter`](./tokenizer_api.md#tokenfilter) のオブジェクトとしても作れます。名前と引数はビルダーのメソッドと同じで、ビルダーを使わずに適用できます：

```javascript
const { CharacterFilter, TokenFilter, Tokenizer, loadDictionary } = require("lindera");

const dictionary = loadDictionary("embedded://ipadic");
const normalize = new CharacterFilter("unicode_normalize", { kind: "nfkc" });
const baseForm = new TokenFilter("japanese_base_form");
const stopTags = new TokenFilter("japanese_stop_tags", {
  tags: ["助詞,連体化", "助詞,格助詞,一般", "助動詞", "記号,句点"],
});

const text = "㍿リンデラの本を読んだ。";
const filtered = normalize.apply(text);
let tokens = new Tokenizer(dictionary).tokenize(filtered.text);
tokens = baseForm.apply(tokens, dictionary);
tokens = stopTags.apply(tokens, dictionary);

const original = Buffer.from(text);
for (const token of tokens) {
  const start = filtered.correctStartOffset(token.byteStart);
  const end = filtered.correctEndOffset(token.byteEnd);
  console.log(`${token.surface}\t${start}-${end}\t${original.subarray(start, end)}`);
}
```

```text
株式会社	0-3	㍿
リンデラ	3-15	リンデラ
本	18-21	本
読む	24-30	読ん
```

トークンの位置は `filtered.text` での位置です。`㍿` が `株式会社` に変わっているので、`correctStartOffset` と `correctEndOffset` で、フィルタを適用する前のテキストでの位置に直します。位置は、トークンフィルタを適用した後に直してください。文字フィルタが複数あるときは、最後に適用したものから順に直します。

同じオブジェクトを `TokenizerBuilder` に渡すと（[フィルタをオブジェクトで渡す](#フィルタをオブジェクトで渡す)）、上と同じトークンが得られます。位置はトークナイザーが直すので、元のテキストでの位置になります。

1 つのフィルタは、何度でも、複数のビルダーでも使えます。フィルタは別のスレッドに送れないので、worker ごとに、トークナイザーと同じようにフィルタも作ってください。トークンは送れます。
