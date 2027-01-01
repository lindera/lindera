# lindera-wasm

WebAssembly of Lindera

![Screenshot from 2025-09-13 23-05-49](https://github.com/user-attachments/assets/a6ca165a-825c-4260-ba52-d76cd262a21f)

## Demo Application

- <https://lindera.github.io/lindera/demo/>

## npm

- <https://www.npmjs.com/package/lindera-wasm> — Lindera WASM

## Dictionary

Pre-built dictionaries are available from [GitHub Releases](https://github.com/lindera/lindera/releases).
Download a dictionary archive (e.g. `lindera-ipadic-*.zip`), put it on the site that serves your page, and load it at runtime with the OPFS helpers. A page cannot download it from GitHub itself, as GitHub sends no CORS header.
See the [example application](example/) for a working demo of downloading and loading dictionaries.

## Usage

### Web Usage

The `lindera-wasm` package is built with wasm-pack's `web` target. Call the
default-exported async init function (`__wbg_init`) once before using any API.
Dictionaries are loaded at runtime, from the contents of their files: the OPFS helpers download an archive from your site and keep its files in the browser, and `loadDictionaryFromBytes()` takes the files.

```js
import __wbg_init, { Mode, TokenizerBuilder, loadDictionaryFromBytes, version } from 'lindera-wasm';
import { downloadDictionary, hasDictionary, loadDictionaryFiles } from 'lindera-wasm/opfs';

async function main() {
    await __wbg_init();

    // Download the dictionary of the release of this package from your site,
    // the first time only. A dictionary has the format of its release, so the
    // name it is kept under has the version.
    const v = version();
    const name = `ipadic-${v}`;
    if (!await hasDictionary(name)) {
        await downloadDictionary(`/dictionaries/lindera-ipadic-${v}.zip`, name);
    }

    // Load dictionary from OPFS
    const files = await loadDictionaryFiles(name);
    const dict = loadDictionaryFromBytes(files);

    const builder = new TokenizerBuilder();
    builder.setDictionaryInstance(dict);
    builder.setMode(Mode.normal());
    const tokenizer = builder.build();

    const tokens = tokenizer.tokenize("すもももももももものうち");
    tokens.forEach(token => {
        console.log(`${token.surface}: ${token.details.join(", ")}`);
    });
}

main();
```

When a download was cut off while it stored the files, `hasDictionary()` is true although files are missing, and loading the dictionary fails: call `removeDictionary(name)` of `lindera-wasm/opfs`, and download it again.

`loadDictionaryFromBytes(files)` needs a release after 7.5.0. With 7.5.0, [give each file as an argument](https://lindera.github.io/lindera/lindera-wasm/dictionary_management.html#an-argument-for-each-file).

### Bundler Usage (Webpack, Rollup, etc.)

Bundlers use the same `lindera-wasm` package. Vite and Webpack 5 take the
web-target build without any configuration for `.wasm` files, and with Rollup
you copy `lindera_wasm_bg.wasm` beside the bundle; call `await __wbg_init()` before using any API, exactly as in the
web usage above. The dictionary loading approach is also the same.

### Token Properties

Each token object has the following properties:

| Property | Type | Description |
| -------- | ---- | ----------- |
| `surface` | `string` | Surface form of the token |
| `byteStart` | `number` | Start byte position in the original text |
| `byteEnd` | `number` | End byte position in the original text |
| `position` | `number` | Position index of the token |
| `positionLength` | `number` | Number of positions the token spans: 1, or more for a token a filter made of several or kept beside its parts |
| `wordId` | `number` | Word ID in the dictionary |
| `isUnknown` | `boolean` | Whether the token is an unknown word |
| `details` | `string[]` | Morphological details array |
| `dependency` | `object` (optional) | The bunsetsu of the token and its head, when the token filter `japanese_dependency` ran |

Tokens are plain JavaScript objects, not class instances, so read `details`
directly (`token.details[0]`) and pass a token to `JSON.stringify` as-is.

### Filters on Their Own

A filter is also an object, which can be applied without a tokenizer and appended to a builder. With the `dict` of the example above:

```js
import { CharacterFilter, TokenFilter, Tokenizer, TokenizerBuilder } from 'lindera-wasm';

const normalize = new CharacterFilter("unicode_normalize", { kind: "nfkc" });
const stopTags = new TokenFilter("japanese_stop_tags", { tags: ["助詞,係助詞"] });

// One by one
const { text, correctEndOffset } = normalize.apply("㍿は本を読んだ。");
const tokens = stopTags.apply(new Tokenizer(dict).tokenize(text), dict);
console.log(correctEndOffset(tokens[0].byteEnd)); // 3: the end of ㍿ in the text before the filter

// In a tokenizer
const tokenizer = new TokenizerBuilder()
    .setDictionary(dict)
    .appendCharacterFilter(normalize)
    .appendTokenFilter(stopTags)
    .build();
```

### For Vite Projects

You should exclude this package in the `optimizeDeps`:

```js
// vite.config.js
import { defineConfig } from 'vite'

export default defineConfig({
  optimizeDeps: {
    exclude: [
      "lindera-wasm"
    ]
  },
})
```

### For Browser Extension Development

Set the `cors` config in vite.config.js:

```js
// vite.config.js
import { defineConfig } from 'vite'

export default defineConfig({
  server: {
    cors: {
      origin: [
        /chrome-extension:\/\//,
      ],
    },
  },
})
```

And set the `content_security_policy` to contain `wasm-unsafe-eval` in manifest.json:

```json
"content_security_policy": {
  "extension_pages": "script-src 'self' 'wasm-unsafe-eval';"
}
```

## Development

### Install project dependencies

- wasm-pack : <https://wasm-bindgen.github.io/wasm-pack/installer/>

### Setup repository

```shell
# Clone the Lindera project repository
% git clone git@github.com:lindera/lindera.git
% cd lindera
```

### Build project

```shell
% make build-lindera-wasm
```

### Run tests

```shell
% make test-lindera-wasm
```

### Build example web application

```shell
% make build-lindera-wasm-example
```

### Run example web application

```shell
% make run-lindera-wasm-example
```
