/**
 * OPFS (Origin Private File System) helper utilities for Lindera WASM.
 *
 * @module opfs
 */

/**
 * The files of a dictionary loaded from OPFS, the content of each by its name.
 *
 * A type and not an interface, which TypeScript would not take for the
 * `Record` that `loadDictionaryFromBytes()` takes.
 */
export type DictionaryFiles = {
  /** The metadata. */
  "metadata.json": Uint8Array;
  /** The char-wise double-array trie. */
  "dict.trie": Uint8Array;
  /** The index of the values of the words. */
  "dict.valsidx": Uint8Array;
  /** The values of the words. */
  "dict.vals": Uint8Array;
  /** The index of the details of the words. */
  "dict.wordsidx": Uint8Array;
  /** The details of the words. */
  "dict.words": Uint8Array;
  /** The connection cost matrix. */
  "matrix.mtx": Uint8Array;
  /** The character definitions. */
  "char_def.bin": Uint8Array;
  /** The dictionary of unknown words. */
  "unk.bin": Uint8Array;
  /** @deprecated Will be removed in v8.0.0. Use `["metadata.json"]`. */
  metadata: Uint8Array;
  /** @deprecated Will be removed in v8.0.0. Use `["dict.trie"]`. */
  dictTrie: Uint8Array;
  /** @deprecated Will be removed in v8.0.0. Use `["dict.valsidx"]`. */
  dictValsIdx: Uint8Array;
  /** @deprecated Will be removed in v8.0.0. Use `["dict.vals"]`. */
  dictVals: Uint8Array;
  /** @deprecated Will be removed in v8.0.0. Use `["dict.wordsidx"]`. */
  dictWordsIdx: Uint8Array;
  /** @deprecated Will be removed in v8.0.0. Use `["dict.words"]`. */
  dictWords: Uint8Array;
  /** @deprecated Will be removed in v8.0.0. Use `["matrix.mtx"]`. */
  matrixMtx: Uint8Array;
  /** @deprecated Will be removed in v8.0.0. Use `["char_def.bin"]`. */
  charDef: Uint8Array;
  /** @deprecated Will be removed in v8.0.0. Use `["unk.bin"]`. */
  unk: Uint8Array;
};

/** Progress information passed to the onProgress callback. */
export interface DownloadProgress {
  /** Current phase of the operation. */
  phase: "downloading" | "extracting" | "storing" | "complete";
  /** Bytes downloaded so far (only during "downloading" phase). */
  loaded?: number;
  /** Total bytes to download, if known (only during "downloading" phase). */
  total?: number;
}

/** Options for downloadDictionary(). */
export interface DownloadDictionaryOptions {
  /** Progress callback. */
  onProgress?: (progress: DownloadProgress) => void;
  /** Additional options passed to `fetch()` (e.g. headers, credentials, signal). */
  fetchInit?: RequestInit;
}

/**
 * Downloads a dictionary archive, extracts it, and stores the files in OPFS.
 *
 * A dictionary that is stored under the name is removed just before the files
 * are stored. When the storing fails or is cut off, there is no dictionary
 * under the name, and it can be downloaded again.
 *
 * @param url - URL of the dictionary zip archive.
 * @param name - Name to store the dictionary under (e.g., "ipadic").
 * @param options - Optional settings.
 */
export function downloadDictionary(
  url: string,
  name: string,
  options?: DownloadDictionaryOptions,
): Promise<void>;

/**
 * Loads dictionary files from OPFS as an object of Uint8Arrays, which
 * `loadDictionaryFromBytes()` takes as it is.
 *
 * @param name - The dictionary name (e.g., "ipadic").
 * @returns Object with the content of each file by its name.
 */
export function loadDictionaryFiles(name: string): Promise<DictionaryFiles>;

/**
 * Removes a dictionary from OPFS, and what is left of one whose download was
 * cut off.
 *
 * @param name - The dictionary name to remove.
 */
export function removeDictionary(name: string): Promise<void>;

/**
 * Lists all dictionaries stored in OPFS, those that `hasDictionary()` finds.
 *
 * @returns Array of dictionary names.
 */
export function listDictionaries(): Promise<string[]>;

/**
 * Checks if a dictionary exists in OPFS with all its files.
 *
 * While another tab stores the dictionary, it waits until that is done.
 *
 * @param name - The dictionary name to check.
 * @returns True if the dictionary exists. False if its download was cut off.
 */
export function hasDictionary(name: string): Promise<boolean>;
