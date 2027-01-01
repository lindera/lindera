# Installation

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (stable toolchain)
- [wasm-pack](https://wasm-bindgen.github.io/wasm-pack/installer/) (v0.10+)

## Obtaining Dictionaries

Lindera WASM does not bundle dictionaries by default. The recommended approach for browser environments is to download a dictionary at runtime, from the site that serves the page, and to keep it in the OPFS (Origin Private File System) of the browser.

### Putting a Dictionary on the Site

Pre-built dictionaries are on the [GitHub Releases](https://github.com/lindera/lindera/releases) page. Download the archive of a dictionary, `lindera-ipadic-<version>.zip` for IPADIC, for the version of `lindera-wasm` you use, and put it on the site that serves your page.

A page cannot download the archive from GitHub itself. GitHub sends it without the header that lets the page of another site read it (`Access-Control-Allow-Origin`, see [CORS](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CORS)), so the browser refuses it, and `downloadDictionary()` fails.

The page then downloads the archive from its own site with the OPFS helpers, and keeps the files in the browser:

```javascript
import { downloadDictionary, hasDictionary } from 'lindera-wasm/opfs';

if (!await hasDictionary("ipadic")) {
    await downloadDictionary("/dictionaries/lindera-ipadic-<version>.zip", "ipadic");
}
```

During development, a proxy in the development server can take the place of the copy. The [example](https://github.com/lindera/lindera/tree/main/lindera-wasm/example) has one for webpack-dev-server.

See [OPFS Dictionary Storage](./opfs.md) for the full workflow.

## Building with wasm-pack

Build the WASM package (the published `lindera-wasm` npm package is built with
the `web` target):

```bash
wasm-pack build --target web
```

The output is written to the `pkg/` directory inside the `lindera-wasm` crate.
It does not have the OPFS helpers. To import them from `pkg/opfs.js`, copy them
there:

```bash
cp js/opfs.js js/opfs.d.ts pkg/
```

wasm-pack also supports other targets (e.g. `--target nodejs`) if you need a
custom build, but the web-target build is what this documentation assumes.

## Why the web Target (and Not bundler)?

wasm-pack's default `--target` is `bundler`, yet the published `lindera-wasm`
package is deliberately built with `--target web`. The target names are
somewhat misleading, so here is what each one actually produces:

- `--target bundler` (the wasm-pack default) emits JavaScript that imports
  the `.wasm` file as an ES module. This relies on the WebAssembly ESM
  integration proposal, which is not yet a finalized web standard; in
  practice the only bundler that understands the output is Webpack with the
  `asyncWebAssembly` experiment enabled. The default dates from the era when
  Webpack was the dominant bundler -- despite the generic name, the output is
  effectively Webpack-specific. Vite, for example, needs extra plugins
  (`vite-plugin-wasm` plus top-level-await support) to consume it.
- `--target web` emits standards-based code only: the `.wasm` file is
  resolved via `new URL('lindera_wasm_bg.wasm', import.meta.url)` and loaded
  with `fetch` + `WebAssembly.instantiateStreaming` inside an explicit async
  init function. This runs in browsers as native ES modules with no build
  step at all, and modern bundlers (Vite, Webpack 5) recognize the
  `new URL(..., import.meta.url)` pattern and ship the `.wasm` file as an
  asset; with Rollup, copy the file beside the bundle. The one cost is that you must call `await __wbg_init()` once before
  using the API.

In short, the bundler target is zero-config for Webpack only, while the web
target runs everywhere at the cost of one explicit init call. Up to v5,
Lindera published both variants (`lindera-wasm-web` and
`lindera-wasm-bundler`); v6 consolidates on the single portable build. If you
are migrating from `lindera-wasm-bundler`, see the
[v5 to v6 migration guide](../migration_v5_to_v6.md).

## Available Feature Flags (Advanced)

For advanced users who want to embed dictionaries directly into the WASM binary, the following feature flags are available. This increases the binary size significantly but eliminates the need to download dictionaries at runtime.

| Feature | Dictionary | Language |
| --- | --- | --- |
| `embed-ipadic` | IPADIC | Japanese |
| `embed-unidic` | UniDic | Japanese |
| `embed-sudachidict` | SudachiDict | Japanese (note: ~570MB, generally impractical for WASM) |
| `embed-jumandic` | JUMAN dictionary | Japanese (note: 125 MB) |
| `embed-ko-dic` | ko-dic | Korean |
| `embed-cc-cedict` | CC-CEDICT | Chinese |
| `embed-jieba` | Jieba | Chinese |
| `embed-cjk` | IPADIC + ko-dic + Jieba | CJK (all) |

UniDic CWJ and UniDic CSJ have no `embed-unidic-cwj` or `embed-unidic-csj` here: each dictionary takes 1.2 GB, which is not practical for WASM ([#216](https://github.com/lindera/lindera/issues/216), [#1358](https://github.com/lindera/lindera/issues/1358)).

The token filter `japanese_dependency` is in every build (feature `dependency`, on by default), without a model. `embed-dependency-ipadic`, `embed-dependency-unidic`, `embed-dependency-unidic-cwj` and `embed-dependency-unidic-csj` embed the model for that dictionary.

You can combine multiple dictionaries by enabling multiple feature flags:

```bash
wasm-pack build --target web --features embed-ipadic,embed-ko-dic
```

## NPM Package Naming Convention

The unscoped `lindera-wasm-*` prefix is the Lindera project's namespace. If you
publish a custom build with embedded dictionaries to npm, use a name under your
own scope so it cannot be mistaken for an official package:

```text
@your-scope/lindera-wasm-{dict}
```

Examples:

- `@your-scope/lindera-wasm-ipadic`
- `@your-scope/lindera-wasm-unidic`
- `@your-scope/lindera-wasm-cjk`

To set the package name before publishing, edit the `name` field in the
generated `pkg/package.json`. Add `snippets` to its `files` as well: the
package needs the JavaScript that wasm-bindgen puts in `pkg/snippets/` (the
function that makes the token objects), and the `files` that wasm-pack writes
do not list that directory. Check with `npm pack --dry-run` that the tarball
has it. Note that a package with an embedded dictionary
redistributes that dictionary, so follow the dictionary's license terms
(attribution and so on) as well.

> [!NOTE]
> This project's own release workflow (`.github/workflows/release.yml`) only builds and publishes a single package to npm -- `lindera-wasm`, built with `wasm-pack --target web` and without any `embed-*` feature. Unscoped dictionary-suffixed names such as `lindera-wasm-ipadic` are reserved by the project (leftovers from pre-v3 releases, no longer updated) and must not be claimed by third parties; in this documentation they only illustrate what a local build with an `embed-*` feature (see [Available Feature Flags](#available-feature-flags-advanced) above) would produce.

## Installing from npm

The pre-built package is available on npm:

```bash
npm install lindera-wasm
```

Or with yarn:

```bash
yarn add lindera-wasm
```

Because the package is a web-target build, call the default-exported async
init function once before using any API:

```javascript
import __wbg_init, { TokenizerBuilder } from 'lindera-wasm';

await __wbg_init();
```

This applies both in browsers (native ES modules) and when the package is
consumed through a bundler: see [Browser Usage](./browser_usage.md) for
Webpack, Vite and Rollup.

> [!NOTE]
> The npm package does not include dictionaries. Use the OPFS helpers to download dictionaries at runtime. See [OPFS Dictionary Storage](./opfs.md).
