//! Token filters for post-processing tokens.
//!
//! A filter is made and applied on its own, or appended to a
//! `Lindera::TokenizerBuilder`.
//!
//! # Examples
//!
//! ```ruby
//! dictionary = Lindera.load_dictionary('/path/to/lindera-ipadic')
//! tokenizer = Lindera::Tokenizer.new(dictionary)
//! stop_tags = Lindera::TokenFilter.new('japanese_stop_tags', { 'tags' => ['助詞,係助詞'] })
//! tokens = stop_tags.apply(tokenizer.tokenize('彼は本を読んだ。'), dictionary)
//! ```

use magnus::prelude::*;
use magnus::scan_args::scan_args;
use magnus::{Error, RArray, RHash, Ruby, TryConvert, Value, function, method};

use lindera_binding::{CoreTokenFilter, TokenView};

use crate::dictionary::RbDictionary;
use crate::error::to_magnus_error;
use crate::token::{RbToken, token_array};
use crate::util::filter_args;

/// A token filter on its own.
///
/// A filter does not change after it is made. One filter can be applied to
/// any number of arrays of tokens, and appended to several builders.
#[magnus::wrap(class = "Lindera::TokenFilter", free_immediately, size)]
pub struct RbTokenFilter {
    /// Inner lindera-binding token filter.
    pub inner: CoreTokenFilter,
}

impl RbTokenFilter {
    /// Makes a token filter: `TokenFilter.new(kind, args = nil)`.
    ///
    /// # Arguments
    ///
    /// * `ruby` - Ruby runtime handle (passed by magnus, not by the caller).
    /// * `args` - The Ruby arguments:
    ///   * `kind` - Type of token filter, as
    ///     `TokenizerBuilder#append_token_filter` takes it.
    ///   * `args` - Optional hash of filter arguments.
    ///
    /// # Returns
    ///
    /// The filter, a `RuntimeError` for a type that is not a token filter, for
    /// arguments it cannot work with and for a file it cannot read, such as a
    /// dependency model, an `ArgumentError` for a wrong number of arguments, or
    /// a `TypeError` for a value of `args` that cannot be converted. Some
    /// mistakes, such as an argument that the filter does not know, are ignored
    /// with a warning in v7, and will be errors in v8.0.0.
    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let args = scan_args::<(String,), (Option<Option<RHash>>,), (), (), (), ()>(args)?;
        let (kind,) = args.required;
        let (filter_arguments,) = args.optional;
        let filter_arguments = filter_args(ruby, filter_arguments.flatten())?;
        let inner = CoreTokenFilter::new(&kind, &filter_arguments)
            .map_err(|err| to_magnus_error(ruby, err.to_string()))?;
        Ok(Self { inner })
    }

    /// Applies the filter to the tokens of a text.
    ///
    /// # Arguments
    ///
    /// * `ruby` - Ruby runtime handle (passed by magnus, not by the caller).
    /// * `rb_self` - The filter.
    /// * `tokens` - An array of `Token` objects, of a tokenizer or made by a
    ///   program, in the order of the text. They stay as they are.
    /// * `dictionary` - The `Dictionary` of the tokens. The filter reads its
    ///   schema, which names the details of a token, and its name; it does
    ///   not look a word up.
    ///
    /// # Returns
    ///
    /// An array with the filtered tokens, new `Token` objects, a `TypeError`
    /// for something else than an array of tokens and a dictionary, or a
    /// `RuntimeError` for a token that ends before its start or has the
    /// position length 0, and for tokens the filter refuses.
    fn apply(
        ruby: &Ruby,
        rb_self: &Self,
        tokens: RArray,
        dictionary: &RbDictionary,
    ) -> Result<RArray, Error> {
        // The views are borrowed from the tokens in the array. No Ruby code
        // runs and no Ruby object is made while they are, so neither the
        // garbage collector nor another thread can take a token away.
        let mut views: Vec<&TokenView> = Vec::with_capacity(tokens.len());
        for (index, value) in tokens.into_iter().enumerate() {
            let token = <&RbToken>::try_convert(value).map_err(|_| {
                Error::new(
                    ruby.exception_type_error(),
                    // SAFETY: the name is copied before Ruby runs again.
                    format!("tokens[{index}] must be a Lindera::Token, got {}", unsafe {
                        value.classname()
                    }),
                )
            })?;
            views.push(token.view());
        }
        let filtered = rb_self
            .inner
            .apply(&views, &dictionary.inner)
            .map_err(|err| to_magnus_error(ruby, err.to_string()))?;
        token_array(ruby, filtered)
    }
}

/// Defines the TokenFilter class in the given Ruby module.
///
/// # Arguments
///
/// * `ruby` - Ruby runtime handle.
/// * `module` - Parent Ruby module.
///
/// # Returns
///
/// `Ok(())` on success, or a Magnus `Error` on failure.
pub fn define(ruby: &Ruby, module: &magnus::RModule) -> Result<(), Error> {
    let filter_class = module.define_class("TokenFilter", ruby.class_object())?;
    filter_class.define_singleton_method("new", function!(RbTokenFilter::new, -1))?;
    filter_class.define_method("apply", method!(RbTokenFilter::apply, 2))?;

    Ok(())
}
