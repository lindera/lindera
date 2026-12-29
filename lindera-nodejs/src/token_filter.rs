//! The token filters as objects of their own (#1701).
//!
//! The work is done by [`lindera_binding::CoreTokenFilter`]; this module
//! only adds the napi wrappers. The tokens given are read by
//! `crate::token_arg`, and the filtered ones are made by
//! `crate::token_objects`.

use lindera_binding::CoreTokenFilter;
use napi::Env;

use crate::batch_parts::BatchValue;
use crate::dictionary::JsDictionary;
use crate::error::to_napi_error;
use crate::token_arg::TokensArg;
use crate::token_objects;
use crate::util::{JsonArg, NamedArgument, js_value_to_serde_value};

/// A token filter on its own.
///
/// It is applied to the tokens of a text, or appended to a
/// `TokenizerBuilder` in place of its name. It cannot be changed after it is
/// made, and one filter can be used for any number of texts and builders.
// The Rust name is `TokenFilter`, not `JsTokenFilter`: napi-rs also exports
// a class `JsX` with `js_name = "X"` as `JsX`.
#[napi]
pub struct TokenFilter {
    pub(crate) inner: CoreTokenFilter,
}

impl NamedArgument for TokenFilter {
    const EXPECTED: &'static str = "kind must be a string or a TokenFilter";
}

#[napi]
impl TokenFilter {
    /// Makes a token filter.
    ///
    /// # Arguments
    ///
    /// * `kind` - Type of token filter, as
    ///   `TokenizerBuilder.appendTokenFilter` takes it.
    /// * `args` - Optional filter arguments as a JSON-compatible object.
    ///
    /// # Returns
    ///
    /// The filter. Throws for a type that is not a token filter, for arguments
    /// it cannot work with, and for a file it cannot read, such as a dependency
    /// model. Some mistakes, such as an argument that the filter does not know,
    /// are ignored with a warning in v7, and will be errors in v8.0.0.
    #[napi(constructor, catch_unwind)]
    pub fn new(
        kind: String,
        #[napi(ts_arg_type = "any | undefined | null")] args: Option<JsonArg>,
    ) -> napi::Result<Self> {
        let args = js_value_to_serde_value(args.map(|args| args.0));
        let inner = CoreTokenFilter::new(&kind, &args).map_err(to_napi_error)?;
        Ok(Self { inner })
    }

    /// Applies the filter to the tokens of a text.
    ///
    /// # Arguments
    ///
    /// * `tokens` - The tokens, of a tokenizer or made by a program, in the
    ///   order of the text. They stay as they are.
    /// * `dictionary` - The `Dictionary` of the tokens. The filter reads its
    ///   schema, which names the details of a token, and its name; it does
    ///   not look a word up.
    ///
    /// # Returns
    ///
    /// The filtered tokens, as new objects. Throws for a token whose field is
    /// missing or has a wrong value, with a message that names the field, for
    /// a token that ends before its start or has the position length 0, and
    /// for tokens the filter refuses.
    #[napi(ts_return_type = "Array<Token>", catch_unwind)]
    pub fn apply(
        &self,
        env: Env,
        #[napi(ts_arg_type = "Array<TokenInit>")] tokens: TokensArg,
        dictionary: &JsDictionary,
    ) -> napi::Result<BatchValue> {
        let filtered = self
            .inner
            .apply(&tokens.0, &dictionary.inner)
            .map_err(to_napi_error)?;
        token_objects::drop_views(tokens.0.len(), tokens.0);
        // SAFETY: `env` is the environment of the current call.
        unsafe { token_objects::tokens(env.raw(), filtered) }.map(BatchValue::new)
    }
}
