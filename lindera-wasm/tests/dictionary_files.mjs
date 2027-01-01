// What the tests of the functions that load a dictionary from memory share.
//
// WebAssembly cannot build a dictionary, as it has no file system. So
// `make types-check-lindera-wasm` builds a small one from
// resources/connection_id_mapping with the `lindera` command, and passes its
// directory in LINDERA_WASM_TEST_DICTIONARY.
import assert from "node:assert";
import { readdirSync, readFileSync } from "node:fs";
import path from "node:path";

const directory = process.env.LINDERA_WASM_TEST_DICTIONARY;
assert.ok(
  directory,
  "LINDERA_WASM_TEST_DICTIONARY is not set; run `make types-check-lindera-wasm`",
);

// The files a dictionary is loaded from, in the order of the nine arguments
// that `loadDictionaryFromBytes` takes up to v8.
export const DICTIONARY_FILES = [
  "metadata.json",
  "dict.trie",
  "dict.valsidx",
  "dict.vals",
  "dict.wordsidx",
  "dict.words",
  "matrix.mtx",
  "char_def.bin",
  "unk.bin",
];

// The files of the small dictionary, each content as `convert` makes it.
export function contents(convert = (content) => content) {
  return Object.fromEntries(
    readdirSync(directory).map((name) => [
      name,
      convert(new Uint8Array(readFileSync(path.join(directory, name)))),
    ]),
  );
}
