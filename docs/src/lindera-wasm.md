# Lindera WASM

Lindera WASM provides WebAssembly bindings for Lindera's morphological analysis engine, built with [wasm-bindgen](https://wasm-bindgen.github.io/wasm-bindgen/). It enables Japanese, Korean, and Chinese text tokenization directly in web browsers, Node.js, and bundler environments.

## Distribution

The `lindera-wasm` package on npm is one build, made with the `web` target of [wasm-pack](https://wasm-bindgen.github.io/wasm-pack/): ES modules that work in a browser without a build step, and with bundlers such as Webpack, Vite and Rollup. See [Why the web Target](./lindera-wasm/installation.md#why-the-web-target-and-not-bundler).

## Dictionaries

The package has no dictionary: a program loads one at run time, from the contents of its files. See [Obtaining Dictionaries](./lindera-wasm/installation.md#obtaining-dictionaries). A build of your own can embed dictionaries, with feature flags:

| Feature Flag | Dictionary | Language |
| --- | --- | --- |
| (none) | No embedded dictionary | -- |
| `embed-ipadic` | IPADIC | Japanese |
| `embed-unidic` | UniDic | Japanese |
| `embed-sudachidict` | SudachiDict | Japanese |
| `embed-jumandic` | JUMAN dictionary | Japanese |
| `embed-ko-dic` | ko-dic | Korean |
| `embed-cc-cedict` | CC-CEDICT | Chinese |
| `embed-jieba` | Jieba | Chinese |
| `embed-cjk` | IPADIC + ko-dic + Jieba | CJK |

## Sections

- [Installation](./lindera-wasm/installation.md) -- Building and installing lindera-wasm packages
- [Quick Start](./lindera-wasm/quickstart.md) -- Minimal working example
- [Tokenizer API](./lindera-wasm/tokenizer_api.md) -- Full API reference for JavaScript/TypeScript
- [Dictionary Management](./lindera-wasm/dictionary_management.md) -- Loading and building dictionaries
- [Browser Usage](./lindera-wasm/browser_usage.md) -- Integration with web applications
- [OPFS Dictionary Storage](./lindera-wasm/opfs.md) -- Persistent dictionary caching with OPFS
