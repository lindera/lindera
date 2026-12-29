# Quick Start

## Web (Browser) -- OPFS Dictionary Loading

The recommended approach is to download dictionaries at runtime using the OPFS helpers:

```javascript
import __wbg_init, { Mode, TokenizerBuilder, loadDictionaryFromBytes } from 'lindera-wasm';
import { downloadDictionary, loadDictionaryFiles, hasDictionary } from 'lindera-wasm/opfs';

async function main() {
    await __wbg_init();

    // Download dictionary if not cached
    if (!await hasDictionary("ipadic")) {
        await downloadDictionary(
            "https://github.com/lindera/lindera/releases/download/v<version>/lindera-ipadic-<version>.zip",
            "ipadic",
        );
    }

    // Load dictionary from OPFS
    const files = await loadDictionaryFiles("ipadic");
    const dictionary = loadDictionaryFromBytes(
        files.metadata, files.dictTrie, files.dictValsIdx, files.dictVals,
        files.dictWordsIdx, files.dictWords, files.matrixMtx, files.charDef, files.unk,
    );

    // Build tokenizer
    const builder = new TokenizerBuilder();
    builder.setDictionaryInstance(dictionary);
    builder.setMode(Mode.normal());
    const tokenizer = builder.build();

    const tokens = tokenizer.tokenize("関西国際空港限定トートバッグ");
    tokens.forEach(token => {
        console.log(`${token.surface}\t${token.details.join(',')}`);
    });
}

main();
```

> **Note:** Download a pre-built dictionary from [GitHub Releases](https://github.com/lindera/lindera/releases). See [OPFS Dictionary Storage](./opfs.md) for the full workflow.

Expected output:

```text
関西国際空港	名詞,固有名詞,組織,*,*,*,関西国際空港,カンサイコクサイクウコウ,カンサイコクサイクーコー
限定	名詞,サ変接続,*,*,*,*,限定,ゲンテイ,ゲンテイ
トートバッグ	名詞,一般,*,*,*,*,*,*,*
```

## Using Embedded Dictionaries (Advanced)

If you built with an `embed-*` feature flag, you can use embedded dictionaries:

> [!NOTE]
> `@your-scope/lindera-wasm-ipadic` is a package of one's own here: a local build with the `embed-ipadic` feature, named as [NPM Package Naming Convention](./installation.md#npm-package-naming-convention) says. Only `lindera-wasm` is published by this project, with no dictionary; the unscoped names such as `lindera-wasm-ipadic` on npm are old 2.x builds, not this package.

```javascript
import __wbg_init, { Mode, TokenizerBuilder } from '@your-scope/lindera-wasm-ipadic';

async function main() {
    await __wbg_init();

    const builder = new TokenizerBuilder();
    builder.setDictionary("embedded://ipadic");
    builder.setMode(Mode.normal());
    const tokenizer = builder.build();

    const tokens = tokenizer.tokenize("関西国際空港限定トートバッグ");
    tokens.forEach(token => {
        console.log(`${token.surface}\t${token.details.join(',')}`);
    });
}

main();
```

## Using Filters

You can add character filters and token filters to the tokenization pipeline:

```javascript
import __wbg_init, { Mode, TokenizerBuilder, loadDictionaryFromBytes } from 'lindera-wasm';
import { loadDictionaryFiles } from 'lindera-wasm/opfs';

async function main() {
    await __wbg_init();

    // Assume dictionary is already cached in OPFS
    const files = await loadDictionaryFiles("ipadic");
    const dictionary = loadDictionaryFromBytes(
        files.metadata, files.dictTrie, files.dictValsIdx, files.dictVals,
        files.dictWordsIdx, files.dictWords, files.matrixMtx, files.charDef, files.unk,
    );

    const builder = new TokenizerBuilder();
    builder.setDictionaryInstance(dictionary);
    builder.setMode(Mode.normal());

    // Add Unicode NFKC normalization
    builder.appendCharacterFilter("unicode_normalize", { kind: "nfkc" });

    // Add a stop-tags filter to remove particles and auxiliary verbs
    builder.appendTokenFilter("japanese_stop_tags", {
        tags: ["助詞,格助詞,一般", "助詞,係助詞", "助詞,連体化", "助動詞"]
    });

    const tokenizer = builder.build();
    const tokens = tokenizer.tokenize("Ｌｉｎｄｅｒａは形態素解析エンジンです");
    tokens.forEach(token => {
        console.log(`${token.surface}\t${token.details.join(',')}`);
    });
}

main();
```

### Filters as Objects

A filter can also be made first, as an object, and given to the same methods. With the `dictionary` of the example above:

```javascript
import { CharacterFilter, TokenFilter, TokenizerBuilder } from 'lindera-wasm';

const normalize = new CharacterFilter("unicode_normalize", { kind: "nfkc" });
const stopTags = new TokenFilter("japanese_stop_tags", { tags: ["助詞,連体化"] });

const tokenizer = new TokenizerBuilder()
    .setDictionaryInstance(dictionary)
    .appendCharacterFilter(normalize)
    .appendTokenFilter(stopTags)
    .build();
console.log(tokenizer.tokenize("㍿の本").map(token => token.surface).join(" / "));
```

```text
株式会社 / 本
```

The tokenizer applies the filters in the order they were appended, whether they were given by name or as objects, and one builder takes both. One object can go into several builders.

A name that is no filter fails when the object is made, and so do arguments that the filter cannot work with, such as a `kind` that `unicode_normalize` does not have. For a filter given by name, they fail when `build` builds the tokenizer. Some mistakes, such as an argument that the filter does not know, are ignored with a warning in v7, and will be errors in v8.0.0: see [Mistakes in a Configuration](../lindera-analysis/configuration.md#mistakes-in-a-configuration).

An object can also be applied without a tokenizer: see [Filters on Their Own](./tokenizer_api.md#filters-on-their-own).

## N-Best Tokenization

Retrieve multiple tokenization candidates ranked by cost:

```javascript
const results = tokenizer.tokenizeNbest("すもももももももものうち", 3);
results.forEach((result, rank) => {
    console.log(`--- NBEST ${rank + 1} (cost=${result.cost}) ---`);
    result.tokens.forEach(token => {
        console.log(`${token.surface}\t${token.details.join(',')}`);
    });
});
```
