// The training of a dependency model (lindera/lindera#1544): trainChunker
// and trainParser, on the training data of the tests of the bindings.
const assert = require("node:assert");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const { describe, it } = require("node:test");

const lindera = require("../index.js");

const TRAINING = path.join(
  __dirname,
  "..",
  "..",
  "resources",
  "dependency",
  "training",
  "train.lattice",
);
const TEXT = "彼は本を読んだ。";

// Calls `body` with a new directory, which is removed afterwards.
function withDirectory(body) {
  const directory = fs.mkdtempSync(path.join(os.tmpdir(), "lindera-test-"));
  try {
    return body(directory);
  } finally {
    fs.rmSync(directory, { recursive: true, force: true });
  }
}

// Trains a chunker and then a parser into one model file in `directory`,
// and returns its bytes.
function train(directory, parserOptions = {}) {
  const chunker = path.join(directory, "chunker.bin");
  const model = path.join(directory, "model.bin");
  lindera.trainChunker({ input: TRAINING, output: chunker, threads: 1 });
  lindera.trainParser({
    input: TRAINING,
    output: model,
    chunker,
    ...parserOptions,
  });
  return fs.readFileSync(model);
}

describe(
  "Training a dependency model",
  {
    skip:
      typeof lindera.trainChunker !== "function" &&
      "train feature not available",
  },
  () => {
    it("trains a model the token filter reads", () => {
      withDirectory((directory) => {
        train(directory);
        const tokenizer = new lindera.TokenizerBuilder()
          .setDictionary("embedded://ipadic")
          .appendTokenFilter("japanese_dependency", {
            model: path.join(directory, "model.bin"),
          })
          .build();
        const tokens = tokenizer.tokenize(TEXT);
        assert.ok(tokens.length > 0);
        for (const token of tokens) {
          assert.ok(token.dependency, token.surface);
        }
      });
    });

    it("gives the same model for the same settings", () => {
      const settings = { algorithm: "pa", cost: 0.002, iterations: 3, seed: 7 };
      const first = withDirectory((directory) => train(directory, settings));
      const second = withDirectory((directory) => train(directory, settings));
      assert.deepStrictEqual(first, second);
    });

    it("gives another model for another setting", () => {
      const first = withDirectory((directory) => train(directory));
      const second = withDirectory((directory) =>
        train(directory, {
          minCount: 2,
          pairThreshold: 0,
          quantization: "f32",
        }),
      );
      assert.notDeepStrictEqual(first, second);
    });

    it("rejects a setting before reading any file", () => {
      const missing = "/nonexistent/issue1544";
      const cases = [
        [
          () =>
            lindera.trainChunker({
              input: missing,
              output: missing,
              dictionary: "jumandic",
            }),
          "there is no schema for the dictionary jumandic; there are schemas for ipadic, unidic, unidic-cwj, unidic-csj",
        ],
        [
          () =>
            lindera.trainChunker({
              input: missing,
              output: missing,
              maxIterations: 0,
            }),
          "maxIterations must be an integer between 1 and 18446744073709551615, got 0",
        ],
        [
          () =>
            lindera.trainChunker({
              input: missing,
              output: missing,
              lambda: -1,
            }),
          "lambda must be a finite number >= 0, got -1",
        ],
        [
          () =>
            lindera.trainParser({
              input: missing,
              output: missing,
              pairThreshold: -1,
            }),
          "pairThreshold must be a finite number >= 0, got -1",
        ],
        [
          () =>
            lindera.trainParser({ input: missing, output: missing, bits: 31 }),
          "bits must be an integer from 1 to 30, got 31",
        ],
        [
          () =>
            lindera.trainParser({
              input: missing,
              output: missing,
              algorithm: "sgd",
            }),
          "algorithm must be 'dcd' or 'pa', got 'sgd'",
        ],
      ];
      for (const [call, message] of cases) {
        assert.throws(call, (error) => {
          assert.strictEqual(error.code, "InvalidArg", message);
          assert.strictEqual(error.message, message);
          return true;
        });
      }
    });

    it("fails with a GenericFailure error on a missing input", () => {
      withDirectory((directory) => {
        const missing = path.join(directory, "missing.lattice");
        assert.throws(
          () =>
            lindera.trainChunker({
              input: missing,
              output: path.join(directory, "model.bin"),
            }),
          (error) => {
            assert.strictEqual(error.code, "GenericFailure");
            assert.ok(
              error.message.startsWith(`cannot open ${missing}: `),
              error.message,
            );
            return true;
          },
        );
      });
    });

    it("rejects the model file of a parser as a chunker", () => {
      withDirectory((directory) => {
        const parserOnly = path.join(directory, "parser.bin");
        lindera.trainParser({ input: TRAINING, output: parserOnly });
        assert.throws(
          () =>
            lindera.trainParser({
              input: TRAINING,
              output: path.join(directory, "model.bin"),
              chunker: parserOnly,
            }),
          (error) => {
            assert.strictEqual(error.code, "InvalidArg");
            assert.strictEqual(
              error.message,
              `${parserOnly}: the model has no chunker`,
            );
            return true;
          },
        );
      });
    });
  },
);
