#!/usr/bin/env node
// Memory-regression check for lindera-wasm (see #930).
//
// Same workload and assertion as memcheck_nodejs.mjs, against a
// `wasm-pack build --target nodejs` artifact so the check runs in a plain
// Node process rather than a browser; and a second workload that keeps one
// long surface of each call, which must not keep the strings of all the
// tokens of the call alive (#1586); and one before them that applies the
// filters as objects (#1704). Exits non-zero on regression.
//
// Must be run with --expose-gc, and on macOS with MallocLargeCache=0 in the
// environment (see memcheck_common.mjs); it needs a nodejs-target build first.
// `make memcheck-lindera-wasm` does all three:
//   cd lindera-wasm && wasm-pack build --target nodejs --features embed-ipadic --out-dir pkg-node
//   MallocLargeCache=0 node --expose-gc scripts/benchmarks/memcheck_wasm.mjs
//
// Environment:
//   MEMCHECK_WASM_PKG_DIR  package directory to load (default: lindera-wasm/pkg-node)
//   MEMCHECK_ITER          measured iterations (default 24)
//   MEMCHECK_WARMUP        warmup iterations (default 4)
//   MEMCHECK_CHARS         size of the generated input text (default 100000)
//   MEMCHECK_LONG_CHARS    size of the text with long tokens (default 3 x MEMCHECK_CHARS)
//   MEMCHECK_LINES         texts filtered in each iteration (default 5000)

import { createRequire } from "node:module";
import path from "node:path";
import { fileURLToPath } from "node:url";

import { measureRssGrowth, reportVerdict } from "./memcheck_common.mjs";

const here = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.join(here, "..", "..");
const pkgDir =
  process.env.MEMCHECK_WASM_PKG_DIR ??
  path.join(repoRoot, "lindera-wasm", "pkg-node");

const require = createRequire(import.meta.url);
const lindera = require(pkgDir);

const ITERATIONS = Number(process.env.MEMCHECK_ITER ?? "24");
const WARMUP = Number(process.env.MEMCHECK_WARMUP ?? "4");
const CHARS = Number(process.env.MEMCHECK_CHARS ?? "100000");

const SENTENCE = "関西国際空港限定トートバッグを買った。";
const TEXT = SENTENCE.repeat(Math.ceil(CHARS / SENTENCE.length)).slice(
  0,
  CHARS,
);

const builder = new lindera.TokenizerBuilder();
builder.setMode(lindera.Mode.normal());
builder.setDictionary("embedded://ipadic");
const tokenizer = builder.build();

// The filters as objects (#1704): a filtered text is a plain object, whose
// table of offsets is of the JS heap too. An iteration applies the character
// filter to many short texts, as a loop over the lines of a file does. It runs
// before the other two: they make the memory of WebAssembly grow, which never
// shrinks, and what leaked afterwards would fill the room they left without
// growing RSS. A line has about 500 bytes, so that leaking the text alone makes
// the first half grow by about 30 MB, past the trend floor of reportVerdict
// (16 MB).
const LINE = `㍿リンデラの本。${SENTENCE.repeat(8)}`;
const LINES = Number(process.env.MEMCHECK_LINES ?? "5000");
const dictionary = lindera.loadDictionary("embedded://ipadic");
const normalize = new lindera.CharacterFilter("unicode_normalize", {
  kind: "nfkc",
});
const lowercase = new lindera.TokenFilter("lowercase");
const filtered = normalize.apply(LINE);
if (filtered.correctEndOffset(12) !== 3) {
  console.error("FAIL: the filter changed nothing; nothing was measured");
  process.exit(1);
}
const lineTokens = tokenizer.tokenize(filtered.text);
const filtersPassed = reportVerdict({
  label: "wasm-filters",
  growth: measureRssGrowth({
    tokenizeOnce: () => {
      for (let i = 0; i < LINES; i += 1) {
        normalize.apply(LINE);
      }
      for (let i = 0; i < LINES / 50; i += 1) {
        lowercase.apply(lineTokens, dictionary);
      }
    },
    iterations: ITERATIONS,
    warmup: WARMUP,
  }),
  tolerance: 0.5,
  ceilingBytes: 512 * 1024 * 1024,
});

// Sanity check: the loop below must actually produce tokens, otherwise the
// measurement would pass trivially.
const probe = tokenizer.tokenize(TEXT);
if (!Array.isArray(probe) || probe.length === 0) {
  console.error("FAIL: tokenize returned no tokens; nothing was measured");
  process.exit(1);
}
console.log(`wasm\ttokens-per-call\t${probe.length}`);

const growth = measureRssGrowth({
  tokenizeOnce: () => {
    tokenizer.tokenize(TEXT);
  },
  iterations: ITERATIONS,
  warmup: WARMUP,
});

const passed = reportVerdict({
  label: "wasm",
  growth,
  tolerance: 0.5,
  ceilingBytes: 512 * 1024 * 1024,
});

// Long strings (#1586): the token objects are made in JS from one string of
// all the strings of the tokens of a text, cut with `substring`, which V8
// makes a sliced string from 13 UTF-16 units on, keeping the whole string
// alive. So the long strings cross as strings of their own. Keeping one long
// surface of each call must not keep the strings of every call's tokens.
// Three times the text of the first workload: each kept surface would keep
// about 1 MB of strings a 100,000 characters, and the first half has to grow
// past the trend floor of reportVerdict (16 MB) for the trend to be judged.
const LONG_CHARS = Number(process.env.MEMCHECK_LONG_CHARS ?? String(CHARS * 3));
const LONG_WORD = "ヌ".repeat(16);
const LONG_SENTENCE = `${SENTENCE}${LONG_WORD}。`;
const LONG_TEXT = LONG_SENTENCE.repeat(
  Math.ceil(LONG_CHARS / LONG_SENTENCE.length),
).slice(0, LONG_CHARS);
const longSurface = (tokens) =>
  tokens.find((token) => token.surface.length >= 13)?.surface;
if (longSurface(tokenizer.tokenize(LONG_TEXT)) === undefined) {
  console.error(
    "FAIL: no surface of 13 UTF-16 units or more; nothing was measured",
  );
  process.exit(1);
}
const kept = [];
const longGrowth = measureRssGrowth({
  tokenizeOnce: () => {
    kept.push(longSurface(tokenizer.tokenize(LONG_TEXT)));
  },
  iterations: ITERATIONS,
  warmup: WARMUP,
});
const longPassed = reportVerdict({
  label: "wasm-long-surfaces-kept",
  growth: longGrowth,
  tolerance: 0.5,
  ceilingBytes: 512 * 1024 * 1024,
  cause:
    "A long surface the caller keeps keeps the strings of all the tokens of its call: " +
    "a long string was cut from the joined string with substring (#1586).",
});

process.exit(passed && longPassed && filtersPassed ? 0 : 1);
