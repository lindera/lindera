// TokenizerBuilder.fromConfig (lindera/lindera#1721). That a configuration with
// filters gives the tokens of the shared cases is in test_filter_objects.js.
const assert = require("node:assert");
const { spawnSync } = require("node:child_process");
const path = require("node:path");
const { afterEach, beforeEach, describe, it } = require("node:test");

const {
  TokenFilter,
  TokenizerBuilder,
  loadDictionary,
} = require("../index.js");

const VARIABLES = ["LINDERA_CONFIG_FILE", "LINDERA_CONFIG_PATH"];
const WITH_A_FILTER = path.join(
  __dirname,
  "..",
  "..",
  "lindera-analysis",
  "tests",
  "fixtures",
  "uppercase-config.yaml",
);

let dictionary;
try {
  dictionary = loadDictionary("embedded://ipadic");
} catch {
  // A build without it.
}
const withIpadic = { skip: !dictionary && "embedded IPADIC not available" };

// The surfaces of a text that the filter of the file changes.
const surfaces = (builder) =>
  builder.setDictionary(dictionary).build().tokenizeSurfaces("a");

describe("TokenizerBuilder.fromConfig", withIpadic, () => {
  // The variables of the shell that runs the tests do not reach them.
  let variables;
  beforeEach(() => {
    variables = VARIABLES.map((name) => [name, process.env[name]]);
    for (const name of VARIABLES) {
      delete process.env[name];
    }
  });
  afterEach(() => {
    for (const [name, value] of variables) {
      if (value === undefined) {
        delete process.env[name];
      } else {
        process.env[name] = value;
      }
    }
  });

  for (const variable of VARIABLES) {
    it(`does not read the file of ${variable}`, () => {
      assert.deepStrictEqual(surfaces(new TokenizerBuilder()), ["a"]);
      process.env[variable] = WITH_A_FILTER;
      assert.deepStrictEqual(surfaces(new TokenizerBuilder()), ["A"]);
      assert.deepStrictEqual(surfaces(TokenizerBuilder.fromConfig({})), ["a"]);
    });
  }

  it("does not fail for a file that is not there", () => {
    process.env.LINDERA_CONFIG_FILE = "/no/such/lindera.yml";
    assert.throws(() => new TokenizerBuilder(), /no\/such\/lindera\.yml/);
    assert.deepStrictEqual(surfaces(TokenizerBuilder.fromConfig({})), ["a"]);
  });

  it("makes a builder with settings of its own", () => {
    const config = {
      segmenter: { dictionary: "/no/such/dictionary" },
      token_filters: [{ kind: "uppercase" }],
    };
    const builder = TokenizerBuilder.fromConfig(config);
    config.token_filters.length = 0;
    // A filter appended to it runs after those of the configuration.
    builder.appendTokenFilter(
      new TokenFilter("mapping", { mapping: { A: "X" } }),
    );
    assert.deepStrictEqual(surfaces(builder), ["X"]);
  });

  for (const [config, found] of [
    [null, "null"],
    [[], "a list"],
    ["lindera.yml", "a string"],
    [1, "a number"],
    [true, "a boolean"],
  ]) {
    it(`refuses ${JSON.stringify(config)}`, () => {
      assert.throws(() => TokenizerBuilder.fromConfig(config), {
        message: `the tokenizer configuration must be a mapping, got ${found}`,
      });
    });
    if (config !== null) {
      it(`refuses the segmenter ${JSON.stringify(config)}`, () => {
        assert.throws(
          () => TokenizerBuilder.fromConfig({ segmenter: config }),
          {
            message: `\`segmenter\` of the tokenizer configuration must be a mapping, got ${found}`,
          },
        );
      });
    }
  }

  it("refuses no configuration", () => {
    assert.throws(() => TokenizerBuilder.fromConfig());
    assert.throws(() => TokenizerBuilder.fromConfig(undefined));
  });

  it("leaves an invalid setting to build", () => {
    const builder = TokenizerBuilder.fromConfig({
      token_filters: [{ kind: "no_such" }],
    });
    assert.throws(() => surfaces(builder));
  });
});

describe("a mistake in a configuration", () => {
  // In a process of its own: a warning is written once per process (#1728).
  it("is on the standard error, once", () => {
    const script = `
      const { TokenFilter, TokenizerBuilder } = require(${JSON.stringify(require.resolve("../index.js"))});
      for (let i = 0; i < 2; i++) {
        TokenizerBuilder.fromConfig({ token_filter: [] });
        new TokenFilter("length", { minimum: 2 });
      }
    `;
    const child = spawnSync(process.execPath, ["-e", script], {
      encoding: "utf8",
      timeout: 60_000,
    });
    assert.strictEqual(child.status, 0, child.stderr);
    assert.deepStrictEqual(child.stderr.trimEnd().split("\n"), [
      "Warning: unknown key `token_filter` in the tokenizer configuration, which takes `segmenter`, `character_filters` and `token_filters`; it is ignored, and will be an error in v8.0.0",
      "Warning: unknown argument `minimum` of the token filter `length`, which takes `min` and `max`; it is ignored, and will be an error in v8.0.0",
    ]);
  });
});
