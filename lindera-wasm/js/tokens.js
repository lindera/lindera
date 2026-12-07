/**
 * The plain JS objects of the tokens of lindera-wasm (#1586).
 *
 * The Rust side packs the tokens of one text (or of one N-best result) into
 * a few values and calls `makeTokens` once: one crossing into JS for all the
 * tokens, instead of one for each string and each property. wasm-bindgen
 * copies this file under `snippets/` in the package.
 *
 * @module tokens
 */

/** The length that stands for a string which crosses on its own. */
const LONG = 0xffffffff;

/** The flag of an unknown word, in the last number of a token. */
const UNKNOWN = 1;

/** The flag of a token with a dependency, in the last number of a token. */
const DEPENDENCY = 2;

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
 * @param {Uint32Array} numbers - Five numbers a token: the byte start, the
 *   byte end, the position, the word ID, and the number of details shifted
 *   left by two with the flags `UNKNOWN` and `DEPENDENCY`.
 * @param {Float64Array} dependencies - Five numbers for each token with a
 *   dependency: the sentence, the bunsetsu, the head (-1 for none), the
 *   number of the role, and the score.
 * @returns {object[]} The tokens, with `surface`, `byteStart`, `byteEnd`,
 *   `position`, `wordId`, `isUnknown` and `details`, and `dependency` for a
 *   token that has one.
 */
export function makeTokens(strings, lengths, longs, numbers, dependencies) {
  const count = numbers.length / 5;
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
  for (let i = 0, j = 0; i < count; i++, j += 5) {
    const packed = numbers[j + 4];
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
      wordId: numbers[j + 3],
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
