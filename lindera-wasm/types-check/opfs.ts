// The types of the OPFS helpers (`js/opfs.d.ts`) next to those of the module
// (lindera/lindera#1751). They use types of the browser, such as
// `RequestInit`, so `tsconfig.opfs.json` compiles this file on its own, with
// the types of the DOM. It is never executed; only type-checked.

import {
  loadDictionaryFromBytes,
  type Dictionary,
} from "../pkg-node/lindera_wasm.js";
import { loadDictionaryFiles, type DictionaryFiles } from "../js/opfs.js";

export async function checkLoadedFiles(): Promise<Array<Dictionary>> {
  const files: DictionaryFiles = await loadDictionaryFiles("ipadic");
  const trie: Uint8Array = files["dict.trie"];
  // The keys up to v7.5.0.
  const sameTrie: Uint8Array = files.dictTrie;
  void [trie, sameTrie];
  // @ts-expect-error -- there is no such file.
  files["dict.da"];
  // @ts-expect-error -- the files were not awaited.
  loadDictionaryFromBytes(loadDictionaryFiles("ipadic"));
  return [
    loadDictionaryFromBytes(files),
    loadDictionaryFromBytes(await loadDictionaryFiles("ipadic")),
    loadDictionaryFromBytes(
      files.metadata,
      files.dictTrie,
      files.dictValsIdx,
      files.dictVals,
      files.dictWordsIdx,
      files.dictWords,
      files.matrixMtx,
      files.charDef,
      files.unk,
    ),
  ];
}
