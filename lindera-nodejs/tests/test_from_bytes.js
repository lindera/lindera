const assert = require("assert");
const { spawnSync } = require("child_process");
const fs = require("fs");
const os = require("os");
const path = require("path");
const { after, before, describe, it } = require("node:test");
const v8 = require("v8");
const vm = require("vm");

const lindera = require("../index.js");

// Skip the tests of user dictionaries if embedded IPADIC is not available
const hasEmbeddedIpadic = (() => {
  try {
    lindera.loadDictionary("embedded://ipadic");
    return true;
  } catch {
    return false;
  }
})();

// The hooks exist only in a build with the `test-hooks` feature, which
// `make test-lindera-nodejs` enables and a release build never does.
const hasTestHooks = typeof lindera.__externalMemoryForTest === "function";

// The source of a dictionary with one entry, 東京.
const FIXTURE = path.join(
  __dirname,
  "..",
  "..",
  "resources",
  "connection_id_mapping",
);
const EXAMPLE = path.join(__dirname, "..", "examples", "embed");

// The files a dictionary is loaded from.
const DICTIONARY_FILES = [
  "metadata.json",
  "char_def.bin",
  "matrix.mtx",
  "dict.trie",
  "dict.valsidx",
  "dict.vals",
  "dict.wordsidx",
  "dict.words",
  "unk.bin",
];

// The entry of the dictionary, and a word that is not in it.
const TEXT = "東京都";

const USER_TEXT = "東京スカイツリーへ行く";
const SIMPLE_CSV = "東京スカイツリー,カスタム名詞,トウキョウスカイツリー\n";
// The context ID of line 2 is outside IPADIC's 1316 x 1316 connection matrix.
const OUT_OF_RANGE_CSV =
  "東京タワー,1288,1288,-1000,名詞,固有名詞,一般,*,*,*,東京タワー,トウキョウタワー,トウキョウタワー\n" +
  "東京スカイツリー,60000,1288,-1000,名詞,固有名詞,一般,*,*,*,東京スカイツリー,トウキョウスカイツリー,トウキョウスカイツリー\n";

// The directory of a small dictionary, built from the fixture.
let small;

before(() => {
  small = fs.mkdtempSync(path.join(os.tmpdir(), "lindera-small-"));
  lindera.buildDictionary(
    path.join(FIXTURE, "source"),
    small,
    lindera.Metadata.fromJsonFile(path.join(FIXTURE, "metadata.json")),
  );
});

after(() => fs.rmSync(small, { recursive: true, force: true }));

// The files of the small dictionary, each content as `convert` makes it.
function contents(convert = (content) => content) {
  return Object.fromEntries(
    fs
      .readdirSync(small)
      .map((name) => [name, convert(fs.readFileSync(path.join(small, name)))]),
  );
}

// A new `ArrayBuffer` with the bytes of `content`.
function arrayBuffer(content) {
  return new Uint8Array(content).buffer;
}

function tokens(dictionary, text = TEXT, userDictionary = undefined) {
  return new lindera.Tokenizer(dictionary, null, userDictionary).tokenize(text);
}

describe("loadDictionaryFromBytes", () => {
  it("loads a dictionary from the contents of its files", () => {
    const fromDirectory = lindera.loadDictionary(small);
    const expected = tokens(fromDirectory);
    assert.deepStrictEqual(
      expected.map((token) => token.surface),
      ["東京", "都"],
    );

    const built = contents();
    for (const name of DICTIONARY_FILES) {
      assert.ok(name in built, name);
    }
    const inReverse = Object.fromEntries(
      DICTIONARY_FILES.toReversed().map((name) => [name, built[name]]),
    );
    const withOthers = {
      "NOTICE.txt": Buffer.from("a notice"),
      empty: new Uint8Array(0),
      "": Buffer.from("a file without a name"),
      "辞書.txt": Buffer.from([0xff]),
      7: Buffer.from("a file whose name is a number"),
      [Symbol("a symbol")]: Buffer.from("not a file"),
      ...built,
    };

    for (const files of [built, inReverse, withOthers]) {
      const dictionary = lindera.loadDictionaryFromBytes(files);
      assert.deepStrictEqual(tokens(dictionary), expected);
      assert.strictEqual(dictionary.metadataName(), "connection_id_mapping");
      assert.strictEqual(dictionary.metadataEncoding(), "UTF-8");
      assert.deepStrictEqual(
        dictionary.metadata().toObject(),
        fromDirectory.metadata().toObject(),
      );
    }
  });

  it("takes a Uint8Array and an ArrayBuffer", () => {
    const expected = tokens(lindera.loadDictionary(small));
    const kinds = {
      Uint8Array: (content) => new Uint8Array(content),
      ArrayBuffer: arrayBuffer,
      // Three bytes into its buffer, and five before the end of it.
      "a part of a buffer": (content) => {
        const whole = new Uint8Array(content.length + 8).fill(0xff);
        whole.set(content, 3);
        return whole.subarray(3, 3 + content.length);
      },
      "a view of shared memory": (content) => {
        const shared = new Uint8Array(new SharedArrayBuffer(content.length));
        shared.set(content);
        return shared;
      },
    };
    for (const [kind, convert] of Object.entries(kinds)) {
      const dictionary = lindera.loadDictionaryFromBytes(contents(convert));
      assert.deepStrictEqual(tokens(dictionary), expected, kind);
    }
  });

  it("keeps a copy of the contents", () => {
    const expected = tokens(lindera.loadDictionary(small));
    const views = contents((content) => new Uint8Array(content));
    const buffers = contents(arrayBuffer);
    for (const files of [views, buffers]) {
      const dictionary = lindera.loadDictionaryFromBytes(files);
      for (const content of Object.values(files)) {
        // Of an array, the constructor makes a copy, and of a buffer a view.
        const bytes =
          content instanceof ArrayBuffer ? new Uint8Array(content) : content;
        bytes.fill(0);
      }
      assert.deepStrictEqual(tokens(dictionary), expected);
    }
  });

  it("copies a content before it reads the next one", () => {
    const expected = tokens(lindera.loadDictionary(small));
    const built = contents(arrayBuffer);
    const files = {};
    let last;
    for (const [name, content] of Object.entries(built)) {
      Object.defineProperty(files, name, {
        enumerable: true,
        get() {
          // Takes the bytes of the content given before away.
          if (last) {
            structuredClone(last, { transfer: [last] });
            assert.strictEqual(last.byteLength, 0);
          }
          last = content;
          return content;
        },
      });
    }
    assert.deepStrictEqual(
      tokens(lindera.loadDictionaryFromBytes(files)),
      expected,
    );
  });

  it("names a file that is missing", () => {
    for (const missing of DICTIONARY_FILES) {
      const files = contents();
      delete files[missing];
      assert.throws(() => lindera.loadDictionaryFromBytes(files), {
        code: "GenericFailure",
        message: new RegExp(
          `^Failed to load dictionary from bytes: .*no ${missing.replace(".", "\\.")}\\)$`,
        ),
      });
    }
  });

  it("does not take a file an object inherits", () => {
    const { "dict.trie": trie, ...files } = contents();
    const inheriting = Object.assign(
      Object.create({ "dict.trie": trie }),
      files,
    );
    assert.throws(
      () => lindera.loadDictionaryFromBytes(inheriting),
      /no dict\.trie/,
    );
  });

  it("names the format version of a dictionary it cannot read", () => {
    const files = contents();
    const metadata = JSON.parse(files["metadata.json"]);
    const current = metadata.format_version;
    files["metadata.json"] = Buffer.from(
      JSON.stringify({ ...metadata, format_version: current - 1 }),
    );
    assert.throws(() => lindera.loadDictionaryFromBytes(files), {
      code: "GenericFailure",
      message: new RegExp(
        `^Failed to load dictionary from bytes: .*has format version ${current - 1}, but .* reads format version ${current}`,
      ),
    });
  });

  it("names a file whose content is cut", () => {
    const files = contents();
    files["dict.trie"] = files["dict.trie"].subarray(0, 3);
    assert.throws(() => lindera.loadDictionaryFromBytes(files), {
      code: "GenericFailure",
      message: /^Failed to load dictionary from bytes: .*dict\.trie/,
    });
  });

  it("names the file of a content that is not bytes", () => {
    const wrong = {
      string: "bytes",
      number: 1,
      boolean: true,
      null: null,
      undefined,
      function: () => new Uint8Array(1),
      object: [1, 2],
    };
    const objects = [
      new Uint16Array(2),
      new Uint8ClampedArray(2),
      new DataView(new ArrayBuffer(2)),
      new SharedArrayBuffer(2),
      new Blob(["bytes"]),
      Promise.resolve(new Uint8Array(1)),
    ];
    const cases = [
      ...Object.entries(wrong),
      ...objects.map((value) => ["object", value]),
    ];
    for (const [found, content] of cases) {
      assert.throws(
        () =>
          lindera.loadDictionaryFromBytes({
            ...contents(),
            "dict.trie": content,
          }),
        {
          code: "InvalidArg",
          message: `files["dict.trie"] must be a Uint8Array or an ArrayBuffer, got ${found}`,
        },
      );
    }
  });

  it("throws the exception of a getter", () => {
    const files = {
      get "metadata.json"() {
        throw new RangeError("the exception of the program");
      },
    };
    assert.throws(() => lindera.loadDictionaryFromBytes(files), {
      name: "RangeError",
      message: "the exception of the program",
    });
  });

  it("refuses files that are not an object with the files", () => {
    const expected =
      "files must be an object with the content of each file by its name";
    const notObjects = {
      string: small,
      number: 1,
      boolean: true,
      null: null,
      undefined,
      function: () => contents(),
    };
    for (const [found, files] of Object.entries(notObjects)) {
      assert.throws(() => lindera.loadDictionaryFromBytes(files), {
        code: "ObjectExpected",
        message: `${expected}, got ${found}`,
      });
    }
    assert.throws(() => lindera.loadDictionaryFromBytes(), {
      code: "ObjectExpected",
      message: `${expected}, got undefined`,
    });

    // A `Map` and a `Promise` have no properties, whatever is in them.
    for (const files of [
      {},
      [],
      new Map(Object.entries(contents())),
      Promise.resolve(contents()),
    ]) {
      assert.throws(() => lindera.loadDictionaryFromBytes(files), {
        code: "InvalidArg",
        message: `${expected}, got an object without properties`,
      });
    }

    // The content of one file: its elements are not read as files.
    for (const files of [Buffer.from("bytes"), new Uint8Array(1 << 25)]) {
      assert.throws(() => lindera.loadDictionaryFromBytes(files), {
        code: "InvalidArg",
        message: `${expected}, got a typed array`,
      });
    }
  });

  it("refuses a content whose buffer is detached", () => {
    for (const name of DICTIONARY_FILES) {
      for (const view of [
        (buffer) => buffer,
        (buffer) => new Uint8Array(buffer),
      ]) {
        const buffers = contents(arrayBuffer);
        const files = { ...buffers, [name]: view(buffers[name]) };
        structuredClone(buffers[name], { transfer: [buffers[name]] });
        assert.throws(() => lindera.loadDictionaryFromBytes(files), {
          code: "InvalidArg",
          message: `files["${name}"] must be a Uint8Array or an ArrayBuffer, got one that is detached`,
        });
      }
    }
  });

  describe(
    "tells V8 how much memory a dictionary takes",
    { skip: !hasTestHooks && "built without the test-hooks feature" },
    () => {
      const COUNT = 100;
      const load = () => lindera.loadDictionaryFromBytes(contents());
      const builder = () => new lindera.TokenizerBuilder();
      // What keeps a dictionary in memory, with the part of it that V8 has to
      // know of while the objects are there.
      const KEEPERS = {
        "a Dictionary": [load, 1],
        "a Tokenizer": [() => new lindera.Tokenizer(load()), 1],
        "a TokenizerBuilder": [() => builder().setDictionary(load()), 1],
        "a Tokenizer of a builder": [
          () => builder().setDictionary(load()).build(),
          1,
        ],
        "all of them, which share it": [
          () => {
            const dictionary = load();
            const made = builder().setDictionary(dictionary);
            return [
              dictionary,
              made,
              made.build(),
              new lindera.Tokenizer(dictionary),
            ];
          },
          1,
        ],
        "a builder that was given another one": [
          () => builder().setDictionary(load()).setDictionary(load()),
          1,
        ],
        "a builder that was given a path after it": [
          () => builder().setDictionary(load()).setDictionary(small),
          0,
        ],
      };

      let gc;
      let size;

      before(() => {
        v8.setFlagsFromString("--expose-gc");
        gc = vm.runInNewContext("gc");
        size = Object.values(contents()).reduce((sum, c) => sum + c.length, 0);
      });

      // Returns what V8 knows of, once what was collected is freed, which
      // Node.js does in a later turn of the event loop.
      async function external() {
        for (let i = 0; i < 5; i++) {
          gc();
          await new Promise((resolve) => setImmediate(resolve));
        }
        return lindera.__externalMemoryForTest();
      }

      for (const [name, [keep, part]] of Object.entries(KEEPERS)) {
        it(`while there is ${name}`, async () => {
          const start = await external();
          let kept = Array.from({ length: COUNT }, keep);
          const held = (await external()) - start;
          assert.strictEqual(kept.length, COUNT);
          kept = null;
          const left = (await external()) - start;

          // What Node.js itself holds changes a little in the meantime.
          const close = (size * COUNT) / 10;
          assert.ok(Math.abs(held - size * COUNT * part) < close, `${held}`);
          assert.ok(Math.abs(left) < close, `left: ${left}`);
        });
      }

      it("until the builder that alone keeps it is given another one", async () => {
        const start = await external();
        const builders = Array.from({ length: COUNT }, () =>
          builder().setDictionary(load()),
        );
        // Each Dictionary is collected, and only its builder is left.
        const held = (await external()) - start;
        for (const kept of builders) {
          kept.setDictionary(small);
        }
        const left = (await external()) - start;
        assert.strictEqual(builders.length, COUNT);

        const close = (size * COUNT) / 10;
        assert.ok(Math.abs(held - size * COUNT) < close, `held: ${held}`);
        assert.ok(Math.abs(left) < close, `left: ${left}`);
      });
    },
  );
});

describe(
  "the functions that load a user dictionary from bytes",
  { skip: !hasEmbeddedIpadic && "embedded://ipadic not available" },
  () => {
    let directory;
    let dictionary;

    before(() => {
      directory = fs.mkdtempSync(path.join(os.tmpdir(), "lindera-userdic-"));
      dictionary = lindera.loadDictionary("embedded://ipadic");
    });

    after(() => fs.rmSync(directory, { recursive: true, force: true }));

    // Writes `content` to a file of the directory and returns its path.
    function file(name, content) {
      const written = path.join(directory, name);
      fs.writeFileSync(written, content);
      return written;
    }

    // Checks that `load` gives the user dictionary `expected` from each type
    // of content with the bytes of `content`.
    function check(load, content, expected) {
      const want = tokens(dictionary, USER_TEXT, expected);
      assert.strictEqual(want[0].surface, "東京スカイツリー");
      // Seven bytes into its buffer, where no structure can be read in place.
      const part = new Uint8Array(content.length + 7);
      part.set(content, 7);
      for (const bytes of [
        content,
        arrayBuffer(content),
        new Uint8Array(content),
        part.subarray(7),
      ]) {
        assert.deepStrictEqual(
          tokens(dictionary, USER_TEXT, load(bytes)),
          want,
        );
      }
    }

    it("without one, the word is not one token", () => {
      assert.notStrictEqual(
        tokens(dictionary, USER_TEXT)[0].surface,
        "東京スカイツリー",
      );
    });

    it("loadUserDictionaryFromBytesFor loads a CSV", () => {
      check(
        (csv) => lindera.loadUserDictionaryFromBytesFor(csv, dictionary),
        Buffer.from(SIMPLE_CSV),
        lindera.loadUserDictionaryFor(file("for.csv", SIMPLE_CSV), dictionary),
      );
    });

    it("loadUserDictionaryFromBytes loads a CSV", () => {
      const metadata = dictionary.metadata();
      check(
        (csv) => lindera.loadUserDictionaryFromBytes(csv, metadata),
        Buffer.from(SIMPLE_CSV),
        lindera.loadUserDictionary(file("metadata.csv", SIMPLE_CSV), metadata),
      );
    });

    it("loadUserDictionaryFromBytes uses the metadata it is given", () => {
      const metadata = dictionary.metadata();
      metadata.defaultWordCost = 32767;
      // At the highest cost, the word is not taken.
      const loaded = lindera.loadUserDictionaryFromBytes(
        Buffer.from(SIMPLE_CSV),
        metadata,
      );
      assert.deepStrictEqual(
        tokens(dictionary, USER_TEXT, loaded),
        tokens(dictionary, USER_TEXT),
      );
    });

    it("loadUserDictionaryBinFromBytes loads a .bin", () => {
      const bin = path.join(directory, "built.bin");
      lindera.buildUserDictionaryFor(
        file("built.csv", SIMPLE_CSV),
        bin,
        dictionary,
      );
      check(
        lindera.loadUserDictionaryBinFromBytes,
        fs.readFileSync(bin),
        lindera.loadUserDictionaryFor(bin, dictionary),
      );
    });

    it("only the one for a dictionary checks the context IDs", () => {
      const csv = Buffer.from(OUT_OF_RANGE_CSV);
      assert.throws(
        () => lindera.loadUserDictionaryFromBytesFor(csv, dictionary),
        {
          code: "GenericFailure",
          message:
            /^Failed to load user dictionary from bytes: .*line 2 \(surface: '東京スカイツリー'\): left context id 60000 is out of range/,
        },
      );
      const loaded = lindera.loadUserDictionaryFromBytes(
        csv,
        dictionary.metadata(),
      );
      assert.throws(
        () => new lindera.Tokenizer(dictionary, null, loaded),
        /60000/,
      );
    });

    it("a content that is no user dictionary is an error", () => {
      const error = {
        code: "GenericFailure",
        message: /^Failed to load user dictionary from bytes: /,
      };
      const rows = Buffer.from("東京,1288\n");
      assert.throws(
        () => lindera.loadUserDictionaryFromBytesFor(rows, dictionary),
        error,
      );
      assert.throws(
        () => lindera.loadUserDictionaryFromBytes(rows, dictionary.metadata()),
        error,
      );
      for (const bytes of [Buffer.from("no .bin"), new Uint8Array(0)]) {
        assert.throws(
          () => lindera.loadUserDictionaryBinFromBytes(bytes),
          error,
        );
      }
    });

    it("an argument that is not bytes is an error", () => {
      const loads = {
        csv: [
          (csv) => lindera.loadUserDictionaryFromBytesFor(csv, dictionary),
          (csv) =>
            lindera.loadUserDictionaryFromBytes(csv, dictionary.metadata()),
        ],
        bytes: [(bytes) => lindera.loadUserDictionaryBinFromBytes(bytes)],
      };
      for (const [name, functions] of Object.entries(loads)) {
        for (const load of functions) {
          const detached = arrayBuffer(Buffer.from(SIMPLE_CSV));
          structuredClone(detached, { transfer: [detached] });
          for (const [found, value] of [
            ["string", SIMPLE_CSV],
            ["undefined", undefined],
            ["object", [1, 2]],
            ["one that is detached", detached],
          ]) {
            assert.throws(() => load(value), {
              code: "InvalidArg",
              message: `${name} must be a Uint8Array or an ArrayBuffer, got ${found}`,
            });
          }
        }
      }
    });
  },
);

describe("examples/embed", () => {
  // The real executable needs a tool of its own to be made: see
  // dictionary_management.md in the documentation.
  it("tokenizes with the dictionary of its assets", () => {
    const directory = fs.mkdtempSync(path.join(os.tmpdir(), "lindera-embed-"));
    try {
      const config = JSON.parse(
        fs.readFileSync(path.join(EXAMPLE, "sea-config.json"), "utf8"),
      );
      fs.copyFileSync(
        path.join(EXAMPLE, config.main),
        path.join(directory, config.main),
      );
      fs.cpSync(small, path.join(directory, "lindera-ipadic"), {
        recursive: true,
      });
      // The addon these tests run with, whatever its platform is.
      config.assets["lindera.node"] = Object.keys(require.cache).find((file) =>
        file.endsWith(".node"),
      );
      fs.writeFileSync(
        path.join(directory, "sea-config.json"),
        JSON.stringify(config),
      );
      const temporary = path.join(directory, "tmp");
      fs.mkdirSync(temporary);

      const run = spawnSync(
        process.execPath,
        [
          "--require",
          path.join(__dirname, "sea_stand_in.js"),
          config.main,
          TEXT,
        ],
        {
          cwd: directory,
          encoding: "utf8",
          env: {
            ...process.env,
            TMPDIR: temporary,
            TEMP: temporary,
            TMP: temporary,
          },
        },
      );

      const lines = tokens(lindera.loadDictionary(small)).map(
        (token) => `${token.surface}\t${token.details.join(",")}\n`,
      );
      assert.strictEqual(run.stderr, "");
      assert.strictEqual(run.stdout, `${lines.join("")}EOS\n`);
      assert.strictEqual(run.status, 0);
      if (process.platform !== "win32") {
        // Nothing is left of the addon it wrote.
        assert.deepStrictEqual(fs.readdirSync(temporary), []);
      }
    } finally {
      fs.rmSync(directory, { recursive: true, force: true });
    }
  });
});
