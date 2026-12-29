//! Token filters for post-processing tokens.
//!
//! A filter is made and applied on its own, or appended to a
//! `Lindera\TokenizerBuilder`.
//!
//! # Examples
//!
//! ```php
//! $dictionary = Lindera\Dictionary::load('/path/to/lindera-ipadic');
//! $tokenizer = new Lindera\Tokenizer($dictionary);
//! $stopTags = new Lindera\TokenFilter('japanese_stop_tags', ['tags' => ['助詞,係助詞']]);
//! $tokens = $stopTags->apply($tokenizer->tokenize('彼は本を読んだ。'), $dictionary);
//! ```

use ext_php_rs::error::Error;
use ext_php_rs::prelude::*;
use ext_php_rs::types::ZendHashTable;

use lindera_binding::{CoreTokenFilter, TokenView};

use crate::convert::{filter_args, type_name};
use crate::dictionary::PhpDictionary;
use crate::error::{lindera_type_err, lindera_value_err};
use crate::token::PhpToken;

/// A token filter on its own.
///
/// A filter does not change after it is made. One filter can be applied to
/// any number of arrays of tokens, and appended to several builders.
#[php_class]
#[php(name = "Lindera\\TokenFilter")]
pub struct PhpTokenFilter {
    /// The inner lindera-binding token filter.
    pub inner: CoreTokenFilter,
}

#[php_impl]
impl PhpTokenFilter {
    /// Makes a token filter.
    ///
    /// # Arguments
    ///
    /// * `kind` - Type of token filter, as
    ///   `TokenizerBuilder::appendTokenFilter()` takes it.
    /// * `args` - Optional associative array of filter arguments.
    ///
    /// # Returns
    ///
    /// The filter, a `ValueError` for a type that is not a token filter, for
    /// arguments it cannot work with and for a file it cannot read, such as a
    /// dependency model, or a `TypeError` for an object or a non-finite float
    /// in `args`. Some mistakes, such as an argument that the filter does not
    /// know, are ignored with a warning in v7, and will be errors in v8.0.0.
    pub fn __construct(kind: String, args: Option<&ZendHashTable>) -> PhpResult<Self> {
        let inner = CoreTokenFilter::new(&kind, &filter_args(args)?).map_err(lindera_value_err)?;
        Ok(Self { inner })
    }

    /// Applies the filter to the tokens of a text.
    ///
    /// # Arguments
    ///
    /// * `tokens` - An array of `Token` objects, of a tokenizer or made by a
    ///   program, in the order of the text. Its keys are not read, and the
    ///   tokens stay as they are.
    /// * `dictionary` - The `Dictionary` of the tokens. The filter reads its
    ///   schema, which names the details of a token, and its name; it does
    ///   not look a word up.
    ///
    /// # Returns
    ///
    /// A list of the filtered tokens, new `Token` objects, a `TypeError` for
    /// something else than an array of tokens and a dictionary, or a
    /// `ValueError` for a token that ends before its start or has the
    /// position length 0, and for tokens the filter refuses.
    pub fn apply(
        &self,
        tokens: &ZendHashTable,
        dictionary: &PhpDictionary,
    ) -> PhpResult<Vec<PhpToken>> {
        let mut objects: Vec<ClassRef<PhpToken>> = Vec::with_capacity(tokens.len());
        for (key, value) in tokens {
            objects.push(value.try_extract().map_err(|error| match error {
                Error::Borrow(_) => PhpException::from(error),
                _ => lindera_type_err(format!(
                    "tokens[{key}] must be a Lindera\\Token, got {}",
                    type_name(value)
                )),
            })?);
        }
        let views: Vec<&TokenView> = objects.iter().map(|token| token.view()).collect();
        let filtered = self
            .inner
            .apply(&views, &dictionary.inner)
            .map_err(lindera_value_err)?;
        Ok(filtered.into_iter().map(PhpToken::from_view).collect())
    }
}
