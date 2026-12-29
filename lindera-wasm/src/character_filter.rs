//! The character filters as objects of their own (#1704).
//!
//! The work is done by [`lindera_binding::CoreCharacterFilter`]; this module
//! only adds the wasm-bindgen wrapper.
//!
//! A filtered text crosses into JavaScript as a plain object, for the reason
//! a token does ([`crate::token`]): an instance of a class for each text
//! would keep its data on the Rust heap until the JS side drops it.

use std::rc::Rc;

use wasm_bindgen::prelude::*;

use lindera_binding::filter::OffsetUnit;
use lindera_binding::{CoreCharacterFilter, CoreFilteredText};

use crate::argument::{NamedArgument, string_arg};
use crate::json::filter_args_from_js;

/// The type of the plain object, for the TypeScript declarations.
#[wasm_bindgen(typescript_custom_section)]
const TYPES: &str = r#"
/**
 * What a character filter made of a text, with the offsets of that text. A
 * plain object.
 */
export interface FilteredText {
    /** The filtered text. */
    text: string;
    /**
     * Corrects the start of a token of the filtered text, such as its
     * `byteStart`. Where the filter deleted characters, it is the offset after
     * them, as the token starts after them, and `correctEndOffset` gives the
     * one before them. Everywhere else the two give the same. It needs no
     * `this`, so it can be taken out of the object.
     *
     * @param offset - An offset in the filtered text, in bytes of UTF-8. One
     *   past the end is taken as the end.
     * @returns The offset in the text before the filter, in bytes of UTF-8.
     *   Throws for a number that is not an integer of 0 or more.
     */
    correctStartOffset: (offset: number) => number;
    /**
     * Corrects the end of a token of the filtered text, such as its `byteEnd`.
     * Where the filter deleted characters, it is the offset before them. The
     * rest is as in `correctStartOffset`.
     *
     * Where the filter deleted characters, the end of an empty range comes out
     * before its start. A tokenizer takes the start for both.
     *
     * @param offset - An offset in the filtered text, in bytes of UTF-8. One
     *   past the end is taken as the end.
     * @returns The offset in the text before the filter, in bytes of UTF-8.
     *   Throws for a number that is not an integer of 0 or more.
     */
    correctEndOffset: (offset: number) => number;
}
"#;

#[wasm_bindgen(module = "/js/tokens.js")]
extern "C" {
    /// `makeFilteredText` of `js/tokens.js`: the plain object of a filtered
    /// text with the table of [`offset_table`], which it keeps.
    #[wasm_bindgen(js_name = makeFilteredText)]
    fn make_filtered_text(text: &str, table: js_sys::Uint32Array) -> JsValue;
}

/// A character filter on its own.
///
/// It is applied to a text, or appended to a `TokenizerBuilder` in place of
/// its name. It cannot be changed after it is made, and one filter can be
/// used for any number of texts and builders.
#[wasm_bindgen]
#[derive(Clone)]
pub struct CharacterFilter {
    pub(crate) inner: Rc<CoreCharacterFilter>,
}

impl NamedArgument for CharacterFilter {
    const EXPECTED: &'static str = "kind must be a string or a CharacterFilter";
}

#[wasm_bindgen]
impl CharacterFilter {
    /// Makes a character filter.
    ///
    /// # Arguments
    ///
    /// * `kind` - The type of the filter, as
    ///   `TokenizerBuilder.appendCharacterFilter` takes it.
    /// * `args` - The arguments of the filter, an object; `null` or
    ///   `undefined` for none.
    ///
    /// # Returns
    ///
    /// The filter, or an error string for a type that is not a character filter
    /// and for arguments the filter cannot work with. Some mistakes, such as an
    /// argument that the filter does not know, are ignored with a warning in
    /// v7, and will be errors in v8.0.0.
    #[wasm_bindgen(constructor)]
    pub fn new(
        #[wasm_bindgen(unchecked_param_type = "string")] kind: JsValue,
        #[wasm_bindgen(unchecked_optional_param_type = "any")] args: Option<JsValue>,
    ) -> Result<CharacterFilter, JsValue> {
        let kind = string_arg("kind", &kind)?;
        let args = filter_args_from_js(args.unwrap_or_default())?;
        let inner = CoreCharacterFilter::new(&kind, &args)
            .map_err(|err| JsValue::from_str(&err.to_string()))?;
        Ok(Self {
            inner: Rc::new(inner),
        })
    }

    /// Applies the filter to a text.
    ///
    /// # Arguments
    ///
    /// * `text` - The text.
    ///
    /// # Returns
    ///
    /// The filtered text, a plain object that corrects offsets to `text`, or
    /// an error string.
    #[wasm_bindgen(unchecked_return_type = "FilteredText")]
    pub fn apply(
        &self,
        #[wasm_bindgen(unchecked_param_type = "string")] text: JsValue,
    ) -> Result<JsValue, JsValue> {
        let text = string_arg("text", &text)?;
        let filtered = self
            .inner
            .apply(&text)
            .map_err(|err| JsValue::from_str(&err.to_string()))?;
        let table = offset_table(&filtered, &text);
        Ok(make_filtered_text(
            filtered.text(),
            js_sys::Uint32Array::from(table.as_slice()),
        ))
    }

    /// Returns a handle sharing the filter of `filter`, for
    /// the arguments that take one and leave it usable; hidden from the
    /// TypeScript declarations.
    #[wasm_bindgen(js_name = "__copyOf", skip_typescript)]
    pub fn copy_of(filter: &CharacterFilter) -> CharacterFilter {
        filter.clone()
    }
}

/// The table `correctStartOffset` and `correctEndOffset` of a filtered text
/// read.
///
/// # Arguments
///
/// * `filtered` - The filtered text.
/// * `original` - The text before the filter.
///
/// # Returns
///
/// The length of the filtered text, and then three numbers for each entry of
/// [`CoreFilteredText::corrections`]: its offset in the filtered text, and
/// that offset in the text before the filter, for the start and for the end of
/// a token.
fn offset_table(filtered: &CoreFilteredText, original: &str) -> Vec<u32> {
    let corrections = filtered.corrections(original, OffsetUnit::Utf8);
    let mut table = Vec::with_capacity(1 + 3 * corrections.len());
    // On wasm32 a usize is 32 bits, so the offsets fit.
    table.push(filtered.text().len() as u32);
    for correction in corrections {
        table.push(correction.offset as u32);
        table.push(correction.start as u32);
        table.push(correction.end as u32);
    }
    table
}
