//! Character filters for preprocessing text.
//!
//! A filter is made and applied on its own, or appended to a
//! `Lindera\TokenizerBuilder`.
//!
//! # Examples
//!
//! ```php
//! $normalize = new Lindera\CharacterFilter('unicode_normalize', ['kind' => 'nfkc']);
//! $filtered = $normalize->apply('㍿の本');
//! echo $filtered->text, "\n"; // 株式会社の本
//! echo $filtered->correctEndOffset(12), "\n"; // 3, the end of ㍿
//! ```

use ext_php_rs::prelude::*;
use ext_php_rs::types::ZendHashTable;

use lindera_binding::{CoreCharacterFilter, CoreFilteredText};

use crate::convert::{filter_args, int_arg};
use crate::error::lindera_value_err;

/// A character filter on its own.
///
/// A filter does not change after it is made. One filter can be applied to
/// any number of texts, and appended to several builders.
#[php_class]
#[php(name = "Lindera\\CharacterFilter")]
pub struct PhpCharacterFilter {
    /// The inner lindera-binding character filter.
    pub inner: CoreCharacterFilter,
}

#[php_impl]
impl PhpCharacterFilter {
    /// Makes a character filter.
    ///
    /// # Arguments
    ///
    /// * `kind` - Type of character filter, as
    ///   `TokenizerBuilder::appendCharacterFilter()` takes it.
    /// * `args` - Optional associative array of filter arguments.
    ///
    /// # Returns
    ///
    /// The filter, a `ValueError` for a type that is not a character filter and
    /// for arguments it cannot work with, or a `TypeError` for an object or a
    /// non-finite float in `args`. Some mistakes, such as an argument that the
    /// filter does not know, are ignored with a warning in v7, and will be
    /// errors in v8.0.0.
    pub fn __construct(kind: String, args: Option<&ZendHashTable>) -> PhpResult<Self> {
        let inner =
            CoreCharacterFilter::new(&kind, &filter_args(args)?).map_err(lindera_value_err)?;
        Ok(Self { inner })
    }

    /// Applies the filter to a text.
    ///
    /// # Arguments
    ///
    /// * `text` - The text.
    ///
    /// # Returns
    ///
    /// A `FilteredText`: the filtered text, which corrects offsets to `text`.
    pub fn apply(&self, text: String) -> PhpResult<PhpFilteredText> {
        let inner = self.inner.apply(&text).map_err(lindera_value_err)?;
        Ok(PhpFilteredText { inner })
    }
}

/// What a character filter made of a text, with the offsets of that text.
#[php_class]
#[php(name = "Lindera\\FilteredText")]
pub struct PhpFilteredText {
    /// The inner lindera-binding filtered text.
    inner: CoreFilteredText,
}

#[php_impl]
impl PhpFilteredText {
    /// Returns the filtered text.
    ///
    /// # Returns
    ///
    /// The text.
    #[php(getter, change_case = "snake_case")]
    pub fn text(&self) -> &str {
        self.inner.text()
    }

    /// Returns where the start of a token of the filtered text is in the text
    /// before the filter, as a tokenizer with the filter corrects it. Exposed
    /// to PHP as `correctStartOffset`.
    ///
    /// Where the filter deleted characters, it is the offset after them, as the
    /// token starts after them, and `correctEndOffset` gives the one before them.
    /// Everywhere else the two give the same.
    ///
    /// Both offsets are in bytes of UTF-8, as `Token::$byte_start` is. After
    /// several character filters, correct an offset by the last one first.
    ///
    /// # Arguments
    ///
    /// * `offset` - The offset in `text`, 0 or more. One past the end is
    ///   taken as the end.
    ///
    /// # Returns
    ///
    /// The offset in the text before the filter, or a `ValueError` for a
    /// negative offset.
    pub fn correct_start_offset(&self, offset: i64) -> PhpResult<i64> {
        let offset: usize = int_arg("offset", offset)?;
        Ok(self.inner.correct_start_offset(offset) as i64)
    }

    /// Returns where the end of a token of the filtered text is in the text
    /// before the filter, as a tokenizer with the filter corrects it. Exposed
    /// to PHP as `correctEndOffset`.
    ///
    /// Where the filter deleted characters, it is the offset before them. The
    /// rest is as in `correctStartOffset`, for `Token::$byte_end`.
    ///
    /// Where the filter deleted characters, the end of an empty range comes out
    /// before its start. A tokenizer takes the start for both.
    ///
    /// # Arguments
    ///
    /// * `offset` - The offset in `text`, 0 or more. One past the end is
    ///   taken as the end.
    ///
    /// # Returns
    ///
    /// The offset in the text before the filter, or a `ValueError` for a
    /// negative offset.
    pub fn correct_end_offset(&self, offset: i64) -> PhpResult<i64> {
        let offset: usize = int_arg("offset", offset)?;
        Ok(self.inner.correct_end_offset(offset) as i64)
    }

    /// Returns a string representation.
    ///
    /// # Returns
    ///
    /// A string describing the filtered text.
    pub fn __to_string(&self) -> String {
        format!("FilteredText(text='{}')", self.inner.text())
    }
}
