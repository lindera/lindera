#!/usr/bin/env node
// Memory-regression check for lindera-nodejs (see #930).
//
// Tokenizes a large text in a tight synchronous loop with no event-loop
// yields — the workload from #922 where class-instance returns accumulated
// native memory — and asserts that RSS growth flattens out instead of
// climbing linearly. Exits non-zero on regression.
//
// Must be run with --expose-gc, and on macOS with MallocLargeCache=0 in the
// environment (see memcheck_common.mjs); `make memcheck-lindera-nodejs` sets
// both:
//   MallocLargeCache=0 node --expose-gc scripts/benchmarks/memcheck_nodejs.mjs
//
// Environment:
//   BENCH_LINDERA_DIR  checkout whose build artifacts to load (default: this repo)
//   MEMCHECK_ITER      measured iterations (default 24)
//   MEMCHECK_WARMUP    warmup iterations (default 4)
//   MEMCHECK_CHARS     size of the generated input text (default 100000)
//   MEMCHECK_LINES     texts filtered in each iteration (default 5000)

import { createRequire } from "node:module";
import path from "node:path";
import { fileURLToPath } from "node:url";

import { measureRssGrowth, reportVerdict } from "./memcheck_common.mjs";

const here = path.dirname(fileURLToPath(import.meta.url));
const linderaDir = process.env.BENCH_LINDERA_DIR ?? path.join(here, "..", "..");
const require = createRequire(import.meta.url);
const lindera = require(path.join(linderaDir, "lindera-nodejs", "index.js"));

const ITERATIONS = Number(process.env.MEMCHECK_ITER ?? "24");
const WARMUP = Number(process.env.MEMCHECK_WARMUP ?? "4");
const CHARS = Number(process.env.MEMCHECK_CHARS ?? "100000");

// Repeat a sentence rather than one long run of the same character, so the
// lattice does real work per call and the token count scales with the input.
const SENTENCE = "関西国際空港限定トートバッグを買った。";
const TEXT = SENTENCE.repeat(Math.ceil(CHARS / SENTENCE.length)).slice(
  0,
  CHARS,
);

const dictionary = lindera.loadDictionary("embedded://ipadic");
const tokenizer = new lindera.Tokenizer(dictionary, lindera.Mode.normal());

// Sanity check: the loop below must actually produce tokens, otherwise the
// measurement would pass trivially.
const probe = tokenizer.tokenize(TEXT);
if (!Array.isArray(probe) || probe.length === 0) {
  console.error("FAIL: tokenize returned no tokens; nothing was measured");
  process.exit(1);
}
console.log(`nodejs\ttokens-per-call\t${probe.length}`);

const growth = measureRssGrowth({
  tokenizeOnce: () => {
    tokenizer.tokenize(TEXT);
  },
  iterations: ITERATIONS,
  warmup: WARMUP,
});

const passed = reportVerdict({
  label: "nodejs",
  growth,
  // Accumulation keeps the ratio near or above 1.0; a fixed binding lands
  // near 0. Half leaves generous headroom for allocator noise.
  tolerance: 0.5,
  ceilingBytes: 512 * 1024 * 1024,
});

// The filters as objects (#1701): a filtered text is a plain object, whose
// table of offsets is of the JS heap too. An iteration applies the character
// filter to many short texts, as a loop over the lines of a file does. As
// instances of a class, the results of one iteration kept about 3 MB, so that
// the first half grew by 40 MB, past the trend floor of reportVerdict (16 MB).
const LINE = `㍿リンデラの本。${SENTENCE}`;
const LINES = Number(process.env.MEMCHECK_LINES ?? "5000");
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
  label: "nodejs-filters",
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

process.exit(passed && filtersPassed ? 0 : 1);
