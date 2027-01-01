// A stand-in for the assets of a single executable application, for the test
// of examples/embed (test_from_bytes.js): loaded with `node --require`, it
// makes `node:sea` give the assets of sea-config.json from their files. The
// path of each is relative to the working directory, as it is when Node.js
// makes an executable.
const fs = require("node:fs");
const sea = require("node:sea");

const { assets } = JSON.parse(fs.readFileSync("sea-config.json", "utf8"));

sea.getAssetKeys = () => Object.keys(assets);
sea.getRawAsset = (key) => {
  // An `ArrayBuffer`, as that of an asset.
  return new Uint8Array(fs.readFileSync(assets[key])).buffer;
};
