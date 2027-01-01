// The functions that load a dictionary from memory (lindera/lindera#1751),
// called through the JavaScript that wasm-pack generates, which the Rust tests
// cannot do for a function. `make types-check-lindera-wasm` builds the module
// and runs it.
import assert from "node:assert";
import { readFileSync } from "node:fs";
import { describe, it } from "node:test";

import * as lindera from "../pkg-node/lindera_wasm.js";
import { contents, DICTIONARY_FILES } from "./dictionary_files.mjs";

// The entry of the small dictionary, and a word that is not in it.
const TEXT = "東京都";

const USER_TEXT = "東京スカイツリーへ行く";
const SIMPLE_CSV = "東京スカイツリー,カスタム名詞,トウキョウスカイツリー\n";
// The context ID of line 2 is outside IPADIC's 1316 x 1316 connection matrix.
const OUT_OF_RANGE_CSV =
  "東京タワー,1288,1288,-1000,名詞,固有名詞,一般,*,*,*,東京タワー,トウキョウタワー,トウキョウタワー\n" +
  "東京スカイツリー,60000,1288,-1000,名詞,固有名詞,一般,*,*,*,東京スカイツリー,トウキョウスカイツリー,トウキョウスカイツリー\n";

const WARNING =
  "Warning: loadDictionaryFromBytes with an argument for each file is deprecated and will be removed in v8.0.0; pass one object with the content of each file by its name, such as the result of loadDictionaryFiles";

const { loadDictionaryFromBytes } = lindera;

function encode(text) {
  return new TextEncoder().encode(text);
}

// The contents in the order of the nine arguments of the deprecated form.
function inOrder(files) {
  return DICTIONARY_FILES.map((name) => files[name]);
}

function tokens(dictionary, text = TEXT, userDictionary = undefined) {
  return new lindera.Tokenizer(dictionary, undefined, userDictionary).tokenize(
    text,
  );
}

// The string that a call throws.
function thrown(call) {
  try {
    call();
  } catch (error) {
    assert.strictEqual(typeof error, "string", String(error));
    return error;
  }
  assert.fail("nothing was thrown");
}

describe("loadDictionaryFromBytes", () => {
  // This test is the first to use the deprecated form: the warning is given
  // once in a process.
  it("takes an argument for each file, with a warning", (t) => {
    const warn = t.mock.method(console, "warn", () => {});
    const files = contents();
    const expected = tokens(loadDictionaryFromBytes(files));
    assert.deepStrictEqual(warn.mock.calls, []);

    for (const load of [
      loadDictionaryFromBytes,
      lindera.load_dictionary_from_bytes,
    ]) {
      const dictionary = load(...inOrder(files));
      assert.deepStrictEqual(tokens(dictionary), expected);
      assert.strictEqual(dictionary.name, "connection_id_mapping");
    }
    assert.deepStrictEqual(
      warn.mock.calls.map((call) => call.arguments),
      [[WARNING]],
    );

    // An array of numbers, which the type has up to v7.5.0, is a content too.
    const args = inOrder(files).map((content) => [...content]);
    assert.deepStrictEqual(tokens(loadDictionaryFromBytes(...args)), expected);

    // Any other value is checked as in the other form.
    args[1] = "bytes";
    assert.strictEqual(
      thrown(() => loadDictionaryFromBytes(...args)),
      "dictTrie must be a Uint8Array or an ArrayBuffer, got string",
    );
  });

  it("takes the content of each file by its name", () => {
    const files = contents();
    const expected = tokens(loadDictionaryFromBytes(files));
    assert.deepStrictEqual(
      expected.map((token) => token.surface),
      ["東京", "都"],
    );
    assert.strictEqual(expected[0].details[6], "東京");

    const inReverse = Object.fromEntries(
      DICTIONARY_FILES.toReversed().map((name) => [name, files[name]]),
    );
    const withOthers = {
      "NOTICE.txt": encode("a notice"),
      empty: new Uint8Array(0),
      ...files,
    };
    for (const given of [
      contents((content) => content.buffer),
      contents((content) => Buffer.from(content)),
      inReverse,
      withOthers,
    ]) {
      for (const load of [
        loadDictionaryFromBytes,
        lindera.load_dictionary_from_bytes,
      ]) {
        const dictionary = load(given);
        assert.deepStrictEqual(tokens(dictionary), expected);
        assert.strictEqual(dictionary.name, "connection_id_mapping");
        assert.strictEqual(dictionary.encoding, "UTF-8");
      }
    }
  });

  it("is a function that can be passed to map", () => {
    const loaded = [contents(), contents()].map(loadDictionaryFromBytes);
    assert.deepStrictEqual(tokens(loaded[0]), tokens(loaded[1]));
  });

  it("keeps a copy of the contents", () => {
    const files = contents();
    const dictionary = loadDictionaryFromBytes(files);
    const expected = tokens(dictionary);
    for (const content of Object.values(files)) {
      content.fill(0);
    }
    assert.deepStrictEqual(tokens(dictionary), expected);
  });

  it("names a file that is missing", () => {
    for (const missing of DICTIONARY_FILES) {
      const files = contents();
      delete files[missing];
      assert.match(
        thrown(() => loadDictionaryFromBytes(files)),
        new RegExp(
          `^Failed to load dictionary from bytes: .*no ${missing.replace(".", "\\.")}\\)$`,
        ),
      );
    }
  });

  it("names the format version of a dictionary it cannot read", () => {
    const files = contents();
    const metadata = JSON.parse(
      new TextDecoder().decode(files["metadata.json"]),
    );
    const current = metadata.format_version;
    files["metadata.json"] = encode(
      JSON.stringify({ ...metadata, format_version: current - 1 }),
    );
    assert.match(
      thrown(() => loadDictionaryFromBytes(files)),
      new RegExp(
        `^Failed to load dictionary from bytes: .*has format version ${current - 1}, but .* reads format version ${current}`,
      ),
    );
  });

  it("refuses what is not an object with the files", () => {
    const expected =
      "files must be an object with the content of each file by its name";
    const files = contents();
    for (const [args, found] of [
      [[], "undefined"],
      [[null], "null"],
      [[new Map(Object.entries(files))], "an object without properties"],
      [[Promise.resolve(files)], "an object without properties"],
      [[files["metadata.json"]], "a typed array"],
      // One argument short of the deprecated form.
      [inOrder(files).slice(0, 8), "a typed array"],
    ]) {
      assert.strictEqual(
        thrown(() => loadDictionaryFromBytes(...args)),
        `${expected}, got ${found}`,
      );
    }
    assert.strictEqual(
      thrown(() => loadDictionaryFromBytes({ ...files, "dict.trie": 1 })),
      'files["dict.trie"] must be a Uint8Array or an ArrayBuffer, got number',
    );
  });
});

describe("the functions that load a user dictionary from bytes", () => {
  const ipadic = lindera.loadDictionary("embedded://ipadic");
  const csv = encode(SIMPLE_CSV);
  const bin = readFileSync(
    new URL(
      "../../resources/user_dict/ipadic_simple_userdic.bin",
      import.meta.url,
    ),
  );
  const functions = {
    loadUserDictionaryFromBytes: [csv, ipadic.metadata],
    load_user_dictionary_from_bytes: [csv, ipadic.metadata],
    loadUserDictionaryFromBytesFor: [csv, ipadic],
    load_user_dictionary_from_bytes_for: [csv, ipadic],
    loadUserDictionaryBinFromBytes: [bin],
    load_user_dictionary_bin_from_bytes: [bin],
  };

  for (const [name, [content, ...rest]] of Object.entries(functions)) {
    it(`${name} takes a Uint8Array, an ArrayBuffer and an array of numbers`, () => {
      for (const given of [
        new Uint8Array(content),
        new Uint8Array(content).buffer,
        [...content],
      ]) {
        const userDictionary = lindera[name](given, ...rest);
        assert.strictEqual(
          tokens(ipadic, USER_TEXT, userDictionary)[0].surface,
          "東京スカイツリー",
        );
      }
      const argument = rest.length === 0 ? "bytes" : "csv";
      assert.strictEqual(
        thrown(() => lindera[name](SIMPLE_CSV, ...rest)),
        `${argument} must be a Uint8Array or an ArrayBuffer, got string`,
      );
    });
  }

  it("name what cannot be read", () => {
    assert.match(
      thrown(() =>
        lindera.loadUserDictionaryFromBytesFor(
          encode(OUT_OF_RANGE_CSV),
          ipadic,
        ),
      ),
      /^Failed to load user dictionary from bytes: .*line 2 \(surface: '東京スカイツリー'\)/,
    );
    // The cause is there too.
    assert.match(
      thrown(() =>
        lindera.loadUserDictionaryFromBytes(
          encode("東京,1288\n"),
          ipadic.metadata,
        ),
      ),
      /^Failed to load user dictionary from bytes: .*Line 1 has 2 fields[^]*3 or 13\+ fields/,
    );
    assert.match(
      thrown(() => lindera.loadUserDictionaryBinFromBytes(csv)),
      /^Failed to load user dictionary from bytes: /,
    );
  });

  it("leave the dictionary usable when an argument throws", () => {
    const dictionary = lindera.loadDictionary("embedded://ipadic");
    assert.throws(
      () => lindera.loadUserDictionaryFromBytesFor([1n], dictionary),
      TypeError,
    );
    // `free()` throws for a dictionary that is still borrowed.
    dictionary.free();
  });
});
