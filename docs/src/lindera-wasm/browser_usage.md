# Browser Usage

## ES Module Import

In browser environments, you must initialize the WASM module before using any Lindera functions. The default export `__wbg_init` handles this initialization.

The recommended approach is to load dictionaries from OPFS rather than embedding them in the WASM binary:

```javascript
import __wbg_init, { Mode, TokenizerBuilder, loadDictionaryFromBytes } from 'lindera-wasm';
import { downloadDictionary, loadDictionaryFiles, hasDictionary } from 'lindera-wasm/opfs';

async function main() {
    // Initialize the WASM module (must be called once before using any API)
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

    const builder = new TokenizerBuilder();
    builder.setDictionaryInstance(dictionary);
    builder.setMode(Mode.normal());
    const tokenizer = builder.build();

    const tokens = tokenizer.tokenize("形態素解析を行います");
    tokens.forEach(token => {
        console.log(`${token.surface}: ${token.details.join(',')}`);
    });
}

main();
```

## Using Embedded Dictionaries (Advanced)

If you built with an `embed-*` feature flag, you can use embedded dictionaries instead of OPFS:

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

    const tokens = tokenizer.tokenize("形態素解析を行います");
    tokens.forEach(token => {
        console.log(`${token.surface}: ${token.details.join(',')}`);
    });
}

main();
```

## HTML Example

A minimal HTML page using lindera-wasm with OPFS dictionary loading:

```html
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <title>Lindera WASM Demo</title>
</head>
<body>
    <textarea id="input" rows="4" cols="50">関西国際空港限定トートバッグ</textarea>
    <br>
    <button id="tokenize" disabled>Tokenize</button>
    <pre id="output">Loading dictionary...</pre>

    <script type="module">
        import __wbg_init, { Mode, TokenizerBuilder, loadDictionaryFromBytes } from './pkg/lindera_wasm.js';
        import { downloadDictionary, loadDictionaryFiles, hasDictionary } from './pkg/opfs.js';

        let tokenizer;

        async function init() {
            await __wbg_init();

            // Download dictionary if not cached
            if (!await hasDictionary("ipadic")) {
                document.getElementById('output').textContent = 'Downloading dictionary...';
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

            const builder = new TokenizerBuilder();
            builder.setDictionaryInstance(dictionary);
            builder.setMode(Mode.normal());
            tokenizer = builder.build();

            document.getElementById('tokenize').disabled = false;
            document.getElementById('output').textContent = 'Ready!';
        }

        document.getElementById('tokenize').addEventListener('click', () => {
            const text = document.getElementById('input').value;
            const tokens = tokenizer.tokenize(text);
            const output = tokens.map(t =>
                `${t.surface}\t${t.details.join(',')}`
            ).join('\n');
            document.getElementById('output').textContent = output;
        });

        init();
    </script>
</body>
</html>
```

## Webpack Configuration

The `lindera-wasm` package is built with wasm-pack's `web` target, and modern
bundlers can consume it directly. When using Webpack 5, enable the
`asyncWebAssembly` experiment:

```javascript
// webpack.config.js
module.exports = {
    experiments: {
        asyncWebAssembly: true,
    },
    module: {
        rules: [
            {
                test: /\.wasm$/,
                type: "webassembly/async",
            },
        ],
    },
};
```

Then import the package and call the default-exported async init function
once before using any API (the web-target build requires it, bundled or not):

```javascript
import __wbg_init, { Mode, TokenizerBuilder, loadDictionaryFromBytes } from 'lindera-wasm';
import { loadDictionaryFiles } from 'lindera-wasm/opfs';

await __wbg_init();

// Load dictionary from OPFS (see OPFS Dictionary Storage for setup)
const files = await loadDictionaryFiles("ipadic");
const dictionary = loadDictionaryFromBytes(
    files.metadata, files.dictTrie, files.dictValsIdx, files.dictVals,
    files.dictWordsIdx, files.dictWords, files.matrixMtx, files.charDef, files.unk,
);

const builder = new TokenizerBuilder();
builder.setDictionaryInstance(dictionary);
builder.setMode(Mode.normal());
const tokenizer = builder.build();
```

## Vite / Rollup Setup

Vite supports the web-target WASM build out of the box. Install `lindera-wasm`
from npm, or place a locally built `pkg/` directory in your project and import
directly:

```javascript
import __wbg_init, { Mode, TokenizerBuilder, loadDictionaryFromBytes } from './pkg/lindera_wasm.js';
import { loadDictionaryFiles } from './pkg/opfs.js';

await __wbg_init();
// Load dictionary from OPFS and use TokenizerBuilder as shown above
```

When installing from npm, exclude the package from Vite's dependency
pre-bundling:

```javascript
// vite.config.js
export default {
    optimizeDeps: {
        exclude: ["lindera-wasm"],
    },
};
```

## Chrome Extension Considerations

Chrome extensions using Manifest V3 restrict `WebAssembly.compile` and `WebAssembly.instantiate` by default. To use lindera-wasm in an extension, you need to add `wasm-unsafe-eval` to your Content Security Policy:

```json
{
    "content_security_policy": {
        "extension_pages": "script-src 'self' 'wasm-unsafe-eval'; object-src 'self'"
    }
}
```

Note that `wasm-unsafe-eval` only allows WebAssembly execution and does not permit arbitrary JavaScript `eval()`.

## Performance Tips

- **Initialize once**: Call `__wbg_init()` once at application startup, not on every tokenization request.
- **Reuse the tokenizer**: Create the `Tokenizer` instance once and reuse it for multiple calls to `tokenize()`.
- **Web Workers**: For heavy tokenization workloads, consider running Lindera in a Web Worker to avoid blocking the main thread.
