/**
 * The plain JS objects of lindera-wasm: its tokens (#1586), and its filtered
 * texts.
 *
 * The Rust side packs the tokens of one text (or of one N-best result) into
 * a few values and calls `makeTokens` once: one crossing into JS for all the
 * tokens, instead of one for each string and each property. The tokens a
 * program gives to a token filter cross the other way with `packTokens`
 * (#1704). wasm-bindgen copies this file under `snippets/` in the package.
 *
 * @module tokens
 */

/** The length that stands for a string which crosses on its own. */
const LONG = 0xffffffff;

/** The flag of an unknown word, in the last number of a token. */
const UNKNOWN = 1;

/** The flag of a token with a dependency, in the last number of a token. */
const DEPENDENCY = 2;

/** The largest integer the Rust side holds in 32 bits. */
const MAX_INTEGER = 0xffffffff;

/** The names of the roles of a token in its bunsetsu, by their number. */
const ROLES = ["head", "function", "head_function", "other"];

/**
 * Makes the plain objects of tokens.
 *
 * @param {string} strings - The short strings of the tokens (the surface,
 *   then each detail, of each token), one after the other.
 * @param {Uint32Array} lengths - The UTF-16 length of each string, in the
 *   same order, or `LONG` for a string that is the next of `longs`.
 * @param {string[]} longs - The long strings, as strings of their own: a
 *   substring of 13 units or more would keep `strings` alive.
 * @param {Uint32Array} numbers - Six numbers a token: the byte start, the
 *   byte end, the position, the position length, the word ID, and the number
 *   of details shifted left by two with the flags `UNKNOWN` and `DEPENDENCY`.
 * @param {Float64Array} dependencies - Five numbers for each token with a
 *   dependency: the sentence, the bunsetsu, the head (-1 for none), the
 *   number of the role, and the score.
 * @returns {object[]} The tokens, with `surface`, `byteStart`, `byteEnd`,
 *   `position`, `positionLength`, `wordId`, `isUnknown` and `details`, and
 *   `dependency` for a token that has one.
 */
export function makeTokens(strings, lengths, longs, numbers, dependencies) {
  const count = numbers.length / 6;
  const tokens = new Array(count);
  let at = 0;
  let next = 0;
  let long = 0;
  let dependency = 0;
  const take = () => {
    const length = lengths[next++];
    if (length === LONG) {
      return longs[long++];
    }
    const start = at;
    at += length;
    return strings.substring(start, at);
  };
  for (let i = 0, j = 0; i < count; i++, j += 6) {
    const packed = numbers[j + 5];
    const surface = take();
    const details = new Array(packed >>> 2);
    for (let k = 0; k < details.length; k++) {
      details[k] = take();
    }
    const token = {
      surface,
      byteStart: numbers[j],
      byteEnd: numbers[j + 1],
      position: numbers[j + 2],
      positionLength: numbers[j + 3],
      wordId: numbers[j + 4],
      isUnknown: (packed & UNKNOWN) !== 0,
      details,
    };
    if ((packed & DEPENDENCY) !== 0) {
      const head = dependencies[dependency + 2];
      token.dependency = {
        sentence: dependencies[dependency],
        bunsetsu: dependencies[dependency + 1],
        head: head < 0 ? null : head,
        role: ROLES[dependencies[dependency + 3]],
        score: dependencies[dependency + 4],
      };
      dependency += 5;
    }
    tokens[i] = token;
  }
  return tokens;
}

/**
 * Packs the tokens a program gives to a token filter, which are objects of
 * the type `TokenInit`: those of `makeTokens`, or its own. It is the inverse
 * of `makeTokens`.
 *
 * Every property is read once and checked here, so that the Rust side gets
 * values it can take as they are. An error is a string, as the other errors
 * of lindera-wasm are; what a getter throws is thrown as it is.
 *
 * @param {object[]} tokens - The tokens.
 * @returns {{strings: string, lengths: Uint32Array, numbers: Uint32Array,
 *   dependencies: Float64Array}} The values `makeTokens` takes, but with a
 *   line feed between the strings, long or short: half of a surrogate pair
 *   at the end of one must not meet the other half at the start of the next.
 */
export function packTokens(tokens) {
  if (!Array.isArray(tokens)) {
    throw wrongType("tokens", "an array", tokens);
  }
  const strings = [];
  const numbers = [];
  const dependencies = [];
  const count = tokens.length;
  for (let i = 0; i < count; i++) {
    const token = tokens[i];
    if (typeof token !== "object" || token === null) {
      throw wrongType(`tokens[${i}]`, "an object", token);
    }
    // The names of the properties of the token, for the errors.
    const at = `tokens[${i}].`;
    const {
      surface,
      byteStart,
      byteEnd,
      position,
      positionLength = 1,
      wordId = 0,
      isUnknown = false,
      details = [],
      dependency,
    } = token;
    strings.push(checkType(at, "surface", "string", surface));
    if (!Array.isArray(details)) {
      throw wrongType(`${at}details`, "an array", details);
    }
    const detailsLength = details.length;
    for (let k = 0; k < detailsLength; k++) {
      const detail = details[k];
      if (typeof detail !== "string") {
        throw wrongType(`${at}details[${k}]`, "a string", detail);
      }
      strings.push(detail);
    }
    numbers.push(
      checkInteger(at, "byteStart", byteStart),
      checkInteger(at, "byteEnd", byteEnd),
      checkInteger(at, "position", position),
      checkInteger(at, "positionLength", positionLength),
      checkInteger(at, "wordId", wordId),
      (detailsLength << 2) |
        (checkType(at, "isUnknown", "boolean", isUnknown) ? UNKNOWN : 0) |
        (dependency === undefined ? 0 : DEPENDENCY),
    );
    if (dependency !== undefined) {
      packDependency(`${at}dependency`, dependency, dependencies);
    }
  }
  return {
    strings: strings.join("\n"),
    lengths: Uint32Array.from(strings, (string) => string.length),
    numbers: Uint32Array.from(numbers),
    dependencies: Float64Array.from(dependencies),
  };
}

/**
 * Packs the dependency of a token.
 *
 * @param {string} name - What it is, such as `tokens[1].dependency`.
 * @param {object} dependency - The dependency.
 * @param {number[]} dependencies - Where its five numbers are appended.
 */
function packDependency(name, dependency, dependencies) {
  if (typeof dependency !== "object" || dependency === null) {
    throw wrongType(name, "an object", dependency);
  }
  const at = `${name}.`;
  const { sentence, bunsetsu, head, role, score } = dependency;
  const number = ROLES.indexOf(checkType(at, "role", "string", role));
  if (number < 0) {
    const [first, second, third, last] = ROLES.map((role) => `"${role}"`);
    throw `${at}role must be ${first}, ${second}, ${third} or ${last}, got ${JSON.stringify(role)}`;
  }
  if (typeof head !== "number" && head !== null) {
    throw wrongType(`${at}head`, "a number or null", head);
  }
  dependencies.push(
    checkInteger(at, "sentence", sentence),
    checkInteger(at, "bunsetsu", bunsetsu),
    head === null ? -1 : checkInteger(at, "head", head),
    number,
    checkType(at, "score", "number", score),
  );
}

/**
 * Makes the plain object of a filtered text (#1704).
 *
 * Nothing of it is on the heap of WebAssembly, where it would stay until the
 * garbage collector had run, as nothing of a token is.
 *
 * @param {string} text - The filtered text.
 * @param {Uint32Array} table - The length of the filtered text, and then three
 *   numbers for each range of offsets that are corrected by one difference,
 *   by their order: the first offset of the range in the filtered text, and
 *   that offset in the text before the filter, for the start and for the end
 *   of a token. The first range starts at 0. All of them count bytes of UTF-8.
 * @returns {{
 *   text: string,
 *   correctStartOffset: (offset: number) => number,
 *   correctEndOffset: (offset: number) => number,
 * }} The filtered text. The functions need no `this`.
 */
export function makeFilteredText(text, table) {
  const correct = (offset, column) => {
    // An offset past the end is taken as the end.
    const at = Math.min(checkInteger("", "offset", offset), table[0]);
    // The last range that does not start after the offset.
    let low = 0;
    let high = (table.length - 1) / 3;
    while (high - low > 1) {
      const middle = (low + high) >>> 1;
      if (table[1 + 3 * middle] <= at) {
        low = middle;
      } else {
        high = middle;
      }
    }
    return table[1 + 3 * low + column] + (at - table[1 + 3 * low]);
  };
  return {
    text,
    correctStartOffset: (offset) => correct(offset, 1),
    correctEndOffset: (offset) => correct(offset, 2),
  };
}

/**
 * Checks the type of a value.
 *
 * @param {string} at - Where the value is, such as `tokens[1].`.
 * @param {string} name - Its name there, such as `surface`.
 * @param {string} type - The type it must have.
 * @param {*} value - The value.
 * @returns {*} The value. A value of another type is thrown as an error.
 */
function checkType(at, name, type, value) {
  if (typeof value !== type) {
    throw wrongType(at + name, `a ${type}`, value);
  }
  return value;
}

/**
 * Checks a value that the Rust side holds in 32 bits: an offset, a position
 * or a number of something. The errors read as those of the arguments the
 * Rust side checks (`lindera_binding::argument`).
 *
 * @param {string} at - Where the value is, such as `tokens[1].`.
 * @param {string} name - Its name there, such as `byteStart`.
 * @param {*} value - The value.
 * @returns {number} The value. Another value is thrown as an error.
 */
function checkInteger(at, name, value) {
  checkType(at, name, "number", value);
  if (!Number.isInteger(value) || value < 0 || value > MAX_INTEGER) {
    throw `${at}${name} must be an integer between 0 and ${MAX_INTEGER}, got ${value}`;
  }
  return value;
}

/**
 * The error for a value of a wrong type.
 *
 * @param {string} name - What the value is, such as `tokens[1].surface`.
 * @param {string} expected - What it must be, such as `a string`.
 * @param {*} value - The value.
 * @returns {string} The error.
 */
function wrongType(name, expected, value) {
  const found = value === null ? "null" : typeof value;
  return `${name} must be ${expected}, got ${found}`;
}
