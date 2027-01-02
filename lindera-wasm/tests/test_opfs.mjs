// The OPFS helpers (`js/opfs.js`) with the module (lindera/lindera#1751), and
// with a download that is cut off (lindera/lindera#1777). Node.js has no OPFS,
// so `fake_opfs.mjs` stands in for it.
// `make types-check-lindera-wasm` builds the module and runs it.
import assert from "node:assert";
import { describe, it } from "node:test";
import { isDeepStrictEqual } from "node:util";

import {
  downloadDictionary,
  hasDictionary,
  listDictionaries,
  loadDictionaryFiles,
  removeDictionary,
} from "../js/opfs.js";
import { contents, DICTIONARY_FILES } from "./dictionary_files.mjs";
import { Site, zip } from "./fake_opfs.mjs";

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

// The order in which release 7.5.0 stored the files of its archives.
const ORDER_OF_7_5_0 = [
  "dict.vals",
  "metadata.json",
  "unk.bin",
  "dict.words",
  "matrix.mtx",
  "dict.wordsidx",
  "dict.valsidx",
  "dict.trie",
  "char_def.bin",
];

const pick = (files, names) =>
  Object.fromEntries(names.map((name) => [name, files[name]]));

// Two dictionaries, every file of which differs.
const OLD = pick(contents(), DICTIONARY_FILES);
const NEW = pick(
  contents((content) => new Uint8Array([...content, 1])),
  DICTIONARY_FILES,
);

// A site whose server has the archives of both, and other ones.
function openSite(t, others) {
  const site = new Site();
  t.mock.getter(globalThis, "navigator", () => site.navigator);
  const archives = { "/old.zip": zip(OLD), "/new.zip": zip(NEW), ...others };
  site.fetch = t.mock.method(
    globalThis,
    "fetch",
    async (url) => new Response(archives[url]),
  );
  return site;
}

async function load(name = "d") {
  return pick(await loadDictionaryFiles(name), DICTIONARY_FILES);
}

// What the examples of the documentation do.
async function visit(url) {
  if (!(await hasDictionary("d"))) await downloadDictionary(url, "d");
  return load();
}

describe("loadDictionaryFiles", () => {
  it("has each file by its name, and under the old keys", async (t) => {
    const expected = contents();
    await openSite(t).put("small", expected);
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
    await openSite(t).put("small", contents());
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

describe("a download that is cut off", () => {
  const cuts = {
    "the storage is full": async (site, n, url) => {
      site.fillAt(n);
      await assert.rejects(downloadDictionary(url, "d"), {
        name: "QuotaExceededError",
      });
      // Nothing is left behind.
      const { children } = await site.dictionaries();
      assert.deepStrictEqual([...children.keys()], [], `file ${n}`);
    },
    "the tab is closed": async (site, n, url) => {
      const stop = site.stopAt(n);
      downloadDictionary(url, "d");
      await stop.reached;
      site.reopen();
    },
  };

  for (const [how, cut] of Object.entries(cuts)) {
    for (const replaces of [false, true]) {
      const what = replaces ? "another dictionary" : "nothing";
      it(`is made again when ${how} and it replaces ${what}`, async (t) => {
        for (let n = 1; n <= DICTIONARY_FILES.length; n++) {
          const site = openSite(t);
          if (replaces) await downloadDictionary("/old.zip", "d");
          await cut(site, n, "/new.zip");

          const at = `file ${n}`;
          assert.strictEqual(await hasDictionary("d"), false, at);
          assert.deepStrictEqual(await listDictionaries(), [], at);
          await assert.rejects(
            loadDictionaryFiles("d"),
            /Dictionary "d" not found in OPFS/,
            at,
          );
          assert.deepStrictEqual(await visit("/new.zip"), NEW, at);
          assert.deepStrictEqual(await listDictionaries(), ["d"], at);
          t.mock.restoreAll();
        }
      });
    }
  }

  it("leaves what removeDictionary removes", async (t) => {
    const site = openSite(t);
    await cuts["the tab is closed"](site, 5, "/new.zip");
    await removeDictionary("d");
    assert.strictEqual((await site.dictionaries()).children.size, 0);
  });
});

describe("a dictionary that another release stored", () => {
  it("is found", async (t) => {
    const site = openSite(t);
    await site.put("d", pick(OLD, ORDER_OF_7_5_0));
    assert.strictEqual(await hasDictionary("d"), true);
    assert.deepStrictEqual(await listDictionaries(), ["d"]);
    assert.deepStrictEqual(await visit("/new.zip"), OLD);
    assert.strictEqual(site.fetch.mock.callCount(), 0);
  });

  it("is made again if it was cut off", async (t) => {
    for (let n = 1; n <= ORDER_OF_7_5_0.length; n++) {
      const site = openSite(t);
      const last = ORDER_OF_7_5_0[n - 1];
      const files = pick(OLD, ORDER_OF_7_5_0.slice(0, n));
      await site.put("d", { ...files, [last]: new Uint8Array(0) });
      assert.strictEqual(await hasDictionary("d"), false, last);
      assert.deepStrictEqual(await visit("/new.zip"), NEW, last);
      t.mock.restoreAll();
    }
  });
});

describe("a file without content", () => {
  const empty = (names, files = OLD) => ({
    ...files,
    ...Object.fromEntries(names.map((name) => [name, new Uint8Array(0)])),
  });
  // What `lindera dictionary build` makes from a lexicon without a word that
  // can be found: an index of `dict.vals` with one number.
  const noWords = { ...OLD, "dict.valsidx": new Uint8Array(4) };
  const fine = {
    "a lexicon without rows": empty(
      ["dict.vals", "dict.wordsidx", "dict.words"],
      noWords,
    ),
    // Such as rows without a cost. Their details are in the word files.
    "a lexicon whose rows are all left out": empty(["dict.vals"], noWords),
  };
  for (const [what, files] of Object.entries(fine)) {
    it(`is fine in the dictionary of ${what}`, async (t) => {
      const site = openSite(t, { "/d.zip": zip(files) });
      await downloadDictionary("/d.zip", "d");
      assert.strictEqual(await hasDictionary("d"), true);
      assert.deepStrictEqual(await load(), files);
      assert.strictEqual(site.fetch.mock.callCount(), 1);
    });
  }

  const bad = [
    ...DICTIONARY_FILES.map((name) => [[name], OLD]),
    [["dict.vals", "dict.wordsidx", "dict.words"], OLD],
    [["dict.wordsidx"], noWords],
    [["dict.words"], noWords],
    [["dict.vals", "dict.wordsidx"], noWords],
    [["dict.vals", "dict.words"], noWords],
    [["dict.vals", "matrix.mtx"], noWords],
  ];

  it("is missing in any other one", async (t) => {
    const site = openSite(t);
    const found = [];
    for (const [names, files] of bad) {
      await site.put("d", empty(names, files));
      if (await hasDictionary("d")) found.push(names);
    }
    assert.deepStrictEqual(found, []);
  });

  it("is an error in an archive, and the old dictionary stays", async (t) => {
    const { "dict.vals": _, ...noVals } = noWords;
    const archives = {
      "/matrix.zip": zip(empty(["matrix.mtx"])),
      "/vals.zip": zip(noVals),
    };
    openSite(t, archives);
    await downloadDictionary("/old.zip", "d");
    await assert.rejects(downloadDictionary("/matrix.zip", "d"), {
      message: "Missing or empty dictionary files in archive: matrix.mtx",
    });
    await assert.rejects(downloadDictionary("/vals.zip", "d"), {
      message: "Missing or empty dictionary files in archive: dict.vals",
    });
    assert.deepStrictEqual(await load(), OLD);
  });
});

describe("a file that cannot be read", () => {
  it("is not taken for one that is not there", async (t) => {
    const site = openSite(t);
    await downloadDictionary("/old.zip", "d");
    const { children } = (await site.dictionaries()).children.get("d");
    children.get("unk.bin").error = new DOMException("io", "NotReadableError");
    await assert.rejects(loadDictionaryFiles("d"), {
      name: "NotReadableError",
    });
    assert.strictEqual(await hasDictionary("d"), false);
  });
});

describe("two tabs", () => {
  it("download a dictionary once", async (t) => {
    const site = openSite(t);
    const stop = site.stopAt(5);
    const first = visit("/old.zip");
    await stop.reached;
    const second = visit("/new.zip");
    await new Promise(setImmediate);
    stop.resume();
    assert.deepStrictEqual(await second, OLD);
    assert.deepStrictEqual(await first, OLD);
    assert.strictEqual(site.fetch.mock.callCount(), 1);
  });

  it("store one dictionary after the other", async (t) => {
    openSite(t);
    await Promise.all(
      ["/old.zip", "/new.zip"].map((url) => downloadDictionary(url, "d")),
    );
    const stored = await load();
    assert.ok(
      [OLD, NEW].some((files) => isDeepStrictEqual(stored, files)),
      "the files are a mix",
    );
  });

  it("read a dictionary before it is replaced, or after", async (t) => {
    const site = openSite(t);
    await downloadDictionary("/old.zip", "d");
    let before;
    const stop = site.stopAt(5);
    const replaced = downloadDictionary("/new.zip", "d", {
      onProgress: ({ phase }) => {
        if (phase === "storing") before = load();
      },
    });
    await stop.reached;
    const after = load();
    await new Promise(setImmediate);
    stop.resume();
    assert.deepStrictEqual(await before, OLD);
    assert.deepStrictEqual(await after, NEW);
    await replaced;
  });

  it("remove a dictionary when it is stored", async (t) => {
    const site = openSite(t);
    const stop = site.stopAt(5);
    const stored = downloadDictionary("/new.zip", "d");
    await stop.reached;
    const removed = removeDictionary("d");
    await new Promise(setImmediate);
    stop.resume();
    await Promise.all([stored, removed]);
    assert.strictEqual(await hasDictionary("d"), false);
  });

  // The functions of 7.5.0 know of no lock.
  it("keep a dictionary that another release writes", async (t) => {
    const site = openSite(t);
    await downloadDictionary("/old.zip", "d");
    const { children } = await site.dictionaries();
    children.get("d").writers = 1;
    await assert.rejects(downloadDictionary("/new.zip", "d"), {
      name: "NoModificationAllowedError",
    });
    assert.deepStrictEqual(await load(), OLD);
  });
});

describe("removeDictionary", () => {
  it("rejects for a dictionary that is not there", async (t) => {
    openSite(t);
    await assert.rejects(removeDictionary("d"), { name: "NotFoundError" });
    await downloadDictionary("/old.zip", "d");
    await assert.rejects(removeDictionary("e"), { name: "NotFoundError" });
  });
});

describe("a browser without Web Locks", () => {
  it("stores and finds a dictionary", async (t) => {
    const site = openSite(t);
    site.navigator.locks = undefined;
    assert.deepStrictEqual(await visit("/old.zip"), OLD);
    assert.deepStrictEqual(await listDictionaries(), ["d"]);
    await removeDictionary("d");
    assert.strictEqual(await hasDictionary("d"), false);
  });

  // A page that is not a secure context has neither.
  it("has no dictionary without OPFS", async (t) => {
    t.mock.getter(globalThis, "navigator", () => ({}));
    assert.strictEqual(await hasDictionary("d"), false);
    assert.deepStrictEqual(await listDictionaries(), []);
    await assert.rejects(loadDictionaryFiles("d"), /not found in OPFS/);
  });
});

// Such as a frame with a `sandbox` attribute.
describe("a page that may not use the storage of the site", () => {
  it("has no dictionary", async (t) => {
    const denied = async () => {
      throw new DOMException("denied", "SecurityError");
    };
    const navigator = {
      storage: { getDirectory: denied },
      locks: { request: denied },
    };
    t.mock.getter(globalThis, "navigator", () => navigator);
    assert.strictEqual(await hasDictionary("d"), false);
    assert.deepStrictEqual(await listDictionaries(), []);
    await assert.rejects(loadDictionaryFiles("d"), { name: "SecurityError" });
  });
});
