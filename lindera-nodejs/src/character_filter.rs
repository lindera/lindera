//! The character filters as objects of their own (#1701).
//!
//! The work is done by [`lindera_binding::CoreCharacterFilter`]; this module
//! only adds the napi wrappers.
//!
//! A filtered text crosses into JavaScript as a plain object, for the reason
//! a token does (`crate::token`): an instance of a class per text would hold
//! its native memory until the event loop runs. The table that corrects the
//! offsets is a typed array of the JavaScript heap, which the function
//! `correctOffset` of the object is bound to.

use lindera_binding::filter::OffsetUnit;
use lindera_binding::{CoreCharacterFilter, CoreFilteredText};
use napi::bindgen_prelude::{FromNapiValue, Function, FunctionRef, This, Uint32ArraySlice};
use napi::{Env, JsValue};

use crate::error::to_napi_error;
use crate::util::{JsonArg, NamedArgument, integer_arg, js_value_to_serde_value};

/// A character filter on its own.
///
/// It is applied to a text, or appended to a `TokenizerBuilder` in place of
/// its name. It cannot be changed after it is made, and one filter can be
/// used for any number of texts and builders.
// The Rust name is `CharacterFilter`, not `JsCharacterFilter`: napi-rs also
// exports a class `JsX` with `js_name = "X"` as `JsX`.
#[napi]
pub struct CharacterFilter {
    pub(crate) inner: CoreCharacterFilter,
    /// [`corrected_offset`], which every filtered text binds to its table.
    /// A function made for each text would keep native memory until the
    /// event loop runs, as an instance of a class does.
    correct_offset: FunctionRef<f64, u32>,
}

impl NamedArgument for CharacterFilter {
    const EXPECTED: &'static str = "kind must be a string or a CharacterFilter";
}

#[napi]
impl CharacterFilter {
    /// Makes a character filter.
    ///
    /// # Arguments
    ///
    /// * `kind` - Type of character filter, as
    ///   `TokenizerBuilder.appendCharacterFilter` takes it.
    /// * `args` - Optional filter arguments as a JSON-compatible object.
    ///
    /// # Returns
    ///
    /// The filter. Throws for a type that is not a character filter and for
    /// arguments it does not take.
    #[napi(constructor, catch_unwind)]
    pub fn new(
        env: Env,
        kind: String,
        #[napi(ts_arg_type = "any | undefined | null")] args: Option<JsonArg>,
    ) -> napi::Result<Self> {
        let args = js_value_to_serde_value(args.map(|args| args.0));
        let inner = CoreCharacterFilter::new(&kind, &args).map_err(to_napi_error)?;
        let correct_offset = env
            .create_function("correctOffset", corrected_offset_c_callback)?
            .create_ref()?;
        Ok(Self {
            inner,
            correct_offset,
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
    /// The filtered text, which corrects offsets to `text`.
    #[napi(catch_unwind)]
    pub fn apply<'env>(&self, env: &'env Env, text: String) -> napi::Result<FilteredText<'env>> {
        let filtered = self.inner.apply(&text).map_err(to_napi_error)?;
        let table = Uint32ArraySlice::copy_from(env, offset_table(&filtered, &text))?;
        let correct_offset = self.correct_offset.borrow_back(env)?;
        let bound = correct_offset.bind(table)?;
        Ok(FilteredText {
            text: filtered.text().to_string(),
            // SAFETY: the bound function is a handle of the current call,
            // whose environment is `env`.
            correct_offset: unsafe { Function::from_napi_value(env.raw(), bound.value().value)? },
        })
    }
}

/// What a character filter made of a text, with the offsets of that text.
#[napi(object, object_from_js = false)]
pub struct FilteredText<'env> {
    /// The filtered text.
    pub text: String,
    /// Corrects an offset, such as `byteStart` or `byteEnd` of a token of
    /// the filtered text.
    ///
    /// # Arguments
    ///
    /// * `offset` - An offset in the filtered text, in bytes of UTF-8. One
    ///   past the end is taken as the end.
    ///
    /// # Returns
    ///
    /// The offset in the text before the filter, in bytes of UTF-8. Throws,
    /// with code `InvalidArg`, for a number that is not an integer of 0 or
    /// more.
    #[napi(ts_type = "(offset: number) => number")]
    pub correct_offset: Function<'env, f64, u32>,
}

/// The table [`corrected_offset`] is bound to.
///
/// # Arguments
///
/// * `filtered` - The filtered text.
/// * `original` - The text before the filter.
///
/// # Returns
///
/// The length of the filtered text, and then two numbers for each entry of
/// [`CoreFilteredText::corrections`]: its offset in the filtered text, and
/// that offset in the text before the filter.
fn offset_table(filtered: &CoreFilteredText, original: &str) -> Vec<u32> {
    let corrections = filtered.corrections(original, OffsetUnit::Utf8);
    let mut table = Vec::with_capacity(1 + 2 * corrections.len());
    table.push(filtered.text().len() as u32);
    for correction in corrections {
        table.push(correction.offset as u32);
        table.push(correction.start as u32);
    }
    table
}

/// Corrects an offset with a table of [`offset_table`].
///
/// # Arguments
///
/// * `table` - The table.
/// * `offset` - An offset in the filtered text.
///
/// # Returns
///
/// The offset in the text before the filter.
fn correct_in(table: &[u32], offset: u32) -> u32 {
    let Some((&length, entries)) = table.split_first() else {
        return offset;
    };
    let offset = offset.min(length);
    let (entries, _) = entries.as_chunks::<2>();
    let after = entries.partition_point(|[from, _]| *from <= offset);
    match after.checked_sub(1).map(|last| entries[last]) {
        Some([from, corrected]) => corrected + (offset - from),
        None => offset,
    }
}

/// The function `correctOffset` of a [`FilteredText`], which is bound to its
/// table: `this` is not the object, so the function also works on its own.
#[napi(no_export, catch_unwind)]
fn corrected_offset(table: This<Uint32ArraySlice>, offset: f64) -> napi::Result<u32> {
    Ok(correct_in(&table, integer_arg("offset", offset)?))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// The table gives every offset what the filtered text of the core
    /// gives, also past the end, and stays small where nothing changed.
    #[test]
    fn test_the_table_corrects_as_the_core_does() {
        let nfkc = match CoreCharacterFilter::new("unicode_normalize", &json!({"kind": "nfkc"})) {
            Ok(filter) => filter,
            Err(err) => panic!("no filter: {err}"),
        };
        for text in ["", "の本", "㍿の本", "本㍿の㍑ＡＢＣ、ﾘﾝｺﾞ"] {
            let filtered = match nfkc.apply(text) {
                Ok(filtered) => filtered,
                Err(err) => panic!("{text}: {err}"),
            };
            let table = offset_table(&filtered, text);
            if filtered.text() == text {
                assert_eq!(table, [text.len() as u32, 0, 0]);
            }
            for offset in 0..filtered.text().len() + 5 {
                assert_eq!(
                    correct_in(&table, offset as u32) as usize,
                    filtered.correct_offset(offset),
                    "{text} at {offset}"
                );
            }
        }
    }
}
