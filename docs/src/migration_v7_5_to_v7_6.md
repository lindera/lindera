# Migrating from v7.5 to v7.6

This guide lists what v7.6.0 changes for existing code and configurations. v7.6 loads a dictionary from the contents of its files, in Rust and in every binding ([#1741](https://github.com/lindera/lindera/issues/1741)): a program that has the files in memory, such as in the assets of an app, the resources of a jar or an archive that is not unpacked, no longer has to write them to a directory first. See [Dictionaries in Memory](./lindera/segmenter.md#dictionaries-in-memory) for Rust, and the page on dictionaries of each binding. Nothing is removed, and the calls of v7.5 work as before, with the exceptions below. Look first at [a dictionary with a file that is cut](#a-dictionary-with-a-file-that-is-cut), which is an error now, where v7.5 gave wrong tokens without a word.

## Overview

| Change | Affects | What you do |
| --- | --- | --- |
| **A dictionary with a file that is cut is an error** ([#1768](https://github.com/lindera/lindera/issues/1768)) | Programs that load a dictionary that a download or a copy left incomplete; Rust code that calls `PrefixDictionary::load` with files that do not belong together | Download or copy the dictionary again. See [A dictionary with a file that is cut](#a-dictionary-with-a-file-that-is-cut) |
| **The errors of a damaged dictionary name its file** | Programs that compare the text of such an error | Compare the new text, or only the name of the file at its start |
| **Python raises `LinderaValueError` and `LinderaIOError`** ([#1775](https://github.com/lindera/lindera/issues/1775)) | Python code that checks the exact class of an error, such as `type(e) is ValueError`, or that reads the name of the class, as a traceback does | Use `isinstance`, or `except` with `ValueError`, `OSError` or `lindera.LinderaError`. See [Python](#python) |
| **`JsFieldType` and `JsFieldDefinition` of Node.js are deprecated** | Node.js and TypeScript code that uses these names | Use `FieldType` and `FieldDefinition`, before v8.0.0 removes the old names |
| **`loadDictionaryFromBytes` of WebAssembly with an argument for each file is deprecated** ([#1751](https://github.com/lindera/lindera/issues/1751)) | JavaScript code that passes the nine files as nine arguments | Pass one object with the content of each file by its name, such as the result of `loadDictionaryFiles`. See [WebAssembly](#webassembly) |
| **The functions of WebAssembly that load a user dictionary read an `ArrayBuffer`** | JavaScript code that gives them an `ArrayBuffer`, which v7.5 read as an empty file, so that the user dictionary had no effect | Check the tokens: the user dictionary takes effect now |
| **`downloadDictionary()` of `lindera-wasm/opfs` removes the old dictionary before it stores the new one** ([#1777](https://github.com/lindera/lindera/issues/1777)) | Pages that download a dictionary under a name that is in use, and go on with the old dictionary when the storing of the new one fails | Download the new dictionary under another name, and remove the old one after it. See [WebAssembly](#webassembly) |
| **A C or Java library built with `embed-cjk` has `embed-ipadic`, `embed-ko-dic` and `embed-jieba`** | C and Java programs that ask `lindera_has_feature` or `Lindera.hasFeature` for these, and take a dictionary from elsewhere when the answer is `false` | Nothing: the embedded dictionary is taken now. Remove the way around, if the program has one |
| **`new` of the Ruby classes that have no constructor raises `TypeError`** | Ruby code that calls `new` of `Lindera::Dictionary`, `UserDictionary`, `FieldType`, `FieldDefinition` or `FilteredText` | Get these objects from the functions and methods that return them. See [Ruby](#ruby) |
| **The rules of `rewrite.def` are tried in the order of the file** ([#1775](https://github.com/lindera/lindera/issues/1775)) | Training with a `rewrite.def` of one's own, where a rule stands between two rules whose patterns start with the same column | Put a more specific rule before a more general one, and train the model again. See [Training](#training) |

## A dictionary with a file that is cut

v7.5 loaded a dictionary whose `dict.valsidx`, `dict.vals`, `dict.wordsidx` or `dict.words` was cut, as by a download or a copy that stopped, and gave wrong tokens from it: unknown words only, or `*` and `UNK` for the details. v7.6 checks these four files against each other, and a file that is cut is an error that names it ([#1768](https://github.com/lindera/lindera/issues/1768)). This is so in every language, for a dictionary in a directory and for one loaded from the contents of its files. For the IPADIC of v7.5.0 with `dict.vals` cut in half:

```bash
echo "日本語の形態素解析を行うことができます。" | lindera tokenize --dict /path/to/lindera-ipadic
```

v7.5 gives wrong tokens, most of them without details (`日本語` is split, and `日本` has `*` for its reading):

```text
日本	名詞,一般,*,*,*,*,*,*,*
語	名詞,一般,*,*,*,*,*,*,*
の	助詞,連体化,*,*,*,*,の,ノ,ノ
形態	名詞,一般,*,*,*,*,*,*,*
...
```

v7.6 stops with an error:

```text
Error: LinderaError { kind: Parse, source: failed to build tokenizer: LinderaError(kind=Deserialize, source=dict.vals is cut or damaged: it has 196063 entries, but dict.valsidx counts 392126) }
```

Download or copy the dictionary again. The errors of `matrix.mtx`, `char_def.bin` and `unk.bin` name the file too, where some of them had only the message of the decoder. Their kind is `Deserialize`, as before.

The check reads a few bytes at the ends of the files, so a dictionary loads as fast as before. It does not find damage that leaves the size of a file as it was. See [DictionaryLoader / FSDictionaryLoader](./lindera-dictionary/architecture.md#dictionaryloader--fsdictionaryloader) for what it checks.

## Python

What Lindera raises is a `LinderaValueError`, which is a `ValueError` too, or a `LinderaIOError`, which is an `OSError` too. Both are a `lindera.LinderaError`, which is an exception now ([#1775](https://github.com/lindera/lindera/issues/1775)). v7.5 raised a plain `ValueError` or `IOError`:

```python
import lindera

try:
    lindera.load_dictionary("/nonexistent/lindera-ipadic")
except ValueError as e:
    print(type(e).__name__, type(e) is ValueError)
```

| v7.5 | v7.6 |
| --- | --- |
| `ValueError True` | `LinderaValueError False` |

`except ValueError` and `except IOError` catch the same errors as in v7.5. Code that compares the class itself, such as `type(e) is ValueError`, or that prints the name of the class, sees the new names. See [Error Handling](./lindera-python/tokenizer_api.md#error-handling).

The submodules can be imported by their names, such as `import lindera.trainer`, and `description` of `FieldDefinition` can be left out. The functions that load a dictionary from the contents of its files are in [Dictionaries in Memory](./lindera-python/dictionary_management.md#dictionaries-in-memory).

## Node.js

The types of the fields of a schema are named `FieldType` and `FieldDefinition`. `JsFieldType` and `JsFieldDefinition`, the names in v7.5, work as a value and as types, and are deprecated. They will be removed in v8.0.0:

```javascript
// v7.5
const { JsFieldType } = require("lindera");

// v7.6
const { FieldType } = require("lindera");
```

The functions that load a dictionary from the contents of its files are in [Dictionaries in Memory](./lindera-nodejs/dictionary_management.md#dictionaries-in-memory).

## WebAssembly

`loadDictionaryFromBytes` takes one object with the content of each file by its name ([#1751](https://github.com/lindera/lindera/issues/1751)). The result of `loadDictionaryFiles` can be given as it is:

```javascript
// v7.5
const files = await loadDictionaryFiles("ipadic");
const dictionary = loadDictionaryFromBytes(
    files.metadata, files.dictTrie, files.dictValsIdx, files.dictVals,
    files.dictWordsIdx, files.dictWords, files.matrixMtx, files.charDef, files.unk,
);

// v7.6
const dictionary = loadDictionaryFromBytes(await loadDictionaryFiles("ipadic"));
```

The form with an argument for each file still works, and warns once on the console. It will be removed in v8.0.0, and so will the properties of the result of `loadDictionaryFiles` that it takes, such as `dictTrie`:

```text
Warning: loadDictionaryFromBytes with an argument for each file is deprecated and will be removed in v8.0.0; pass one object with the content of each file by its name, such as the result of loadDictionaryFiles
```

Three things can affect a program of v7.5:

- The result of `loadDictionaryFiles` has each array under two names, the name of the file and the property of v7.5. So `worker.postMessage(files, Object.values(files).map((f) => f.buffer))` lists each buffer twice, which is an error. Put the buffers in a `Set` first, as [OPFS Dictionary Storage](./lindera-wasm/opfs.md#dictionaryfiles) shows.
- A TypeScript program that makes a `DictionaryFiles` itself lacks the nine new properties.
- The text of an error of these functions starts with `Failed to load dictionary from bytes:` or `Failed to load user dictionary from bytes:`, where it started with `metadata:`, `user_dict csv:` and so on.

The functions that load a user dictionary take a `Uint8Array` or an `ArrayBuffer`. v7.5 read an `ArrayBuffer` as an empty file, without an error, so the user dictionary had no effect. It takes effect now. An array of numbers works as in v7.5.

`lindera-wasm/opfs` stores a dictionary in a new way ([#1777](https://github.com/lindera/lindera/issues/1777)). No program needs a change:

- `hasDictionary()` is `true` only for a dictionary whose nine files are all there with their contents. A dictionary whose storing was cut off, as when the tab was closed, is `false`, so the examples of the documentation download it again. In v7.5 it was `true`, and loading the dictionary failed at every visit.
- `downloadDictionary()` removes the dictionary of the name just before it stores the new one. So when the storing fails or is cut off, as when the storage is full, the old dictionary is gone too. A download that fails before, such as with an HTTP error or a broken archive, keeps it. To keep the old dictionary in every case, download the new one under another name.
- `listDictionaries()` does not name a dictionary whose storing was cut off, and `loadDictionaryFiles()` rejects it with the error of a dictionary that is not there. `removeDictionary()` removes it.
- Two tabs no longer store, read or remove a dictionary at the same time: one waits for the other.
- `hasDictionary()` opens the nine files, and takes 1.1 to 2.1 ms for IPADIC, where it took 0.2 to 0.3 ms.

## C and Java

A library built with `embed-cjk` has IPADIC, ko-dic and Jieba embedded. In v7.5, `lindera_has_feature` of C and `Lindera.hasFeature` of Java answered `false` for `embed-ipadic`, `embed-ko-dic` and `embed-jieba` in such a library. They answer `true` now. A program that took the dictionary from elsewhere for the answer `false` takes the embedded one now. See [the features of C](./lindera-c/installation.md).

The functions that load a dictionary from the contents of its files are in the pages on dictionaries of [C](./lindera-c/dictionary_management.md#dictionaries-in-memory), [Go](./lindera-go/dictionary_management.md#dictionaries-in-memory), [.NET](./lindera-dotnet/dictionary_management.md#dictionaries-in-memory) and [Java](./lindera-java/dictionary_management.md#dictionaries-in-memory). `LINDERA_ABI_VERSION` is 2, as in v7.5: functions are added to the C API, and nothing changes in what was there.

## Ruby

`Lindera::Dictionary`, `UserDictionary`, `FieldType`, `FieldDefinition` and `FilteredText` have no `new`. In v7.5, `new` of one of them could return an empty object, whose methods did not work. It raises `TypeError` now. Get these objects from the functions and methods that return them, such as `Lindera.load_dictionary` and `Schema#get_field_by_name`.

## Training

The rules of a section of `rewrite.def` are tried in the order of the file, and the first one that matches is applied, as in MeCab ([#1775](https://github.com/lindera/lindera/issues/1775)). In v7.5, rules whose patterns start with the same column were tried together, at the place of the first of them, so a rule could be applied before one that the file has above it.

The dictionaries of the releases do not change, and neither does a model trained from `resources/training/`. With a `rewrite.def` of one's own, a model can get other contexts where a rule stands between two rules that start with the same column. Put a more specific rule before a more general one, and train the model again. See [Feature Rewrite Rules](./development/training_pipeline.md#6-feature-rewrite-rules-rewritedef).

## Rust

`lindera::dictionary` has four new functions: `load_dictionary_from_bytes`, `load_user_dictionary_from_bytes`, `load_user_dictionary_from_bytes_for` and `load_user_dictionary_bin_from_bytes`. See [Dictionaries in Memory](./lindera/segmenter.md#dictionaries-in-memory).

`PrefixDictionary::load` returns an error for files that do not belong together, and for empty details. `PrefixDictionary::from_word_entry_map` makes a dictionary without details as before. `Metadata::load` of empty data fails with the kind `Deserialize`, as for any other data that is no JSON, where it failed with the kind `Io`. An empty `metadata.json` in a directory fails as before.
