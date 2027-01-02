# OPFS Dictionary Storage

Lindera WASM provides OPFS (Origin Private File System) helper utilities for persistent dictionary caching in web browsers. This allows you to download dictionaries once and reuse them across sessions without embedding them in the WASM binary.

## Overview

The OPFS helpers are distributed as a separate JavaScript module (`opfs.js`) alongside the WASM package. They provide functions to download, store, load, and manage dictionaries using the browser's Origin Private File System.

Dictionaries are stored under the OPFS path `lindera/dictionaries/<name>/`.

## Import

```javascript
import { downloadDictionary, loadDictionaryFiles, removeDictionary,
         listDictionaries, hasDictionary } from 'lindera-wasm/opfs';
```

## Functions

### `downloadDictionary(url, name, options?)`

Downloads a dictionary zip archive, extracts it, and stores the files in OPFS.

The archive should be a zip file containing the 9 required dictionary files, optionally nested in a subdirectory.

A dictionary that is stored under the same name is removed just before the files are stored. So when the storing fails or is cut off, there is no dictionary under the name, neither the old one nor the new one.

- **Parameters**:
  - `url` (string) -- URL of the dictionary zip archive: on the site of the page, or on one that lets the page read it. GitHub Releases does not (see [Putting a Dictionary on the Site](./installation.md#putting-a-dictionary-on-the-site))
  - `name` (string) -- Name to store the dictionary under (e.g., `"ipadic"`)
  - `options` (object, optional):
    - `onProgress` (function) -- Progress callback
    - `fetchInit` (`RequestInit`, optional) -- Additional options passed through to `fetch()` (e.g., custom headers, credentials, an `AbortSignal`)
- **Returns**: `Promise<void>`

```javascript
await downloadDictionary(
    "https://example.com/ipadic.zip",
    "ipadic",
    {
        onProgress: (progress) => {
            switch (progress.phase) {
                case "downloading":
                    console.log(`Downloading: ${progress.loaded}/${progress.total} bytes`);
                    break;
                case "extracting":
                    console.log("Extracting archive...");
                    break;
                case "storing":
                    console.log("Storing in OPFS...");
                    break;
                case "complete":
                    console.log("Done!");
                    break;
            }
        },
    },
);
```

#### Progress Callback

The `onProgress` callback receives an object with the following shape:

| Property | Type | Description |
| --- | --- | --- |
| `phase` | `string` | `"downloading"`, `"extracting"`, `"storing"`, or `"complete"` |
| `loaded` | `number \| undefined` | Bytes downloaded (only during `"downloading"` phase) |
| `total` | `number \| undefined` | Total bytes if known (only during `"downloading"` phase) |

### `loadDictionaryFiles(name)`

Loads dictionary files from OPFS as an object of `Uint8Array` values.

The returned object can be passed directly to `loadDictionaryFromBytes()` in a release after 7.5.0. With 7.5.0, [give each file as an argument](./dictionary_management.md#an-argument-for-each-file).

- **Parameters**: `name` (string) -- The dictionary name (e.g., `"ipadic"`)
- **Returns**: `Promise<DictionaryFiles>`

```javascript
const files = await loadDictionaryFiles("ipadic");
```

#### DictionaryFiles

An object with the content of each file, a `Uint8Array`, by the name of the file:

| Property | Property up to 7.5.0 | Content |
| --- | --- | --- |
| `"metadata.json"` | `metadata` | Dictionary metadata |
| `"dict.trie"` | `dictTrie` | Char-wise double-array trie |
| `"dict.valsidx"` | `dictValsIdx` | Word values index |
| `"dict.vals"` | `dictVals` | Word value data |
| `"dict.wordsidx"` | `dictWordsIdx` | Word details index |
| `"dict.words"` | `dictWords` | Word details |
| `"matrix.mtx"` | `matrixMtx` | Connection cost matrix |
| `"char_def.bin"` | `charDef` | Character definitions |
| `"unk.bin"` | `unk` | Unknown word dictionary |

The names of the files are the properties in a release after 7.5.0. Such a release has the properties up to 7.5.0 too, which are the same arrays. They are deprecated and will be removed in v8.0.0.

As each array is there twice, a program that transfers the files to a worker has to list each buffer once:

```javascript
const buffers = new Set(Object.values(files).map((content) => content.buffer));
worker.postMessage(files, [...buffers]);
```

### `removeDictionary(name)`

Removes a dictionary from OPFS, and what is left of one whose download was cut off.

- **Parameters**: `name` (string) -- The dictionary name to remove
- **Returns**: `Promise<void>`

```javascript
await removeDictionary("ipadic");
```

### `listDictionaries()`

Lists all dictionaries stored in OPFS, those for which `hasDictionary()` is true.

- **Returns**: `Promise<string[]>` -- Array of dictionary names

```javascript
const names = await listDictionaries();
console.log(names); // e.g., ["ipadic", "unidic"]
```

### `hasDictionary(name)`

Checks if a dictionary exists in OPFS with all its files.

- **Parameters**: `name` (string) -- The dictionary name to check
- **Returns**: `Promise<boolean>`

```javascript
if (await hasDictionary("ipadic")) {
    console.log("Dictionary is cached");
}
```

It is false when `downloadDictionary()` was cut off while it stored the files, because the tab was closed or the storage was full. So a program that downloads the dictionary when `hasDictionary()` is false, as in the [workflow](#complete-workflow) below, downloads it again at the next visit. While another tab stores the dictionary, `hasDictionary()` waits until that is done.

This needs a release after 7.5.0. Up to 7.5.0, `hasDictionary()` is true from the moment the storing starts, and loading a dictionary whose storing was cut off fails.

## Complete Workflow

A typical workflow for using OPFS-based dictionaries:

```javascript
import __wbg_init, { Mode, TokenizerBuilder, loadDictionaryFromBytes } from 'lindera-wasm';
import { downloadDictionary, loadDictionaryFiles, hasDictionary } from 'lindera-wasm/opfs';

async function main() {
    await __wbg_init();

    const DICT_NAME = "ipadic";
    const DICT_URL = "/dictionaries/lindera-ipadic-<version>.zip";

    // Download dictionary if not already cached
    if (!await hasDictionary(DICT_NAME)) {
        await downloadDictionary(DICT_URL, DICT_NAME, {
            onProgress: ({ phase, loaded, total }) => {
                if (phase === "downloading" && total) {
                    console.log(`${(loaded / total * 100).toFixed(1)}%`);
                }
            },
        });
    }

    // Load dictionary from OPFS
    const files = await loadDictionaryFiles(DICT_NAME);
    const dictionary = loadDictionaryFromBytes(files);

    // Build tokenizer
    const builder = new TokenizerBuilder();
    builder.setDictionaryInstance(dictionary);
    builder.setMode(Mode.normal());
    const tokenizer = builder.build();

    // Tokenize
    const tokens = tokenizer.tokenize("形態素解析を行います");
    tokens.forEach(token => {
        console.log(`${token.surface}\t${token.details.join(',')}`);
    });
}

main();
```

## Required Dictionary Files

A valid dictionary archive must contain these 9 files:

| File | Description |
| --- | --- |
| `metadata.json` | Dictionary metadata (name, encoding, schema, etc.) |
| `dict.trie` | Char-wise double-array trie structure |
| `dict.valsidx` | Word values index |
| `dict.vals` | Word value data |
| `dict.wordsidx` | Word details index |
| `dict.words` | Word details (morphological features) |
| `matrix.mtx` | Connection cost matrix |
| `char_def.bin` | Character category definitions |
| `unk.bin` | Unknown word dictionary |

## Browser Compatibility

OPFS requires a [secure context](https://developer.mozilla.org/en-US/docs/Web/Security/Secure_Contexts) (HTTPS or localhost). `downloadDictionary()` needs more than the other functions: it writes the files with [`createWritable()`](https://developer.mozilla.org/en-US/docs/Web/API/FileSystemFileHandle/createWritable), and extracts the archive with the `"deflate-raw"` format of [`DecompressionStream`](https://developer.mozilla.org/en-US/docs/Web/API/DecompressionStream). The first versions with each, from the compatibility data of MDN:

| Browser | OPFS | `createWritable()` | `"deflate-raw"` | So `downloadDictionary()` |
| --- | --- | --- | --- | --- |
| Chrome, Edge | 86 | 86 | 103 | 103 |
| Firefox | 111 | 111 | 113 | 113 |
| Safari | 15.2 | 26 | 16.4 | 26 |
