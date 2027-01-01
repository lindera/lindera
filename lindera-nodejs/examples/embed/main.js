// Tokenizes a text with a dictionary that is in the executable.
//
//     ./tokenize [<text>]
//
// This is the main script of a single executable application of Node.js. The
// assets of the executable are the addon of Lindera and the files of a built
// dictionary, which sea-config.json lists.

const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const sea = require("node:sea");

// Loads the addon. The operating system takes one only from a file, so the
// asset is written to a temporary file.
function loadLindera() {
  const directory = fs.mkdtempSync(path.join(os.tmpdir(), "lindera-"));
  const addon = path.join(directory, "lindera.node");
  fs.writeFileSync(addon, new Uint8Array(sea.getRawAsset("lindera.node")));
  const lindera = { exports: {} };
  process.dlopen(lindera, addon);
  try {
    fs.rmSync(directory, { recursive: true });
  } catch {
    // Windows keeps the file of an addon that is loaded.
  }
  return lindera.exports;
}

function main() {
  const text = process.argv[2] ?? "関西国際空港限定トートバッグ";
  const { Tokenizer, loadDictionaryFromBytes } = loadLindera();

  // The dictionary needs no file: it is loaded from the contents of the
  // assets, each by the name of its file.
  const files = {};
  for (const key of sea.getAssetKeys()) {
    if (path.posix.dirname(key) === "lindera-ipadic") {
      files[path.posix.basename(key)] = sea.getRawAsset(key);
    }
  }
  const dictionary = loadDictionaryFromBytes(files);

  // The dictionary is one like any other.
  for (const token of new Tokenizer(dictionary).tokenize(text)) {
    console.log(`${token.surface}\t${token.details.join(",")}`);
  }
  console.log("EOS");
}

main();
