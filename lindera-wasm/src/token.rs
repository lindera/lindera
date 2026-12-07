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
//! were 86 % of the time of `tokenize` (#1586).

use lindera::token::BunsetsuRole;
use wasm_bindgen::prelude::*;

use lindera_binding::TokenView;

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

/// The numbers `js/tokens.js` reads for each token, and for each dependency.
const NUMBERS_PER_TOKEN: usize = 5;

/// The number of a role, the index of its name in `ROLES` of
/// `js/tokens.js`.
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
        // On wasm32 a usize is 32 bits, so the offsets and the position fit.
        self.numbers.extend([
            view.byte_start as u32,
            view.byte_end as u32,
            view.position as u32,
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
/// `byteStart`, `byteEnd`, `position`, `wordId`, `isUnknown`, and
/// `details`; and, only for a token the token filter `japanese_dependency`
/// wrote on, `dependency`, an object with `sentence`, `bunsetsu`, `head`
/// (`null` for the last bunsetsu of a sentence), `role` and `score`.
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
