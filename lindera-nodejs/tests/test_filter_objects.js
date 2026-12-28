// The filters as objects of their own (lindera/lindera#1701).
//
// The cases are the ones every binding runs, written from the results of the
// tokenizer of Rust: lindera-binding/tests/filter_cases.json.
const assert = require("node:assert");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const { describe, it } = require("node:test");
const { Worker } = require("node:worker_threads");

const {
  CharacterFilter,
  Mode,
  TokenFilter,
  Tokenizer,
  TokenizerBuilder,
  loadDictionary,
  loadUserDictionaryFor,
} = require("../index.js");

const ROOT = path.join(__dirname, "..", "..");
const SHARED = JSON.parse(
  fs
    .readFileSync(
      path.join(ROOT, "lindera-binding", "tests", "filter_cases.json"),
      "utf8",
    )
    .replaceAll("$ROOT", ROOT.replaceAll("\\", "/")),
);
const MODEL = path.join(
  ROOT,
  "resources",
  "dependency",
  "test_model_ipadic.bin",
);
const TEXT = "彼は本を読んだ。";

// The dictionaries the build has, by their URI.
const DICTIONARIES = new Map();
for (const uri of ["embedded://ipadic", "embedded://ko-dic"]) {
  try {
    DICTIONARIES.set(uri, loadDictionary(uri));
  } catch {
    // A build without it.
  }
}
const IPADIC = DICTIONARIES.get("embedded://ipadic");
const skipped = (uri) => !DICTIONARIES.has(uri) && `${uri} not available`;
const withIpadic = { skip: skipped("embedded://ipadic") };

// The filter `japanese_dependency` and its feature, as in
// test_dependency.js.
const withDependency = {
  skip: (() => {
    if (withIpadic.skip) {
      return withIpadic.skip;
    }
    try {
      new TokenFilter("japanese_dependency", { model: MODEL });
    } catch (error) {
      if (String(error).includes("the feature `dependency`")) {
        return "built without the dependency feature";
      }
      throw error;
    }
    return false;
  })(),
};

// The tokens of a case, as this binding gives them. The offsets in UTF-16
// are for Java and C#.
function expected(testCase) {
  return testCase.tokens.map((token) => {
    const made = {
      surface: token.surface,
      byteStart: token.byte_start,
      byteEnd: token.byte_end,
      position: token.position,
      positionLength: token.position_length,
      wordId: token.word_id,
      isUnknown: token.is_unknown,
      details: token.details,
    };
    if (token.dependency !== null) {
      made.dependency = token.dependency;
    }
    return made;
  });
}

const usesDependency = (testCase) =>
  testCase.token_filters.some((filter) => filter.kind.includes("dependency"));

// A test of every shared case, skipped where the build cannot run it.
function eachCase(run) {
  for (const testCase of SHARED.cases) {
    const skip =
      skipped(testCase.dictionary) ||
      (usesDependency(testCase) && withDependency.skip);
    it(testCase.name, { skip }, () => {
      const dictionary = DICTIONARIES.get(testCase.dictionary);
      const user = testCase.user_dictionary;
      run(
        testCase,
        dictionary,
        user && loadUserDictionaryFor(user, dictionary),
      );
    });
  }
}

const surfaces = (tokens) => tokens.map((token) => token.surface);

describe("The shared cases of the filters", () => {
  it("are all there", () => {
    // A file without cases would let every test below pass.
    const kinds = SHARED.cases.flatMap((testCase) =>
      testCase.token_filters.map((filter) => filter.kind),
    );
    assert.ok(SHARED.cases.length >= 40);
    assert.ok(kinds.includes("japanese_compound_word"));
    assert.ok(kinds.includes("korean_decompound"));
    assert.ok(SHARED.cases.some((one) => one.character_filters.length > 0));
  });

  describe("applied by hand", () => {
    eachCase((testCase, dictionary, userDictionary) => {
      let text = testCase.text;
      const applied = [];
      for (const { kind, args } of testCase.character_filters) {
        const filtered = new CharacterFilter(kind, args).apply(text);
        applied.unshift(filtered);
        text = filtered.text;
      }
      assert.strictEqual(text, testCase.filtered_text);

      const tokenizer = new Tokenizer(
        dictionary,
        Mode.fromStr(testCase.mode),
        userDictionary,
      );
      let tokens = tokenizer.tokenize(text);
      for (const { kind, args } of testCase.token_filters) {
        const before = structuredClone(tokens);
        const filtered = new TokenFilter(kind, args).apply(tokens, dictionary);
        // The tokens given stay as they are.
        assert.deepStrictEqual(tokens, before);
        tokens = filtered;
      }

      for (const token of tokens) {
        for (const { correctStartOffset, correctEndOffset } of applied) {
          token.byteStart = correctStartOffset(token.byteStart);
          token.byteEnd = correctEndOffset(token.byteEnd);
        }
      }
      assert.deepStrictEqual(tokens, expected(testCase));
    });
  });

  describe("as objects in a tokenizer", () => {
    eachCase((testCase, dictionary, userDictionary) => {
      const builder = new TokenizerBuilder()
        .setDictionary(dictionary)
        .setMode(Mode.fromStr(testCase.mode));
      if (userDictionary) {
        builder.setUserDictionary(userDictionary);
      }
      for (const { kind, args } of testCase.character_filters) {
        builder.appendCharacterFilter(new CharacterFilter(kind, args));
      }
      for (const { kind, args } of testCase.token_filters) {
        builder.appendTokenFilter(new TokenFilter(kind, args));
      }
      assert.deepStrictEqual(
        builder.build().tokenize(testCase.text),
        expected(testCase),
      );
    });
  });

  describe("by name in a tokenizer", () => {
    eachCase((testCase) => {
      const builder = new TokenizerBuilder()
        .setDictionary(testCase.dictionary)
        .setMode(Mode.fromStr(testCase.mode));
      if (testCase.user_dictionary) {
        builder.setUserDictionary(testCase.user_dictionary);
      }
      for (const { kind, args } of testCase.character_filters) {
        builder.appendCharacterFilter(kind, args);
      }
      for (const { kind, args } of testCase.token_filters) {
        builder.appendTokenFilter(kind, args);
      }
      assert.deepStrictEqual(
        builder.build().tokenize(testCase.text),
        expected(testCase),
      );
    });
  });
});

describe("The shared cases of the filters in a configuration", () => {
  eachCase((testCase) => {
    const { dictionary, mode, user_dictionary } = testCase;
    const { character_filters, token_filters } = testCase;
    const segmenter = { dictionary, mode };
    if (user_dictionary) {
      segmenter.user_dictionary = user_dictionary;
    }
    const builder = TokenizerBuilder.fromConfig({
      segmenter,
      character_filters,
      token_filters,
    });
    assert.deepStrictEqual(
      builder.build().tokenize(testCase.text),
      expected(testCase),
    );
  });
});

describe("Making a filter", () => {
  for (const refused of SHARED.refused) {
    it(`fails for ${refused.kind} ${JSON.stringify(refused.args)}`, () => {
      const make = {
        character_filter: CharacterFilter,
        token_filter: TokenFilter,
      }[refused.filter];
      assert.throws(() => new make(refused.kind, refused.args), {
        message: refused.message,
      });
    });
  }

  it("fails for a file the filter cannot read", withDependency, () => {
    assert.throws(
      () => new TokenFilter("japanese_dependency", { model: "/no/such.model" }),
      /cannot read the dependency model/,
    );
  });

  it("fails for arguments that JSON does not have", () => {
    for (const make of [CharacterFilter, TokenFilter]) {
      assert.throws(
        () => new make("mapping", { mapping: () => 1 }),
        /JS functions cannot be represented/,
      );
      const loop = {};
      loop.mapping = loop;
      assert.throws(() => new make("mapping", loop), {
        code: "InvalidArg",
        message: /nested more than 128 levels deep/,
      });
    }
  });

  it("takes no arguments in three ways", withIpadic, () => {
    const tokens = [{ surface: "ABC", byteStart: 0, byteEnd: 3, position: 0 }];
    for (const lowercase of [
      new TokenFilter("lowercase"),
      new TokenFilter("lowercase", null),
      new TokenFilter("lowercase", {}),
    ]) {
      assert.deepStrictEqual(surfaces(lowercase.apply(tokens, IPADIC)), [
        "abc",
      ]);
    }
  });
});

describe("A filtered text", () => {
  const nfkc = new CharacterFilter("unicode_normalize", { kind: "nfkc" });

  it("corrects offsets", () => {
    const filtered = nfkc.apply("㍿の本");
    assert.strictEqual(filtered.text, "株式会社の本");
    // The replacement of 12 bytes, の, 本, and offsets past the end.
    for (const [offset, corrected] of [
      [0, 0],
      [12, 3],
      [15, 6],
      [18, 9],
      [19, 9],
      [1000, 9],
      [4294967295, 9],
    ]) {
      assert.strictEqual(filtered.correctStartOffset(offset), corrected);
      assert.strictEqual(filtered.correctEndOffset(offset), corrected);
    }
  });

  it("has deleted text before a start and after an end", () => {
    const args = { pattern: "</?b>", replacement: "" };
    const filtered = new CharacterFilter("regex", args).apply("<b>東京</b>都");
    assert.strictEqual(filtered.text, "東京都");
    // The start and the end of the text, and the end of 東京, the start of 都.
    for (const [offset, start, end] of [
      [0, 3, 0],
      [6, 13, 9],
      [9, 16, 16],
    ]) {
      assert.strictEqual(filtered.correctStartOffset(offset), start);
      assert.strictEqual(filtered.correctEndOffset(offset), end);
    }
  });

  it("corrects nothing where the filter changed nothing", () => {
    for (const text of ["の本", ""]) {
      const { text: same, ...corrections } = nfkc.apply(text);
      const length = Buffer.byteLength(text);
      assert.strictEqual(same, text);
      for (const correct of Object.values(corrections)) {
        for (let offset = 0; offset <= length; offset += 1) {
          assert.strictEqual(correct(offset), offset);
        }
        assert.strictEqual(correct(length + 1), length);
      }
    }
  });

  it("refuses what is not an offset", () => {
    const { correctStartOffset, correctEndOffset } = nfkc.apply("㍿");
    for (const correct of [correctStartOffset, correctEndOffset]) {
      for (const offset of [-1, 1.5, NaN, 4294967296]) {
        assert.throws(() => correct(offset), {
          code: "InvalidArg",
          message: /^offset must be an integer between 0 and 4294967295/,
        });
      }
      for (const offset of ["1", null, undefined]) {
        assert.throws(() => correct(offset), { code: "NumberExpected" });
      }
    }
  });

  // An instance of a class would keep its native memory until the event loop
  // runs (scripts/benchmarks/memcheck_nodejs.mjs measures it).
  it("is a plain object with a table of its own", () => {
    const first = nfkc.apply("㍿の本");
    const second = nfkc.apply("の㍿");
    assert.strictEqual(Object.getPrototypeOf(first), Object.prototype);
    const functions = ["correctStartOffset", "correctEndOffset"];
    assert.deepStrictEqual(Object.keys(first), ["text", ...functions]);
    for (const name of functions) {
      assert.strictEqual(first[name].name, `bound ${name}`);
      assert.strictEqual(first[name](15), 6);
      assert.strictEqual(second[name](15), 6);
      assert.strictEqual(first[name](3), 1);
      assert.strictEqual(second[name](3), 3);
    }
  });

  it("refuses a text that is not a string", () => {
    for (const text of [1, null, undefined, {}]) {
      assert.throws(() => nfkc.apply(text), { code: "StringExpected" });
    }
  });
});

describe("Tokens of a program", withIpadic, () => {
  // Leaves every token as it is.
  const keep = new TokenFilter("length", { min: 0 });
  const token = { surface: "東京", byteStart: 3, byteEnd: 9, position: 1 };
  const dependency = {
    sentence: 0,
    bunsetsu: 1,
    head: null,
    role: "head_function",
    score: 0.5,
  };

  it("have defaults for the fields left out", () => {
    const made = {
      surface: "東京",
      byteStart: 3,
      byteEnd: 9,
      position: 1,
      positionLength: 1,
      wordId: 0,
      isUnknown: false,
      details: [],
    };
    const [filtered] = keep.apply([token], IPADIC);
    assert.deepStrictEqual(filtered, made);
    assert.deepStrictEqual(Object.keys(filtered), Object.keys(made));
    const undefinedFields = {
      ...token,
      positionLength: undefined,
      wordId: undefined,
      isUnknown: undefined,
      details: undefined,
      dependency: undefined,
    };
    assert.deepStrictEqual(keep.apply([undefinedFields], IPADIC), [made]);
  });

  it("keep every field", () => {
    const tokens = [
      {
        ...token,
        positionLength: 2,
        wordId: 4294967295,
        isUnknown: true,
        details: ["名詞", "", "固有名詞"],
        dependency,
      },
      { ...token, dependency: { ...dependency, head: 4, score: -1.25 } },
      // A string longer than the room it is first read into, and one whose
      // last character does not fit there.
      { ...token, surface: "あ".repeat(5000), details: ["𠮷".repeat(32)] },
      { ...token, surface: "", details: ["a".repeat(127), "a".repeat(128)] },
    ];
    const defaults = {
      positionLength: 1,
      wordId: 0,
      isUnknown: false,
      details: [],
    };
    assert.deepStrictEqual(
      keep.apply(tokens, IPADIC),
      tokens.map((one) => ({ ...defaults, ...one })),
    );
    // Strings of every length around the room.
    const lengths = Array.from({ length: 140 }, (_, length) => ({
      ...token,
      surface: "a".repeat(length),
      details: ["é", "猫", "𠮷"].map((ch) => "a".repeat(length) + ch),
    }));
    assert.deepStrictEqual(
      keep.apply(lengths, IPADIC),
      lengths.map((one) => ({ ...defaults, ...one })),
    );
  });

  it("name the field that is wrong", () => {
    const wrong = [
      [{ surface: undefined }, "surface must be a string, got undefined"],
      [{ surface: 1 }, "surface must be a string, got number"],
      [{ byteStart: undefined }, "byteStart must be a number, got undefined"],
      [
        { byteStart: -1 },
        "byteStart must be an integer between 0 and 4294967295, got -1",
      ],
      [{ byteEnd: "9" }, "byteEnd must be a number, got string"],
      [{ position: null }, "position must be a number, got null"],
      [
        { positionLength: 1.5 },
        "positionLength must be an integer between 0 and 4294967295, got 1.5",
      ],
      [{ positionLength: null }, "positionLength must be a number, got null"],
      [
        { wordId: 4294967296 },
        "wordId must be an integer between 0 and 4294967295, got 4294967296",
      ],
      [{ isUnknown: 0 }, "isUnknown must be a boolean, got number"],
      [{ details: "名詞" }, "details must be an array, got string"],
      [{ details: null }, "details must be an array, got null"],
      [{ details: ["名詞", 1] }, "details[1] must be a string, got number"],
      [{ dependency: null }, "dependency must be an object, got null"],
      [
        { dependency: { ...dependency, sentence: undefined } },
        "dependency.sentence must be a number, got undefined",
      ],
      [
        { dependency: { ...dependency, bunsetsu: -1 } },
        "dependency.bunsetsu must be an integer between 0 and 4294967295, got -1",
      ],
      [
        { dependency: { ...dependency, head: undefined } },
        "dependency.head must be a number or null, got undefined",
      ],
      [
        { dependency: { ...dependency, role: "tail" } },
        'dependency.role must be "head", "function", "head_function" or "other", got "tail"',
      ],
      [
        { dependency: { ...dependency, role: undefined } },
        "dependency.role must be a string, got undefined",
      ],
      [
        { dependency: { ...dependency, score: "1" } },
        "dependency.score must be a number, got string",
      ],
    ];
    const found = wrong.map(([fields]) => {
      try {
        keep.apply([token, { ...token, ...fields }], IPADIC);
        return "accepted";
      } catch (error) {
        return `${error.code}: ${error.message}`;
      }
    });
    // The code is the type expected, as for every argument, or `InvalidArg`
    // for a value of the right type.
    const code = (message) =>
      ({
        "a string": "StringExpected",
        "a number": "NumberExpected",
        "a boolean": "BooleanExpected",
        "an array": "ArrayExpected",
        "an object": "ObjectExpected",
      })[/ must be (an? [a-z]+)( or null)?, got/.exec(message)?.[1]] ??
      "InvalidArg";
    assert.deepStrictEqual(
      found,
      wrong.map(([, message]) => `${code(message)}: tokens[1].${message}`),
    );
    assert.strictEqual(
      found.filter((message) => message.startsWith("InvalidArg")).length,
      5,
    );
  });

  it("are an array of objects", () => {
    for (const [tokens, code, message] of [
      [["A"], "ObjectExpected", "tokens[0] must be an object, got string"],
      [
        [token, null],
        "ObjectExpected",
        "tokens[1] must be an object, got null",
      ],
      [
        new Array(2),
        "ObjectExpected",
        "tokens[0] must be an object, got undefined",
      ],
      ["A", "ArrayExpected", "tokens must be an array, got string"],
      [token, "ArrayExpected", "tokens must be an array, got object"],
      [undefined, "ArrayExpected", "tokens must be an array, got undefined"],
    ]) {
      assert.throws(() => keep.apply(tokens, IPADIC), { code, message });
    }
    assert.throws(() => keep.apply([], "embedded://ipadic"));
    assert.throws(() => keep.apply([]));
  });

  it("are refused where they cannot be", () => {
    const last = { ...token, surface: "B", byteStart: 2, byteEnd: 1 };
    assert.throws(() => keep.apply([token, last], IPADIC), {
      message: 'token 1 ("B") ends at 1, before its start at 2',
    });
    assert.throws(
      () => keep.apply([{ ...token, positionLength: 0 }], IPADIC),
      /^Error: token 0 \("東京"\) has the position length 0$/,
    );
    // The filter stays usable.
    assert.deepStrictEqual(surfaces(keep.apply([token], IPADIC)), ["東京"]);
    assert.deepStrictEqual(keep.apply([], IPADIC), []);
  });

  it("throw what a getter throws", () => {
    const thrown = new RangeError("no surface");
    const broken = {
      get surface() {
        throw thrown;
      },
    };
    assert.throws(
      () => keep.apply([token, broken], IPADIC),
      (error) => error === thrown,
    );
  });

  it("are filtered as those of the tokenizer", withDependency, () => {
    const depend = new TokenFilter("japanese_dependency", { model: MODEL });
    const pairs = new TokenFilter("japanese_dependency_pair", {
      form: "word_particle",
    });
    const tokens = depend.apply(new Tokenizer(IPADIC).tokenize(TEXT), IPADIC);
    assert.ok(tokens.every((one) => one.dependency !== undefined));
    const made = JSON.parse(JSON.stringify(tokens));
    const filtered = pairs.apply(tokens, IPADIC);
    assert.notDeepStrictEqual(filtered, tokens);
    assert.ok(filtered.length > 0);
    assert.deepStrictEqual(pairs.apply(made, IPADIC), filtered);
  });
});

describe("The builder", withIpadic, () => {
  const lowercase = new TokenFilter("lowercase");
  const mapping = new CharacterFilter("mapping", { mapping: { a: "b" } });

  it("takes a name or an object, and nothing else", () => {
    const builder = new TokenizerBuilder();
    const withArgs =
      "args cannot be given with a filter object, which has its own";
    for (const [method, args, message] of [
      [
        "appendCharacterFilter",
        [lowercase],
        "kind must be a string or a CharacterFilter, got object",
      ],
      [
        "appendCharacterFilter",
        [1],
        "kind must be a string or a CharacterFilter, got number",
      ],
      ["appendCharacterFilter", [mapping, {}], withArgs],
      [
        "appendTokenFilter",
        [mapping],
        "kind must be a string or a TokenFilter, got object",
      ],
      [
        "appendTokenFilter",
        [null],
        "kind must be a string or a TokenFilter, got null",
      ],
      ["appendTokenFilter", [lowercase, {}], withArgs],
      [
        "setDictionary",
        [1],
        "path must be a string or a Dictionary, got number",
      ],
      [
        "setUserDictionary",
        [IPADIC],
        "uri must be a string or a UserDictionary, got object",
      ],
    ]) {
      // The code of an argument that only takes a string, as before the
      // objects.
      const code = message === withArgs ? "InvalidArg" : "StringExpected";
      assert.throws(() => builder[method](...args), { code, message });
    }
    // None of them was appended.
    const tokens = builder
      .setDictionary(IPADIC)
      .appendCharacterFilter(mapping, null)
      .appendTokenFilter("uppercase", undefined)
      .build()
      .tokenize("a");
    assert.deepStrictEqual(surfaces(tokens), ["B"]);
  });

  it("returns itself", () => {
    const builder = new TokenizerBuilder();
    assert.strictEqual(builder.setDictionary(IPADIC), builder);
    assert.strictEqual(builder.appendCharacterFilter(mapping), builder);
    assert.strictEqual(builder.appendTokenFilter(lowercase), builder);
  });

  it("runs objects and names in the order they were appended", () => {
    const map = (from, to) => ["mapping", { mapping: { [from]: to } }];
    const tokenizer = new TokenizerBuilder()
      .setDictionary(IPADIC)
      .appendCharacterFilter(...map("a", "b"))
      .appendCharacterFilter(new CharacterFilter(...map("b", "c")))
      .appendCharacterFilter(...map("c", "d"))
      .appendTokenFilter(new TokenFilter(...map("d", "e")))
      .appendTokenFilter(...map("e", "f"))
      .appendTokenFilter(new TokenFilter(...map("f", "g")))
      .build();
    assert.deepStrictEqual(surfaces(tokenizer.tokenize("a")), ["g"]);
  });

  it("shares a filter with another builder", () => {
    const normalize = new CharacterFilter("unicode_normalize", {
      kind: "nfkc",
    });
    const baseForm = new TokenFilter("japanese_base_form");
    const results = [1, 2].map(() =>
      new TokenizerBuilder()
        .setDictionary(IPADIC)
        .appendCharacterFilter(normalize)
        .appendTokenFilter(baseForm)
        .build()
        .tokenize("㍿の本を読んだ。"),
    );
    assert.deepStrictEqual(results[0], results[1]);
    assert.ok(surfaces(results[0]).includes("読む"));
    // Both still work alone.
    assert.strictEqual(normalize.apply("㍿").text, "株式会社");
    assert.deepStrictEqual(baseForm.apply([], IPADIC), []);
  });

  it("is loaded from a file on the class", () => {
    const directory = fs.mkdtempSync(path.join(os.tmpdir(), "lindera-"));
    try {
      const config = path.join(directory, "lindera.yml");
      fs.writeFileSync(
        config,
        'segmenter:\n  mode: "normal"\n  dictionary: "embedded://ipadic"\n' +
          'token_filters:\n  - kind: "uppercase"\n',
      );
      // On an instance too, as before: it returns a new builder.
      const instance = new TokenizerBuilder();
      for (const builder of [
        TokenizerBuilder.fromFile(config),
        instance.fromFile(config),
      ]) {
        assert.ok(builder instanceof TokenizerBuilder);
        assert.notStrictEqual(builder, instance);
        // A filter appended to it runs after those of the file.
        const tokens = builder
          .appendTokenFilter(
            new TokenFilter("mapping", { mapping: { A: "X" } }),
          )
          .build()
          .tokenize("a");
        assert.deepStrictEqual(surfaces(tokens), ["X"]);
      }
      const missing = path.join(directory, "missing.yml");
      assert.throws(() => TokenizerBuilder.fromFile(missing));
    } finally {
      fs.rmSync(directory, { recursive: true });
    }
  });
});

describe("Filters in a worker", withIpadic, () => {
  it("work, and end with it", async () => {
    const script = `
      const { parentPort, workerData } = require("node:worker_threads");
      const lindera = require(workerData);
      const filters = Array.from({ length: 50 }, () =>
        new lindera.CharacterFilter("unicode_normalize", { kind: "nfkc" }));
      const lowercase = new lindera.TokenFilter("lowercase");
      const dictionary = lindera.loadDictionary("embedded://ipadic");
      const results = filters.map((filter) => filter.apply("㍿ＡＢ"));
      const tokens = new lindera.Tokenizer(dictionary)
        .tokenize(results[0].text);
      const filtered = lowercase.apply(tokens, dictionary);
      parentPort.postMessage([
        results.map((result) => result.correctEndOffset(12)),
        filtered[filtered.length - 1].surface,
      ]);
    `;
    const workers = Array.from({ length: 4 }, () => {
      const worker = new Worker(script, {
        eval: true,
        workerData: path.join(__dirname, "..", "index.js"),
      });
      return new Promise((resolve, reject) => {
        let message;
        worker.on("message", (value) => {
          message = value;
        });
        worker.on("error", reject);
        worker.on("exit", (code) => resolve([code, message]));
      });
    });
    for (const [code, message] of await Promise.all(workers)) {
      assert.strictEqual(code, 0);
      assert.deepStrictEqual(message, [new Array(50).fill(3), "ab"]);
    }
  });
});
