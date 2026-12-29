//! The character filters as objects of their own (#1701).
//!
//! The work is done by [`lindera_binding::CoreCharacterFilter`]; this module
//! only adds the napi wrappers.
//!
//! A filtered text crosses into JavaScript as a plain object, for the reason
//! a token does (`crate::token`): an instance of a class per text would hold
//! its native memory until the event loop runs. The table that corrects the
//! offsets is a typed array of the JavaScript heap, which the functions
//! `correctStartOffset` and `correctEndOffset` of the object are bound to.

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
    /// [`corrected_start_offset`], which every filtered text binds to its
    /// table. A function made for each text would keep native memory until
    /// the event loop runs, as an instance of a class does.
    correct_start_offset: FunctionRef<f64, u32>,
    /// The same for [`corrected_end_offset`].
    correct_end_offset: FunctionRef<f64, u32>,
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
    /// arguments it cannot work with. Some mistakes, such as an argument that
    /// the filter does not know, are ignored with a warning in v7, and will be
    /// errors in v8.0.0.
    #[napi(constructor, catch_unwind)]
    pub fn new(
        env: Env,
        kind: String,
        #[napi(ts_arg_type = "any | undefined | null")] args: Option<JsonArg>,
    ) -> napi::Result<Self> {
        let args = js_value_to_serde_value(args.map(|args| args.0));
        let inner = CoreCharacterFilter::new(&kind, &args).map_err(to_napi_error)?;
        let correct_start_offset = env
            .create_function("correctStartOffset", corrected_start_offset_c_callback)?
            .create_ref()?;
        let correct_end_offset = env
            .create_function("correctEndOffset", corrected_end_offset_c_callback)?
            .create_ref()?;
        Ok(Self {
            inner,
            correct_start_offset,
            correct_end_offset,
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
        let bind = |function: &FunctionRef<f64, u32>| -> napi::Result<Function<'env, f64, u32>> {
            let function = function.borrow_back(env)?;
            let bound = function.bind(table)?;
            // SAFETY: the bound function is a handle of the current call,
            // whose environment is `env`.
            unsafe { Function::from_napi_value(env.raw(), bound.value().value) }
        };
        Ok(FilteredText {
            text: filtered.text().to_string(),
            correct_start_offset: bind(&self.correct_start_offset)?,
            correct_end_offset: bind(&self.correct_end_offset)?,
        })
    }
}

/// What a character filter made of a text, with the offsets of that text.
#[napi(object, object_from_js = false)]
pub struct FilteredText<'env> {
    /// The filtered text.
    pub text: String,
    /// Corrects the start of a token of the filtered text, such as its
    /// `byteStart`.
    ///
    /// Where the filter deleted characters, it is the offset after them, as
    /// the token starts after them, and `correctEndOffset` gives the one
    /// before them. Everywhere else the two give the same.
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
    pub correct_start_offset: Function<'env, f64, u32>,
    /// Corrects the end of a token of the filtered text, such as its
    /// `byteEnd`.
    ///
    /// Where the filter deleted characters, it is the offset before them.
    /// The rest is as in `correctStartOffset`.
    ///
    /// Where the filter deleted characters, the end of an empty range comes
    /// out before its start. A tokenizer takes the start for both.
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
    pub correct_end_offset: Function<'env, f64, u32>,
}

/// The numbers of an entry of a table of [`offset_table`].
const ENTRY: usize = 3;

/// The table [`corrected_start_offset`] and [`corrected_end_offset`] are bound
/// to.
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
    let mut table = Vec::with_capacity(1 + ENTRY * corrections.len());
    table.push(filtered.text().len() as u32);
    for correction in corrections {
        table.push(correction.offset as u32);
        table.push(correction.start as u32);
        table.push(correction.end as u32);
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
/// The offset in the text before the filter, for the start and for the end of
/// a token.
fn correct_in(table: &[u32], offset: u32) -> (u32, u32) {
    let Some((&length, entries)) = table.split_first() else {
        return (offset, offset);
    };
    let offset = offset.min(length);
    let (entries, _) = entries.as_chunks::<ENTRY>();
    let after = entries.partition_point(|[from, ..]| *from <= offset);
    match after.checked_sub(1).map(|last| entries[last]) {
        Some([from, start, end]) => (start + (offset - from), end + (offset - from)),
        None => (offset, offset),
    }
}

/// The function `correctStartOffset` of a [`FilteredText`], which is bound to
/// its table: `this` is not the object, so the function also works on its own.
#[napi(no_export, catch_unwind)]
fn corrected_start_offset(table: This<Uint32ArraySlice>, offset: f64) -> napi::Result<u32> {
    Ok(correct_in(&table, integer_arg("offset", offset)?).0)
}

/// The function `correctEndOffset`, as [`corrected_start_offset`].
#[napi(no_export, catch_unwind)]
fn corrected_end_offset(table: This<Uint32ArraySlice>, offset: f64) -> napi::Result<u32> {
    Ok(correct_in(&table, integer_arg("offset", offset)?).1)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// The table gives every offset what the filtered text of the core
    /// gives, also past the end, and stays small where nothing changed.
    #[test]
    fn test_the_table_corrects_as_the_core_does() {
        for (kind, args) in [
            ("unicode_normalize", json!({"kind": "nfkc"})),
            ("regex", json!({"pattern": "[本、]+", "replacement": ""})),
        ] {
            let filter = match CoreCharacterFilter::new(kind, &args) {
                Ok(filter) => filter,
                Err(err) => panic!("no filter: {err}"),
            };
            for text in ["", "の", "㍿の本", "本㍿の㍑ＡＢＣ、ﾘﾝｺﾞ"] {
                let filtered = match filter.apply(text) {
                    Ok(filtered) => filtered,
                    Err(err) => panic!("{text}: {err}"),
                };
                let table = offset_table(&filtered, text);
                if filtered.text() == text {
                    assert_eq!(table, [text.len() as u32, 0, 0, 0]);
                }
                for offset in 0..filtered.text().len() + 5 {
                    let (start, end) = correct_in(&table, offset as u32);
                    assert_eq!(
                        (start as usize, end as usize),
                        (
                            filtered.correct_start_offset(offset),
                            filtered.correct_end_offset(offset)
                        ),
                        "{kind}: {text} at {offset}"
                    );
                }
            }
        }
    }
}
