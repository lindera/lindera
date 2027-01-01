// Type-level regression guard for the TypeScript declarations wasm-pack
// generates (`pkg-node/lindera_wasm.d.ts`).
//
// The Rust tests exercise the bindings at run time only, so nothing checked
// how TypeScript callers see the API. #1065 typed the constructor's new
// `space_penalty` parameter with `unchecked_param_type`, which wasm-bindgen
// treats as required, so it also dropped the `?` from `mode` and
// `user_dictionary` and `new Tokenizer(dictionary)` stopped compiling (#1076).
//
// Compiling this file with `tsc --noEmit` (`make types-check-lindera-wasm`)
// fails on such a change. It is never executed; only type-checked.

import {
  CharacterFilter,
  loadDictionary,
  loadDictionaryFromBytes,
  load_dictionary_from_bytes,
  loadUserDictionaryBinFromBytes,
  loadUserDictionaryFromBytes,
  loadUserDictionaryFromBytesFor,
  Mode,
  Tokenizer,
  TokenFilter,
  Penalty,
  TokenizerBuilder,
  type Dictionary,
  type FilteredText,
  type Token,
  type TokenDependency,
  type TokenInit,
  type UserDictionary,
} from "../pkg-node/lindera_wasm.js";

// Every documented form of the constructor: the arguments after the
// dictionary are optional. The user dictionary is taken as a `JsValue`, so
// that it stays usable (#1238), and is typed `UserDictionary` all the same.
export function checkTokenizerConstructorForms(
  dictionary: Dictionary,
  userDictionary: UserDictionary,
): Array<Tokenizer> {
  return [
    new Tokenizer(dictionary),
    new Tokenizer(dictionary, Mode.normal()),
    new Tokenizer(dictionary, Mode.decompose(), null),
    new Tokenizer(dictionary, null),
    new Tokenizer(dictionary, undefined, undefined, false),
    new Tokenizer(dictionary, Mode.normal(), null, {
      rules: [{ pos: ["JKS", "JX"], cost: 6000 }],
    }),
    new Tokenizer(dictionary, null, userDictionary),
    new Tokenizer(dictionary, undefined, userDictionary, false),
    // @ts-expect-error -- a mode is a Mode, not its name (#1218).
    new Tokenizer(dictionary, "normal"),
    // @ts-expect-error -- a user dictionary is a UserDictionary, not a path.
    new Tokenizer(dictionary, null, "user_dict.csv"),
  ];
}

// A `Mode` holds the penalty of decompose mode, as the Rust `Mode` does
// (#1218); `setMode` and its alias take it.
export function checkModeForms(): void {
  const penalty = new Penalty(undefined, 0, undefined, 0);
  const modes: Array<Mode> = [
    Mode.normal(),
    Mode.decompose(),
    Mode.decompose(penalty),
    Mode.decompose(null),
    Mode.decompose(undefined),
    Mode.fromStr("decompose"),
  ];
  const name: string = modes[0].name;
  const modePenalty: Penalty | undefined = modes[1].penalty;
  const kinds: Array<boolean> = [
    modes[0].isNormal(),
    modes[0].isDecompose(),
    modes[0].equals(modes[1]),
  ];
  const text: string = modes[0].toString();
  void [name, modePenalty, kinds, text];

  const builder: TokenizerBuilder = new TokenizerBuilder()
    .setMode(Mode.normal())
    .setMode(Mode.decompose(penalty))
    .set_mode(Mode.decompose());
  // @ts-expect-error -- the penalty is a Penalty.
  Mode.decompose({ kanji_penalty_length_penalty: 0 });
  // @ts-expect-error -- a mode is a Mode, not its name.
  builder.setMode("decompose");
  // @ts-expect-error -- the penalty goes in the Mode.
  builder.setMode(Mode.decompose(), penalty);
  // @ts-expect-error -- the copy function is hidden from TypeScript.
  Mode.__copyOf(Mode.normal());
  void builder;
}

export function checkTokenize(text: string): void {
  const tokenizer: Tokenizer = new Tokenizer(
    loadDictionary("embedded://ipadic"),
  );
  const tokens: Array<unknown> = tokenizer.tokenize(text);
  const surfaces: Array<string> = tokenizer.tokenizeSurfaces(text);
  void [tokens, surfaces];

  // The batch methods (#1402): max_threads and the N-best options are
  // optional.
  const batch: unknown = tokenizer.tokenizeBatch([text, text]);
  const batchThreads: unknown = tokenizer.tokenizeBatch([text], 4);
  const surfacesBatch: unknown = tokenizer.tokenizeSurfacesBatch([text]);
  const nbestBatch: unknown = tokenizer.tokenizeNbestBatch([text], 3);
  const nbestBatchAll: unknown = tokenizer.tokenizeNbestBatch(
    [text],
    3,
    true,
    BigInt(5000),
    2,
  );
  const snakeBatch: unknown = tokenizer.tokenize_batch([text], null);
  void [
    batch,
    batchThreads,
    surfacesBatch,
    nbestBatch,
    nbestBatchAll,
    snakeBatch,
  ];
}

export function checkSpacePenaltyForms(): void {
  const builder: TokenizerBuilder = new TokenizerBuilder()
    .setSpacePenalty(null)
    .setSpacePenalty(undefined)
    .setSpacePenalty(true)
    .setSpacePenalty(false)
    .setSpacePenalty({ rules: [{ pos: ["JKS", "JX"], cost: 6000 }] });
  void builder;
}

// `setSkipWhitespace` and its alias type their argument with
// `unchecked_param_type`: a boolean, `null` or `undefined`, and required.
export function checkSkipWhitespaceForms(): void {
  const builder: TokenizerBuilder = new TokenizerBuilder()
    .setSkipWhitespace(true)
    .setSkipWhitespace(false)
    .setSkipWhitespace(null)
    .setSkipWhitespace(undefined)
    .set_skip_whitespace(false)
    .set_skip_whitespace(null);
  // @ts-expect-error -- the argument is required.
  builder.setSkipWhitespace();
  // @ts-expect-error -- the argument is required.
  builder.set_skip_whitespace();
  void builder;
}

// `setBreakCharacters` and its alias type their argument the same way: a
// string, `null` or `undefined`, and required.
export function checkBreakCharactersForms(): void {
  const builder: TokenizerBuilder = new TokenizerBuilder()
    .setBreakCharacters("・")
    .setBreakCharacters("")
    .setBreakCharacters(null)
    .setBreakCharacters(undefined)
    .set_break_characters("・")
    .set_break_characters(null);
  // @ts-expect-error -- the argument is required.
  builder.setBreakCharacters();
  // @ts-expect-error -- not a string.
  builder.setBreakCharacters(true);
  void builder;
}

// The filters as objects (#1704), and the plain objects they take and give.
export function checkFilterObjects(
  dictionary: Dictionary,
  userDictionary: UserDictionary,
  model: Uint8Array,
): void {
  const normalize = new CharacterFilter("unicode_normalize", { kind: "nfkc" });
  const lowercase = new TokenFilter("lowercase");
  const depend = new TokenFilter("japanese_dependency", { model });
  const filtered: FilteredText = normalize.apply("㍿");
  const { text, correctStartOffset, correctEndOffset } = filtered;
  const start: number = correctStartOffset(0);
  const end: number = correctEndOffset(text.length);
  void [start, end];

  // The tokens of a tokenizer, or objects with fewer properties.
  const tokens: Array<Token> = new Tokenizer(dictionary).tokenize(text);
  const made: Array<TokenInit> = [
    { surface: "A", byteStart: 0, byteEnd: 1, position: 0 },
    { ...tokens[0], details: undefined, dependency: undefined },
  ];
  const results: Array<Array<Token>> = [
    lowercase.apply(tokens, dictionary),
    lowercase.apply(made, dictionary),
    depend.apply(tokens, dictionary),
  ];
  const dependency: TokenDependency | undefined = results[2][0].dependency;
  const head: number | null | undefined = dependency?.head;
  void head;
  // @ts-expect-error -- a token has a surface.
  lowercase.apply([{ byteStart: 0, byteEnd: 1, position: 0 }], dictionary);
  // @ts-expect-error -- the dictionary is a Dictionary, not its URI.
  lowercase.apply(tokens, "embedded://ipadic");
  // @ts-expect-error -- a token of a program may not have every property.
  const all: Array<Token> = made;
  void all;
  // @ts-expect-error -- the copy function is hidden from TypeScript.
  TokenFilter.__copyOf(lowercase);

  const builder: TokenizerBuilder = new TokenizerBuilder()
    .setDictionary("embedded://ipadic")
    .setDictionary(dictionary)
    .set_dictionary(dictionary)
    .setUserDictionary(userDictionary)
    .set_user_dictionary(userDictionary)
    .appendCharacterFilter(normalize)
    .append_character_filter(normalize)
    .appendCharacterFilter("unicode_normalize", { kind: "nfkc" })
    .appendTokenFilter(lowercase)
    .append_token_filter(lowercase)
    .appendTokenFilter("lowercase")
    .appendTokenFilter("lowercase", null)
    .appendTokenFilter("japanese_dependency", { model });
  // @ts-expect-error -- a token filter is not a character filter.
  builder.appendCharacterFilter(lowercase);
  // @ts-expect-error -- a user dictionary is not a dictionary.
  builder.setDictionary(userDictionary);
  // @ts-expect-error -- a user dictionary has no URI in WebAssembly.
  builder.setUserDictionary("user_dict.csv");
}

// A dictionary and user dictionaries from contents (#1751): the files by name,
// as in lindera-nodejs, and the nine arguments up to v7.5.0, which go in
// v8.0.0.
export function checkFromBytesForms(
  array: Uint8Array,
  buffer: ArrayBuffer,
  files: Map<string, Uint8Array>,
  content: Promise<ArrayBuffer>,
): void {
  const named = { "metadata.json": array, "dict.trie": buffer };
  const nine = [
    array,
    array,
    array,
    array,
    array,
    array,
    array,
    array,
    array,
  ] as const;
  const dictionaries: Array<Dictionary> = [
    loadDictionaryFromBytes(named),
    loadDictionaryFromBytes(Object.fromEntries(files)),
    loadDictionaryFromBytes(...nine),
    loadDictionaryFromBytes(
      [...array],
      [...array],
      [...array],
      [...array],
      [...array],
      [...array],
      [...array],
      [...array],
      [...array],
    ),
    load_dictionary_from_bytes(named),
    load_dictionary_from_bytes(...nine),
  ];
  const { metadata } = dictionaries[0];
  const userDictionaries: Array<UserDictionary> = [
    loadUserDictionaryFromBytesFor(array, dictionaries[0]),
    loadUserDictionaryFromBytesFor(buffer, dictionaries[0]),
    loadUserDictionaryFromBytes(array, metadata),
    loadUserDictionaryFromBytes(buffer, metadata),
    loadUserDictionaryBinFromBytes(array),
    loadUserDictionaryBinFromBytes(buffer),
    // The type up to v7.5.0 has an array of numbers.
    loadUserDictionaryFromBytesFor([...array], dictionaries[0]),
    loadUserDictionaryFromBytes([...array], metadata),
    loadUserDictionaryBinFromBytes([...array]),
  ];
  void userDictionaries;
  // @ts-expect-error -- a Map has no property for a file.
  loadDictionaryFromBytes(files);
  // @ts-expect-error -- the content was not awaited.
  loadDictionaryFromBytes({ "metadata.json": content });
  // @ts-expect-error -- a path is not the files.
  loadDictionaryFromBytes("lindera-ipadic");
  // @ts-expect-error -- one argument short of the nine.
  loadDictionaryFromBytes(
    array,
    array,
    array,
    array,
    array,
    array,
    array,
    array,
  );
  const csv: string = "東京,カスタム名詞,トウキョウ";
  // @ts-expect-error -- a content is bytes, not a string.
  loadUserDictionaryFromBytesFor(csv, dictionaries[0]);
}
