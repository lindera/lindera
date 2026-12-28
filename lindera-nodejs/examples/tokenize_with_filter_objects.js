const {
  CharacterFilter,
  TokenFilter,
  Tokenizer,
  TokenizerBuilder,
  loadDictionary,
} = require("../index.js");

function main() {
  const text = "㍿リンデラの本を読んだ。";
  console.log(`text: ${text}`);

  const dictionary = loadDictionary("embedded://ipadic");

  // A filter is an object, which can be used for any number of texts
  const normalize = new CharacterFilter("unicode_normalize", { kind: "nfkc" });
  const baseForm = new TokenFilter("japanese_base_form");
  const stopTags = new TokenFilter("japanese_stop_tags", {
    tags: ["助詞,連体化", "助詞,格助詞,一般", "助動詞", "記号,句点"],
  });

  // Use the filters one by one, around a tokenizer without filters
  const filtered = normalize.apply(text);
  console.log(`filtered text: ${filtered.text}`);

  let tokens = new Tokenizer(dictionary).tokenize(filtered.text);
  tokens = baseForm.apply(tokens, dictionary);
  tokens = stopTags.apply(tokens, dictionary);

  // The offsets of these tokens are those of the filtered text, in bytes
  const original = Buffer.from(text);
  console.log("\none by one:");
  for (const token of tokens) {
    const start = filtered.correctStartOffset(token.byteStart);
    const end = filtered.correctEndOffset(token.byteEnd);
    const range = original.subarray(start, end);
    console.log(`${token.surface}\t${start}-${end}\t${range}`);
  }

  // Put the same filters together in a tokenizer, which corrects the offsets
  const tokenizer = new TokenizerBuilder()
    .setDictionary(dictionary)
    .appendCharacterFilter(normalize)
    .appendTokenFilter(baseForm)
    .appendTokenFilter(stopTags)
    .build();
  console.log("\nin a tokenizer:");
  for (const token of tokenizer.tokenize(text)) {
    const { byteStart, byteEnd } = token;
    const range = original.subarray(byteStart, byteEnd);
    console.log(`${token.surface}\t${byteStart}-${byteEnd}\t${range}`);
  }
}

main();
