/**
 * OPFS (Origin Private File System) helper utilities for Lindera WASM.
 *
 * Provides functions to download, store, load, and manage Lindera dictionaries
 * using the browser's Origin Private File System for persistent caching.
 *
 * @module opfs
 */

/**
 * Dictionary file names that make up a built Lindera dictionary (the same
 * since dictionary format version 2: the system automaton is dict.trie +
 * dict.valsidx).
 */
const DICTIONARY_FILES = [
  "metadata.json",
  "dict.trie",
  "dict.valsidx",
  "dict.vals",
  "dict.wordsidx",
  "dict.words",
  "matrix.mtx",
  "char_def.bin",
  "unk.bin",
];

/** Base directory path within OPFS for storing dictionaries. */
const OPFS_BASE_PATH = ["lindera", "dictionaries"];

/**
 * Gets a nested directory handle within OPFS.
 *
 * @param {string[]} pathSegments - Array of directory names forming the path.
 * @param {FileSystemGetDirectoryOptions} [options] - `{ create: true }` to
 *   create the directories that are not there.
 * @returns {Promise<FileSystemDirectoryHandle>} The directory handle.
 */
async function getDirectoryHandle(pathSegments, options) {
  let dir = await navigator.storage.getDirectory();
  for (const segment of pathSegments) {
    dir = await dir.getDirectoryHandle(segment, options);
  }
  return dir;
}

/**
 * Calls a function while no other call, of this tab or of another one, changes
 * the dictionary.
 *
 * Every browser that `downloadDictionary()` works in has Web Locks. Without
 * them, the function is called at once.
 *
 * @template T
 * @param {string} name - The dictionary name (e.g., "ipadic").
 * @param {LockMode} mode - "exclusive" to change the dictionary, "shared" to
 *   look for it or to read it.
 * @param {() => Promise<T>} callback - The function.
 * @returns {Promise<T>} What the function returns.
 */
async function withLock(name, mode, callback) {
  if (!navigator.locks) return callback();
  const lock = [...OPFS_BASE_PATH, name].join("/");
  return navigator.locks.request(lock, { mode }, callback);
}

/**
 * Finds what a dictionary lacks: the files that are not there, and those that
 * are empty but should not be.
 *
 * Only a dictionary in which no word can be found has empty files. Its
 * `dict.vals` is empty, and `dict.valsidx`, the index of it, has a single
 * number of 4 bytes. If its lexicon had no rows at all, `dict.wordsidx` and
 * `dict.words` are empty too.
 *
 * @param {(fileName: string) => number|undefined} size - Gives the size of a
 *   file, or undefined if it is not there.
 * @returns {string[]} The names of the files.
 */
function findLacking(size) {
  const empty = [];
  if (size("dict.valsidx") === 4 && size("dict.vals") === 0) {
    empty.push("dict.vals");
    if (size("dict.wordsidx") === 0 && size("dict.words") === 0) {
      empty.push("dict.wordsidx", "dict.words");
    }
  }
  return DICTIONARY_FILES.filter((f) => !size(f) && !empty.includes(f));
}

/**
 * Finds the files of a dictionary in OPFS. Needs the lock of the dictionary.
 *
 * A file is empty until its content gets there, all at once. So when the
 * storing of a dictionary was cut off, a file is missing or empty.
 *
 * @param {string} name - The dictionary name (e.g., "ipadic").
 * @returns {Promise<Map<string, File>|undefined>} The files by their names, or
 *   undefined if the dictionary is not there with all of them.
 * @throws {DOMException} If a file is there but cannot be read.
 */
async function findFiles(name) {
  let dir;
  try {
    dir = await getDirectoryHandle([...OPFS_BASE_PATH, name]);
  } catch {
    return undefined;
  }

  const files = new Map();
  try {
    for (const fileName of DICTIONARY_FILES) {
      const fileHandle = await dir.getFileHandle(fileName);
      files.set(fileName, await fileHandle.getFile());
    }
  } catch (error) {
    if (error.name === "NotFoundError") return undefined;
    throw error;
  }
  const lacking = findLacking((fileName) => files.get(fileName).size);
  return lacking.length === 0 ? files : undefined;
}

/**
 * Stores the files of a dictionary in OPFS, in place of the dictionary that
 * has the name so far. Needs the lock of the dictionary.
 *
 * @param {string} name - The dictionary name (e.g., "ipadic").
 * @param {Map<string, Uint8Array>} files - The content of each file by its name.
 * @returns {Promise<void>}
 */
async function storeFiles(name, files) {
  // The old files go first, so that they are never taken for new ones.
  try {
    await removeFiles(name);
  } catch (error) {
    if (error.name !== "NotFoundError") throw error;
  }

  try {
    const dir = await getDirectoryHandle([...OPFS_BASE_PATH, name], {
      create: true,
    });
    for (const [fileName, data] of files) {
      const fileHandle = await dir.getFileHandle(fileName, { create: true });
      const writable = await fileHandle.createWritable();
      await writable.write(data);
      await writable.close();
    }
  } catch (error) {
    // This frees the storage. If it fails, a file is still missing or empty.
    await removeFiles(name).catch(() => {});
    throw error;
  }
}

/**
 * Removes the directory of a dictionary from OPFS. Needs the lock of the
 * dictionary.
 *
 * @param {string} name - The dictionary name (e.g., "ipadic").
 * @returns {Promise<void>}
 */
async function removeFiles(name) {
  const dir = await getDirectoryHandle(OPFS_BASE_PATH);
  await dir.removeEntry(name, { recursive: true });
}

/**
 * Extracts entries from a zip archive using DecompressionStream.
 *
 * This implementation parses the zip central directory and decompresses
 * entries using the Web Streams API (DecompressionStream), avoiding
 * external library dependencies.
 *
 * @param {ArrayBuffer} zipBuffer - The zip file contents.
 * @returns {Promise<Map<string, Uint8Array>>} Map of filename to file contents.
 */
async function extractZip(zipBuffer) {
  const view = new DataView(zipBuffer);
  const bytes = new Uint8Array(zipBuffer);
  const entries = new Map();

  // Find End of Central Directory record (search from end)
  let eocdOffset = -1;
  for (let i = bytes.length - 22; i >= 0; i--) {
    if (view.getUint32(i, true) === 0x06054b50) {
      eocdOffset = i;
      break;
    }
  }
  if (eocdOffset === -1) {
    throw new Error("Invalid zip file: End of Central Directory not found");
  }

  const cdOffset = view.getUint32(eocdOffset + 16, true);
  const cdEntries = view.getUint16(eocdOffset + 10, true);

  // Parse Central Directory entries
  let offset = cdOffset;
  for (let i = 0; i < cdEntries; i++) {
    if (view.getUint32(offset, true) !== 0x02014b50) {
      throw new Error(
        "Invalid zip file: bad Central Directory entry signature",
      );
    }

    const compressionMethod = view.getUint16(offset + 10, true);
    const compressedSize = view.getUint32(offset + 20, true);
    const uncompressedSize = view.getUint32(offset + 24, true);
    const fileNameLength = view.getUint16(offset + 28, true);
    const extraFieldLength = view.getUint16(offset + 30, true);
    const commentLength = view.getUint16(offset + 32, true);
    const localHeaderOffset = view.getUint32(offset + 42, true);

    const fileName = new TextDecoder().decode(
      bytes.subarray(offset + 46, offset + 46 + fileNameLength),
    );

    // Skip directories
    if (!fileName.endsWith("/")) {
      // Read from local file header to get actual data offset
      const localFileNameLength = view.getUint16(localHeaderOffset + 26, true);
      const localExtraLength = view.getUint16(localHeaderOffset + 28, true);
      const dataOffset =
        localHeaderOffset + 30 + localFileNameLength + localExtraLength;

      const compressedData = bytes.subarray(
        dataOffset,
        dataOffset + compressedSize,
      );

      let fileData;
      if (compressionMethod === 0) {
        // Stored (no compression)
        fileData = compressedData;
      } else if (compressionMethod === 8) {
        // Deflate - use DecompressionStream
        const ds = new DecompressionStream("deflate-raw");
        const writer = ds.writable.getWriter();
        const reader = ds.readable.getReader();

        // Write compressed data and close
        writer.write(compressedData).then(() => writer.close());

        // Read all decompressed chunks
        const chunks = [];
        let totalLength = 0;
        while (true) {
          const { done, value } = await reader.read();
          if (done) break;
          chunks.push(value);
          totalLength += value.length;
        }

        // Concatenate chunks
        fileData = new Uint8Array(totalLength);
        let pos = 0;
        for (const chunk of chunks) {
          fileData.set(chunk, pos);
          pos += chunk.length;
        }

        // Verify decompressed size
        if (fileData.length !== uncompressedSize) {
          throw new Error(
            `Size mismatch for ${fileName}: expected ${uncompressedSize}, got ${fileData.length}`,
          );
        }
      } else {
        throw new Error(
          `Unsupported compression method ${compressionMethod} for ${fileName}`,
        );
      }

      entries.set(fileName, fileData);
    }

    // Move to next Central Directory entry
    offset += 46 + fileNameLength + extraFieldLength + commentLength;
  }

  return entries;
}

/**
 * Downloads a dictionary archive, extracts it, and stores the files in OPFS.
 *
 * The archive should be a zip file containing the 9 dictionary files
 * (metadata.json, dict.trie, dict.valsidx, dict.vals, dict.wordsidx, dict.words,
 * matrix.mtx, char_def.bin, unk.bin), optionally nested in a subdirectory.
 *
 * A dictionary that is stored under the name is removed just before the files
 * are stored. Until all of them are stored, `hasDictionary()` of another tab
 * waits. When the storing fails or is cut off, there is no dictionary under the
 * name, and it can be downloaded again.
 *
 * @param {string} url - URL of the dictionary zip archive.
 * @param {string} name - Name to store the dictionary under (e.g., "ipadic").
 * @param {object} [options] - Optional settings.
 * @param {function} [options.onProgress] - Progress callback receiving
 *   `{ phase: string, loaded?: number, total?: number }`.
 * @param {RequestInit} [options.fetchInit] - Additional options passed to `fetch()`.
 * @returns {Promise<void>}
 * @throws {Error} If download fails, archive is invalid, or required files are missing.
 */
export async function downloadDictionary(url, name, options = {}) {
  const { onProgress, fetchInit = {} } = options;

  // Download
  if (onProgress) onProgress({ phase: "downloading" });
  const response = await fetch(url, fetchInit);
  if (!response.ok) {
    throw new Error(`Failed to download dictionary: HTTP ${response.status}`);
  }

  const contentLength = response.headers.get("content-length");
  const total = contentLength ? parseInt(contentLength, 10) : undefined;

  // Read response body with progress tracking
  let zipBuffer;
  if (onProgress && response.body) {
    const reader = response.body.getReader();
    const chunks = [];
    let loaded = 0;

    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      chunks.push(value);
      loaded += value.length;
      onProgress({ phase: "downloading", loaded, total });
    }

    zipBuffer = new Uint8Array(loaded);
    let pos = 0;
    for (const chunk of chunks) {
      zipBuffer.set(chunk, pos);
      pos += chunk.length;
    }
    zipBuffer = zipBuffer.buffer;
  } else {
    zipBuffer = await response.arrayBuffer();
  }

  // Extract
  if (onProgress) onProgress({ phase: "extracting" });
  const entries = await extractZip(zipBuffer);

  // Find dictionary files (may be nested in a subdirectory)
  const fileMap = new Map();
  for (const [path, data] of entries) {
    const baseName = path.split("/").pop();
    if (DICTIONARY_FILES.includes(baseName)) {
      fileMap.set(baseName, data);
    }
  }

  // Verify all required files are present, with their content
  const lacking = findLacking((fileName) => fileMap.get(fileName)?.length);
  if (lacking.length > 0) {
    throw new Error(
      `Missing or empty dictionary files in archive: ${lacking.join(", ")}`,
    );
  }

  // Store in OPFS
  if (onProgress) onProgress({ phase: "storing" });
  await withLock(name, "exclusive", () => storeFiles(name, fileMap));

  if (onProgress) onProgress({ phase: "complete" });
}

/**
 * Loads dictionary files from OPFS as an object of Uint8Arrays.
 *
 * The returned object has the content of each file by its name, which is what
 * `loadDictionaryFromBytes()` takes. It has the same arrays under the keys
 * that it had up to v7.5.0 too, such as `dictTrie`. Those are deprecated and
 * will be removed in v8.0.0.
 *
 * @param {string} name - The dictionary name (e.g., "ipadic").
 * @returns {Promise<DictionaryFiles>} Object containing the dictionary file data.
 * @throws {Error} If the dictionary is not found in OPFS with all its files.
 */
export async function loadDictionaryFiles(name) {
  const files = {};
  await withLock(name, "shared", async () => {
    const stored = await findFiles(name);
    if (!stored) {
      throw new Error(
        `Dictionary "${name}" not found in OPFS. Call downloadDictionary() first.`,
      );
    }
    for (const [fileName, file] of stored) {
      files[fileName] = new Uint8Array(await file.arrayBuffer());
    }
  });
  return {
    ...files,
    // The keys up to v7.5.0, which go in v8.0.0 (#1492).
    metadata: files["metadata.json"],
    dictTrie: files["dict.trie"],
    dictValsIdx: files["dict.valsidx"],
    dictVals: files["dict.vals"],
    dictWordsIdx: files["dict.wordsidx"],
    dictWords: files["dict.words"],
    matrixMtx: files["matrix.mtx"],
    charDef: files["char_def.bin"],
    unk: files["unk.bin"],
  };
}

/**
 * Removes a dictionary from OPFS, and what is left of one whose download was
 * cut off.
 *
 * @param {string} name - The dictionary name to remove.
 * @returns {Promise<void>}
 * @throws {Error} If the dictionary is not found.
 */
export async function removeDictionary(name) {
  await withLock(name, "exclusive", () => removeFiles(name));
}

/**
 * Lists all dictionaries stored in OPFS, those that `hasDictionary()` finds.
 *
 * @returns {Promise<string[]>} Array of dictionary names.
 */
export async function listDictionaries() {
  try {
    const dir = await getDirectoryHandle(OPFS_BASE_PATH);
    const names = [];
    for await (const [name, handle] of dir.entries()) {
      if (handle.kind === "directory" && (await hasDictionary(name))) {
        names.push(name);
      }
    }
    return names;
  } catch {
    // Base directory doesn't exist yet - no dictionaries stored
    return [];
  }
}

/**
 * Checks if a dictionary exists in OPFS with all its files.
 *
 * While another tab stores the dictionary, it waits until that is done.
 *
 * @param {string} name - The dictionary name to check.
 * @returns {Promise<boolean>} True if the dictionary exists. False if its
 *   download was cut off.
 */
export async function hasDictionary(name) {
  try {
    const files = await withLock(name, "shared", () => findFiles(name));
    return files !== undefined;
  } catch {
    // The page may not use the storage of the site, or a file cannot be read.
    return false;
  }
}
