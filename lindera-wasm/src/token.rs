//! Token representation for morphological analysis results.
//!
//! Tokens cross into JavaScript as plain objects rather than
//! `#[wasm_bindgen]` class instances. A class instance keeps its data on the
//! Rust heap and relies on the JS side dropping it (explicitly, or through a
//! `FinalizationRegistry`) to release that memory, so a synchronous loop
//! that tokenizes without yielding accumulates memory. Building a plain
//! object instead means nothing is ever allocated on the Rust side for the
//! caller to release, and the result survives `JSON.stringify` /
//! `structuredClone` / worker transfer without conversion (#930).
//!
//! Field names are camelCase, matching the `lindera-nodejs` binding and what
//! the former `Token.toJSON()` already emitted.
//!
//! The objects are made in JS, by `makeTokens` of `js/tokens.js`, from the
//! tokens of a text packed into a few values: one crossing into JS for all
//! the tokens. Made one property and one string at a time, from Rust, they
//! took 17 decodings of a string and 7 calls of `Reflect.set` a token, which
//! were 86 % of the time of `tokenize` (#1586). The tokens a program gives
//! to a token filter cross the other way in the same form, packed and checked
//! by `packTokens` (#1704).

use lindera::token::BunsetsuRole;
use wasm_bindgen::prelude::*;

use lindera_binding::{DependencyView, TokenView};

/// The types of the plain objects, for the TypeScript declarations.
#[wasm_bindgen(typescript_custom_section)]
const TYPES: &str = r#"
/**
 * The bunsetsu of a token and what that bunsetsu depends on: what the token
 * filter `japanese_dependency` writes on a token.
 *
 * The bunsetsu of a sentence are numbered from 0, and each of them but the
 * last depends on a later one, its head.
 */
export interface TokenDependency {
    /** The number of the sentence in the text, from 0. */
    sentence: number;
    /** The number of the bunsetsu of the token in its sentence, from 0. */
    bunsetsu: number;
    /**
     * The number of the bunsetsu that the bunsetsu of the token depends on,
     * or `null` for the last bunsetsu of a sentence.
     */
    head: number | null;
    /** What the token is in its bunsetsu. */
    role: "head" | "function" | "head_function" | "other";
    /**
     * The score of the decision that attached the bunsetsu to its head; 0
     * where there was nothing to decide.
     */
    score: number;
}

/** A token, a plain object. */
export interface Token {
    /** Surface form of the token. */
    surface: string;
    /** Start byte position in the original text. */
    byteStart: number;
    /** End byte position in the original text. */
    byteEnd: number;
    /** Position index of the token. */
    position: number;
    /**
     * Number of positions the token spans: 1, or more for a token that a
     * token filter made of several.
     */
    positionLength: number;
    /** Word ID in the dictionary. */
    wordId: number;
    /** Whether this token is an unknown word. */
    isUnknown: boolean;
    /** Morphological details of the token. */
    details: string[];
    /**
     * The bunsetsu of the token and its head. The property is there only
     * when the token filter `japanese_dependency` ran.
     */
    dependency?: TokenDependency;
}

/**
 * A token a program gives to `TokenFilter.apply`: a `Token` of a tokenizer,
 * or an object with at least its surface, its range and its position.
 */
export interface TokenInit {
    /** Surface form of the token. */
    surface: string;
    /** Start byte position in the text, in UTF-8. */
    byteStart: number;
    /** End byte position in the text, in UTF-8. */
    byteEnd: number;
    /** Position index of the token. */
    position: number;
    /** Number of positions the token spans, 1 when it is left out. */
    positionLength?: number;
    /** Word ID in the dictionary, 0 when it is left out. */
    wordId?: number;
    /** Whether the token is an unknown word, `false` when it is left out. */
    isUnknown?: boolean;
    /**
     * Morphological details of the token, in the order of the schema of the
     * dictionary; none when they are left out.
     */
    details?: string[];
    /** The bunsetsu of the token and its head. */
    dependency?: TokenDependency;
}
"#;

#[wasm_bindgen(module = "/js/tokens.js")]
extern "C" {
    /// `makeTokens` of `js/tokens.js`: the plain objects of the tokens
    /// [`tokens_to_js`] packs.
    #[wasm_bindgen(js_name = makeTokens)]
    fn make_tokens(
        strings: &str,
        lengths: &[u32],
        longs: &js_sys::Array,
        numbers: &[u32],
        dependencies: &[f64],
    ) -> JsValue;

    /// `packTokens` of `js/tokens.js`, which packs and checks the tokens
    /// [`tokens_from_js`] reads.
    #[wasm_bindgen(js_name = packTokens, catch)]
    fn pack_tokens(tokens: &JsValue) -> Result<PackedTokens, JsValue>;

    /// What `packTokens` returns: the values of `makeTokens`.
    type PackedTokens;

    /// The surface and the details of each token, with a character between
    /// two strings.
    #[wasm_bindgen(method, getter)]
    fn strings(this: &PackedTokens) -> String;

    /// The UTF-16 length of each string.
    #[wasm_bindgen(method, getter)]
    fn lengths(this: &PackedTokens) -> Vec<u32>;

    /// [`NUMBERS_PER_TOKEN`] numbers a token.
    #[wasm_bindgen(method, getter)]
    fn numbers(this: &PackedTokens) -> Vec<u32>;

    /// [`NUMBERS_PER_DEPENDENCY`] numbers for each token with a dependency.
    #[wasm_bindgen(method, getter)]
    fn dependencies(this: &PackedTokens) -> Vec<f64>;
}

/// The UTF-16 length from which a string crosses into JS as a string of its
/// own, instead of as a part of the joined string.
///
/// V8 makes a substring of this length or more a sliced string, which keeps
/// the string it was cut from alive (`SlicedString::kMinLength`); a shorter
/// one is a copy. A long surface or detail cut from the joined string would
/// keep the strings of all the tokens of its text alive for as long as the
/// caller keeps it.
const SLICED_MIN_UTF16: usize = 13;

/// The length `js/tokens.js` reads as "the next of the long strings".
const LONG: u32 = u32::MAX;

/// The flag of an unknown word, in the last number of a token.
const UNKNOWN: u32 = 1;

/// The flag of a token with a dependency, in the last number of a token.
const DEPENDENCY: u32 = 2;

/// The numbers that cross for each token: the byte start, the byte end, the
/// position, the position length, the word ID, and the number of details
/// shifted left by two with the flags [`UNKNOWN`] and [`DEPENDENCY`].
const NUMBERS_PER_TOKEN: usize = 6;

/// The numbers that cross for each dependency: the sentence, the bunsetsu,
/// the head (-1 for none), the number of the role, and the score.
const NUMBERS_PER_DEPENDENCY: usize = 5;

/// The roles by their numbers, those of their names in `ROLES` of
/// `js/tokens.js`.
const ROLES: [BunsetsuRole; 4] = [
    BunsetsuRole::Head,
    BunsetsuRole::Function,
    BunsetsuRole::HeadAndFunction,
    BunsetsuRole::Other,
];

/// The number of a role, its index in [`ROLES`].
///
/// # Arguments
///
/// * `role` - The role of a token in its bunsetsu.
///
/// # Returns
///
/// The number.
fn role_number(role: BunsetsuRole) -> f64 {
    match role {
        BunsetsuRole::Head => 0.0,
        BunsetsuRole::Function => 1.0,
        BunsetsuRole::HeadAndFunction => 2.0,
        BunsetsuRole::Other => 3.0,
    }
}

/// The values [`make_tokens`] reads, filled one token after another.
struct Packed {
    strings: String,
    lengths: Vec<u32>,
    longs: js_sys::Array,
    numbers: Vec<u32>,
    dependencies: Vec<f64>,
}

impl Packed {
    fn with_tokens(tokens: usize) -> Self {
        Self {
            strings: String::with_capacity(tokens * 48),
            lengths: Vec::with_capacity(tokens * 10),
            longs: js_sys::Array::new(),
            numbers: Vec::with_capacity(tokens * NUMBERS_PER_TOKEN),
            dependencies: Vec::new(),
        }
    }

    /// Adds a surface or a detail: to the joined string with its UTF-16
    /// length, or, from [`SLICED_MIN_UTF16`] units, as a JS string of its
    /// own.
    fn string(&mut self, string: &str) {
        let units = string.encode_utf16().count();
        if units >= SLICED_MIN_UTF16 {
            self.longs.push(&JsValue::from_str(string));
            self.lengths.push(LONG);
        } else {
            self.strings.push_str(string);
            // A short string has fewer than 13 units.
            self.lengths.push(units as u32);
        }
    }

    fn token(&mut self, view: &TokenView) {
        self.string(view.surface());
        for detail in view.details() {
            self.string(detail);
        }
        let mut last = (view.details_len() as u32) << 2;
        if view.is_unknown {
            last |= UNKNOWN;
        }
        if let Some(dependency) = &view.dependency {
            last |= DEPENDENCY;
            self.dependencies.extend([
                f64::from(dependency.sentence),
                f64::from(dependency.bunsetsu),
                dependency.head.map_or(-1.0, f64::from),
                role_number(dependency.role),
                dependency.score,
            ]);
        }
        // On wasm32 a usize is 32 bits, so the offsets and positions fit.
        self.numbers.extend([
            view.byte_start as u32,
            view.byte_end as u32,
            view.position as u32,
            view.position_length as u32,
            view.word_id,
            last,
        ]);
    }
}

/// Makes the tokens of a text (or of one N-best result) into an array of
/// plain JS objects, with one call into JS.
///
/// # Arguments
///
/// * `views` - The token views produced by the lindera-binding tokenizer.
///
/// # Returns
///
/// An array of plain JS objects with camelCase keys: `surface`,
/// `byteStart`, `byteEnd`, `position`, `positionLength`, `wordId`,
/// `isUnknown`, and `details`; and, only for a token the token filter
/// `japanese_dependency` wrote on, `dependency`, an object with `sentence`,
/// `bunsetsu`, `head` (`null` for the last bunsetsu of a sentence), `role`
/// and `score`.
pub fn tokens_to_js(views: &[TokenView]) -> JsValue {
    let mut packed = Packed::with_tokens(views.len());
    for view in views {
        packed.token(view);
    }
    make_tokens(
        &packed.strings,
        &packed.lengths,
        &packed.longs,
        &packed.numbers,
        &packed.dependencies,
    )
}

/// Reads the tokens a program gives to a token filter, with one call into
/// JS.
///
/// # Arguments
///
/// * `tokens` - An array of objects of the type `TokenInit`: the tokens of a
///   tokenizer, or made by the program.
///
/// # Returns
///
/// The token views, an error string that says which property of which token
/// is wrong, or what a getter of an object threw.
pub fn tokens_from_js(tokens: &JsValue) -> Result<Vec<TokenView>, JsValue> {
    let packed = pack_tokens(tokens)?;
    Ok(unpack(
        &packed.strings(),
        &packed.lengths(),
        &packed.numbers(),
        &packed.dependencies(),
    ))
}

/// Makes the token views of the values `packTokens` returns.
///
/// # Arguments
///
/// * `strings` - The strings, with a character between two of them.
/// * `lengths` - The UTF-16 length of each.
/// * `numbers` - [`NUMBERS_PER_TOKEN`] numbers a token.
/// * `dependencies` - [`NUMBERS_PER_DEPENDENCY`] numbers for each token with
///   a dependency.
///
/// # Returns
///
/// The token views.
fn unpack(strings: &str, lengths: &[u32], numbers: &[u32], dependencies: &[f64]) -> Vec<TokenView> {
    let mut strings = Strings {
        rest: strings,
        lengths: lengths.iter(),
    };
    let (numbers, _) = numbers.as_chunks::<NUMBERS_PER_TOKEN>();
    let (dependencies, _) = dependencies.as_chunks::<NUMBERS_PER_DEPENDENCY>();
    let mut dependencies = dependencies.iter();
    let mut views = Vec::with_capacity(numbers.len());
    for &[
        byte_start,
        byte_end,
        position,
        position_length,
        word_id,
        last,
    ] in numbers
    {
        let surface = strings.next().unwrap_or_default();
        let details = strings.by_ref().take((last >> 2) as usize);
        let mut view = TokenView::from_strings(surface, details);
        view.byte_start = byte_start as usize;
        view.byte_end = byte_end as usize;
        view.position = position as usize;
        view.position_length = position_length as usize;
        view.word_id = word_id;
        view.is_unknown = last & UNKNOWN != 0;
        if last & DEPENDENCY != 0 {
            view.dependency =
                dependencies
                    .next()
                    .map(|&[sentence, bunsetsu, head, role, score]| DependencyView {
                        // `packTokens` lets only integers of 32 bits through.
                        sentence: sentence as u32,
                        bunsetsu: bunsetsu as u32,
                        head: (head >= 0.0).then_some(head as u32),
                        role: ROLES[role as usize],
                        score,
                    });
        }
        views.push(view);
    }
    views
}

/// The strings of [`unpack`], cut one after the other.
struct Strings<'a> {
    /// What is left, from the start of a string.
    rest: &'a str,
    /// The UTF-16 lengths of the strings left.
    lengths: std::slice::Iter<'a, u32>,
}

impl<'a> Iterator for Strings<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        let length = *self.lengths.next()? as usize;
        let mut units = 0;
        let end = self
            .rest
            .char_indices()
            .find_map(|(byte, ch)| {
                let done = units >= length;
                units += ch.len_utf16();
                done.then_some(byte)
            })
            .unwrap_or(self.rest.len());
        let string = &self.rest[..end];
        // The line feed after the string, unless it was the last one.
        self.rest = self.rest.get(end + 1..).unwrap_or_default();
        Some(string)
    }
}

/// The objects as lindera-wasm made them before #1586, one property and one
/// string at a time: the reference the tests compare [`tokens_to_js`] with.
#[cfg(test)]
pub(crate) mod reference {
    use wasm_bindgen::prelude::*;

    use lindera_binding::TokenView;

    /// Converts a lindera-binding `TokenView` into a plain JS object.
    ///
    /// # Arguments
    ///
    /// * `view` - The token view.
    ///
    /// # Returns
    ///
    /// The object, as [`super::tokens_to_js`] makes it.
    pub(crate) fn token_view_to_js(view: &TokenView) -> JsValue {
        let js_obj = js_sys::Object::new();
        let _ = js_sys::Reflect::set(
            &js_obj,
            &"surface".into(),
            &JsValue::from_str(view.surface()),
        );
        let _ = js_sys::Reflect::set(
            &js_obj,
            &"byteStart".into(),
            &(view.byte_start as f64).into(),
        );
        let _ = js_sys::Reflect::set(&js_obj, &"byteEnd".into(), &(view.byte_end as f64).into());
        let _ = js_sys::Reflect::set(&js_obj, &"position".into(), &(view.position as f64).into());
        let _ = js_sys::Reflect::set(
            &js_obj,
            &"positionLength".into(),
            &(view.position_length as f64).into(),
        );
        let _ = js_sys::Reflect::set(&js_obj, &"wordId".into(), &(view.word_id as f64).into());
        let _ = js_sys::Reflect::set(&js_obj, &"isUnknown".into(), &view.is_unknown.into());

        let js_details = js_sys::Array::new();
        for detail in view.details() {
            js_details.push(&JsValue::from_str(detail));
        }
        let _ = js_sys::Reflect::set(&js_obj, &"details".into(), &js_details.into());

        if let Some(dependency) = &view.dependency {
            let object = js_sys::Object::new();
            let head = match dependency.head {
                Some(head) => JsValue::from(f64::from(head)),
                None => JsValue::NULL,
            };
            let fields = [
                ("sentence", JsValue::from(f64::from(dependency.sentence))),
                ("bunsetsu", JsValue::from(f64::from(dependency.bunsetsu))),
                ("head", head),
                ("role", JsValue::from(dependency.role())),
                ("score", JsValue::from(dependency.score)),
            ];
            for (name, value) in fields {
                let _ = js_sys::Reflect::set(&object, &name.into(), &value);
            }
            let _ = js_sys::Reflect::set(&js_obj, &"dependency".into(), &object.into());
        }

        js_obj.into()
    }

    /// The tokens of a text as an array of the objects above.
    pub(crate) fn tokens_to_js(views: &[TokenView]) -> JsValue {
        let tokens = js_sys::Array::new();
        for view in views {
            tokens.push(&token_view_to_js(view));
        }
        tokens.into()
    }
}
