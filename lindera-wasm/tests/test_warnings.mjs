// The warnings of the module that wasm-pack builds (lindera/lindera#1728).
//
// `src/warning.rs` sends them to the console in a function that runs when the
// module is loaded. The Rust tests run without that function: the runner of
// wasm-bindgen leaves it out. So this test loads the module as a program does.
// `make types-check-lindera-wasm` builds the module and runs it.
import assert from "node:assert";
import { it } from "node:test";

import { TokenizerBuilder } from "../pkg-node/lindera_wasm.js";

it("writes a mistake in a configuration on the console, once", (t) => {
  const warn = t.mock.method(console, "warn", () => {});
  for (let i = 0; i < 2; i++) {
    TokenizerBuilder.fromConfig({ token_filter: [{ kind: "uppercase" }] });
  }
  assert.deepStrictEqual(
    warn.mock.calls.map((call) => call.arguments),
    [
      [
        "Warning: unknown key `token_filter` in the tokenizer configuration, which takes `segmenter`, `character_filters` and `token_filters`; it is ignored, and will be an error in v8.0.0",
      ],
    ],
  );
});
