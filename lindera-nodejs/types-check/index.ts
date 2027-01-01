// Type-level regression guard for the generated `index.d.ts`.
//
// `napi build` regenerates `index.d.ts`, and CI already fails if the committed
// copy is stale. That check compares the file against a fresh regeneration, so
// it cannot catch a file that is internally inconsistent — it happily
// reproduces the same broken output. #959 was exactly that: `NbestResult.tokens`
// referenced a `JsTokenData` type the file never declared, so every TypeScript
// consumer of `tokenizeNbest` failed to compile while CI stayed green.
//
// Compiling this file with `tsc --noEmit` fails if any type the public API
// exposes does not resolve. It is never executed; only type-checked.

import {
  buildDictionary,
  CharacterFilter,
  FieldType,
  JsFieldType,
  loadDictionary,
  loadDictionaryFromBytes,
  loadUserDictionaryBinFromBytes,
  loadUserDictionaryFromBytes,
  loadUserDictionaryFromBytesFor,
  Metadata,
  Mode,
  Schema,
  TokenFilter,
  Tokenizer,
  TokenizerBuilder,
  type Dictionary,
  type FieldDefinition,
  type FilteredText,
  type JsFieldDefinition,
  type Token,
  type TokenDependency,
  type TokenInit,
  type NbestResult,
  type Penalty,
  type UserDictionary,
} from "../index.js";

export function checkTokenShape(text: string): void {
  const dictionary = loadDictionary("embedded://ipadic");
  const tokenizer = new Tokenizer(dictionary, Mode.normal());

  // `tokenize` yields plain token objects (#953).
  const tokens: Array<Token> = tokenizer.tokenize(text);
  const token: Token = tokens[0];

  const surface: string = token.surface;
  const byteStart: number = token.byteStart;
  const byteEnd: number = token.byteEnd;
  const position: number = token.position;
  const positionLength: number = token.positionLength;
  const wordId: number = token.wordId;
  const isUnknown: boolean = token.isUnknown;
  const details: Array<string> = token.details;

  void [surface, byteStart, byteEnd, position, positionLength];
  void [wordId, isUnknown, details];

  // The dependency is there only when the token filter
  // `japanese_dependency` ran (#1438), and the head of the last bunsetsu
  // of a sentence is null.
  const dependency: TokenDependency | undefined = token.dependency;
  if (dependency !== undefined) {
    const sentence: number = dependency.sentence;
    const bunsetsu: number = dependency.bunsetsu;
    const head: number | null = dependency.head;
    const role: "head" | "function" | "head_function" | "other" =
      dependency.role;
    const score: number = dependency.score;
    // @ts-expect-error -- the head may be null.
    const always: number = dependency.head;
    void [sentence, bunsetsu, head, role, score, always];
  }
  // @ts-expect-error -- a token without the filter has no dependency.
  const present: TokenDependency = token.dependency;
  void present;

  // The surfaces fast path.
  const surfaces: Array<string> = tokenizer.tokenizeSurfaces(text);
  void surfaces;

  // `tokenizeNbest` is the API that #959 broke: its result type referenced an
  // undeclared type, so naming `NbestResult` here is the actual regression
  // guard.
  const nbest: Array<NbestResult> = tokenizer.tokenizeNbest(text, 3);
  const nbestTokens: Array<Token> = nbest[0].tokens;
  const cost: number = nbest[0].cost;

  void [nbestTokens, cost];

  // The batch methods (#1402): one result per text, with or without
  // maxThreads.
  const batch: Array<Array<Token>> = tokenizer.tokenizeBatch([text, text], 4);
  const batchDefault: Array<Array<Token>> = tokenizer.tokenizeBatch([text]);
  const surfacesBatch: Array<Array<string>> = tokenizer.tokenizeSurfacesBatch(
    [text],
    2,
  );
  const nbestBatch: Array<Array<NbestResult>> = tokenizer.tokenizeNbestBatch(
    [text],
    3,
    true,
    5000,
    2,
  );

  void [batch, batchDefault, surfacesBatch, nbestBatch];
}

// The batch methods that return a Promise (#1406): the same results as the
// synchronous ones, once awaited.
export async function checkTokenizeBatchAsync(text: string): Promise<void> {
  const tokenizer = new Tokenizer(loadDictionary("embedded://ipadic"));
  const pending: Promise<Array<Array<Token>>> = tokenizer.tokenizeBatchAsync([
    text,
  ]);
  const batch: Array<Array<Token>> = await pending;
  const batchThreads: Array<Array<Token>> = await tokenizer.tokenizeBatchAsync(
    [text, text],
    4,
  );
  const surfacesBatch: Array<Array<string>> =
    await tokenizer.tokenizeSurfacesBatchAsync([text], 2);
  const nbestBatch: Array<Array<NbestResult>> =
    await tokenizer.tokenizeNbestBatchAsync([text], 3, true, 5000, 2);
  const nbestDefault: Array<Array<NbestResult>> =
    await tokenizer.tokenizeNbestBatchAsync([text], 3);

  void [batch, batchThreads, surfacesBatch, nbestBatch, nbestDefault];
}

// `setSpacePenalty` declares its argument type by hand (`ts_args_type`), so
// check that the declaration parses and accepts every documented form.
export function checkSpacePenaltyForms(): void {
  const builder: TokenizerBuilder = new TokenizerBuilder()
    .setSpacePenalty(null)
    .setSpacePenalty(undefined)
    .setSpacePenalty(true)
    .setSpacePenalty(false)
    .setSpacePenalty({ rules: [{ pos: ["JKS", "JX"], cost: 6000 }] });
  void builder;
}

// `setSkipWhitespace` declares its argument type by hand too: a boolean, `null`
// or `undefined`, and the argument is required, as for `setSpacePenalty`.
export function checkSkipWhitespaceForms(): void {
  const builder: TokenizerBuilder = new TokenizerBuilder()
    .setSkipWhitespace(true)
    .setSkipWhitespace(false)
    .setSkipWhitespace(null)
    .setSkipWhitespace(undefined);
  // @ts-expect-error -- the argument is required.
  builder.setSkipWhitespace();
  void builder;
}

// `setBreakCharacters` declares its argument type by hand as well: a string,
// `null` or `undefined`, and the argument is required.
export function checkBreakCharactersForms(): void {
  const builder: TokenizerBuilder = new TokenizerBuilder()
    .setBreakCharacters("・")
    .setBreakCharacters("")
    .setBreakCharacters(null)
    .setBreakCharacters(undefined);
  // @ts-expect-error -- the argument is required.
  builder.setBreakCharacters();
  // @ts-expect-error -- not a string.
  builder.setBreakCharacters(true);
  void builder;
}

// Every documented form of the constructor: the arguments after the
// dictionary are optional. The WASM declarations lost their `?` once (#1076);
// this guards the Node.js ones the same way.
export function checkTokenizerConstructorForms(
  dictionary: Dictionary,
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
    // @ts-expect-error -- a mode is a Mode, not its name (#1218).
    new Tokenizer(dictionary, "normal"),
  ];
}

// The histogram of `buildDictionary` is optional, so the calls written before
// it was added keep compiling (#1309).
export function checkBuildDictionaryForms(metadata: Metadata): void {
  buildDictionary("/path/to/source", "/path/to/output", metadata);
  buildDictionary("/path/to/source", "/path/to/output", metadata, null);
  buildDictionary(
    "/path/to/source",
    "/path/to/output",
    metadata,
    "/path/to/context_id_freq.txt",
  );
  // @ts-expect-error -- the histogram is a path.
  buildDictionary("/path/to/source", "/path/to/output", metadata, 0);
}

// A `Mode` holds the penalty of decompose mode, as the Rust `Mode` does
// (#1218). A `Penalty` is a plain object whose fields are all optional
// (#1215).
export function checkModeForms(): void {
  const empty: Penalty = {};
  const full: Penalty = {
    kanjiPenaltyLengthThreshold: 2,
    kanjiPenaltyLengthPenalty: 3000,
    otherPenaltyLengthThreshold: 7,
    otherPenaltyLengthPenalty: 1700,
  };
  const modes: Array<Mode> = [
    Mode.normal(),
    Mode.decompose(),
    Mode.decompose(empty),
    Mode.decompose(full),
    Mode.decompose(null),
    Mode.decompose(undefined),
    Mode.fromStr("decompose"),
  ];
  const name: string = modes[0].name;
  const penalty: Penalty | null = modes[1].penalty;
  const kinds: Array<boolean> = [
    modes[0].isNormal(),
    modes[0].isDecompose(),
    modes[0].equals(modes[1]),
  ];
  const text: string = modes[0].toString();
  void [name, penalty, kinds, text];

  const builder: TokenizerBuilder = new TokenizerBuilder()
    .setMode(Mode.normal())
    .setMode(Mode.decompose(full));
  // @ts-expect-error -- a field is a number.
  Mode.decompose({ kanjiPenaltyLengthPenalty: "0" });
  // @ts-expect-error -- a mode is a Mode, not its name.
  builder.setMode("decompose");
  // @ts-expect-error -- the penalty goes in the Mode.
  builder.setMode(Mode.decompose(), full);
  void builder;
}

// The filters as objects (#1701): alone, and in a builder in place of their
// names, next to a loaded dictionary in place of its path.
export function checkFilterObjects(
  dictionary: Dictionary,
  userDictionary: UserDictionary,
): void {
  const normalize = new CharacterFilter("unicode_normalize", { kind: "nfkc" });
  const lowercase = new TokenFilter("lowercase");
  const filtered: FilteredText = normalize.apply("㍿");
  const { text, correctStartOffset, correctEndOffset } = filtered;
  const start: number = correctStartOffset(0);
  const end: number = correctEndOffset(text.length);
  void [start, end];

  // The tokens of a tokenizer, or objects with fewer fields.
  const tokens: Array<Token> = new Tokenizer(dictionary).tokenize(text);
  const made: Array<TokenInit> = [
    { surface: "A", byteStart: 0, byteEnd: 1, position: 0 },
    { ...tokens[0], details: undefined, dependency: undefined },
  ];
  const results: Array<Array<Token>> = [
    lowercase.apply(tokens, dictionary),
    lowercase.apply(made, dictionary),
  ];
  void results;
  // @ts-expect-error -- a token has a surface.
  lowercase.apply([{ byteStart: 0, byteEnd: 1, position: 0 }], dictionary);
  // @ts-expect-error -- the dictionary is a Dictionary, not its path.
  lowercase.apply(tokens, "embedded://ipadic");
  // @ts-expect-error -- a token of a program may not have every field.
  const all: Array<Token> = made;
  void all;

  const builders: Array<TokenizerBuilder> = [
    TokenizerBuilder.fromFile("lindera.yml"),
    new TokenizerBuilder().fromFile("lindera.yml"),
    new TokenizerBuilder()
      .setDictionary(dictionary)
      .setUserDictionary(userDictionary)
      .appendCharacterFilter(normalize)
      .appendCharacterFilter("unicode_normalize", { kind: "nfkc" })
      .appendTokenFilter(lowercase)
      .appendTokenFilter("lowercase"),
  ];
  // @ts-expect-error -- a token filter is not a character filter.
  builders[0].appendCharacterFilter(lowercase);
  // @ts-expect-error -- a user dictionary is not a dictionary.
  builders[0].setDictionary(userDictionary);
}

// A dictionary and user dictionaries from contents (#1748).
export function checkFromBytesShape(
  array: Uint8Array,
  buffer: ArrayBuffer,
  files: Map<string, Uint8Array>,
  content: Promise<ArrayBuffer>,
): void {
  const dictionary: Dictionary = loadDictionaryFromBytes({
    "metadata.json": array,
    "dict.trie": buffer,
  });
  loadDictionaryFromBytes(Object.fromEntries(files));
  const userDictionaries: Array<UserDictionary> = [
    loadUserDictionaryFromBytesFor(array, dictionary),
    loadUserDictionaryFromBytesFor(buffer, dictionary),
    loadUserDictionaryFromBytes(array, dictionary.metadata()),
    loadUserDictionaryFromBytes(buffer, dictionary.metadata()),
    loadUserDictionaryBinFromBytes(array),
    loadUserDictionaryBinFromBytes(buffer),
  ];
  void userDictionaries;
  // @ts-expect-error -- a Map has no property for a file.
  loadDictionaryFromBytes(files);
  // @ts-expect-error -- the content was not awaited.
  loadDictionaryFromBytes({ "metadata.json": content });
  // @ts-expect-error -- a path is not the files.
  loadDictionaryFromBytes("lindera-ipadic");
  // @ts-expect-error -- a content is bytes, not a string.
  loadUserDictionaryFromBytesFor("東京,カスタム名詞,トウキョウ", dictionary);
}

// The types of a field, by their names and by those of 7.5.0 and before,
// which are the same types until v8.0.0 (#1775).
export function checkFieldShape(): boolean {
  const field: FieldDefinition | null =
    Schema.createDefault().getFieldByName("cost");
  const oldField: JsFieldDefinition | null = field;
  if (field === null || oldField === null) {
    return false;
  }
  const fieldType: FieldType = oldField.fieldType;
  const oldFieldType: JsFieldType = field.fieldType;
  // @ts-expect-error -- a field type is none of the other names.
  const wrong: FieldType = "Price";
  void wrong;
  return fieldType === JsFieldType.Cost && oldFieldType === FieldType.Cost;
}
