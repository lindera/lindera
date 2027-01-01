// The OPFS helpers (`js/opfs.js`) with the module (lindera/lindera#1751).
// Node.js has no OPFS, so the directory of a dictionary in it is made here.
// `make types-check-lindera-wasm` builds the module and runs it.
import assert from "node:assert";
import { describe, it } from "node:test";

import { loadDictionaryFiles } from "../js/opfs.js";
import { contents, DICTIONARY_FILES } from "./dictionary_files.mjs";

// The module keeps its memory to itself, so it is taken when the module is
// loaded.
const { Instance } = WebAssembly;
let memory;
WebAssembly.Instance = function (...args) {
  const instance = new Instance(...args);
  memory = instance.exports.memory;
  return instance;
};
const lindera = await import("../pkg-node/lindera_wasm.js");
WebAssembly.Instance = Instance;

// The keys of `loadDictionaryFiles` up to v7.5.0, each with its file. They go
// in v8.0.0.
const OLD_KEYS = {
  metadata: "metadata.json",
  dictTrie: "dict.trie",
  dictValsIdx: "dict.valsidx",
  dictVals: "dict.vals",
  dictWordsIdx: "dict.wordsidx",
  dictWords: "dict.words",
  matrixMtx: "matrix.mtx",
  charDef: "char_def.bin",
  unk: "unk.bin",
};

// The OPFS directory `/lindera/dictionaries/small`, with the small dictionary.
function useOpfs(t, files) {
  const directory = {
    getDirectoryHandle: async () => directory,
    getFileHandle: async (name) => ({
      getFile: async () => new Blob([files[name]]),
    }),
  };
  const storage = { getDirectory: async () => directory };
  t.mock.getter(globalThis, "navigator", () => ({ storage }));
}

describe("loadDictionaryFiles", () => {
  it("has each file by its name, and under the old keys", async (t) => {
    const expected = contents();
    useOpfs(t, expected);
    const files = await loadDictionaryFiles("small");

    assert.deepStrictEqual(
      Object.keys(files).sort(),
      [...DICTIONARY_FILES, ...Object.keys(OLD_KEYS)].sort(),
    );
    for (const name of DICTIONARY_FILES) {
      assert.deepStrictEqual(files[name], expected[name], name);
    }
    for (const [key, name] of Object.entries(OLD_KEYS)) {
      assert.strictEqual(files[key], files[name], key);
    }
  });

  it("gives what loadDictionaryFromBytes takes", async (t) => {
    useOpfs(t, contents());
    const warn = t.mock.method(console, "warn", () => {});
    const files = await loadDictionaryFiles("small");
    const dictionary = lindera.loadDictionaryFromBytes(files);
    assert.deepStrictEqual(
      new lindera.Tokenizer(dictionary)
        .tokenize("東京都")
        .map((token) => token.surface),
      ["東京", "都"],
    );
    assert.deepStrictEqual(warn.mock.calls, []);
  });
});

describe("loadDictionaryFromBytes", () => {
  // The memory of WebAssembly grows and never shrinks, and the result of
  // `loadDictionaryFiles` has every file under two keys.
  it("does not copy a file that it does not read", () => {
    const size = 64 * 1024 * 1024;
    const files = { ...contents(), dictWords: new Uint8Array(size) };
    const before = memory.buffer.byteLength;
    lindera.loadDictionaryFromBytes(files);
    const grown = memory.buffer.byteLength - before;
    assert.ok(grown < size / 2, `the memory grew by ${grown} bytes`);
  });
});
