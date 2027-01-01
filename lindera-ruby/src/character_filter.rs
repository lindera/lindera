//! Character filters for preprocessing text.
//!
//! A filter is made and applied on its own, or appended to a
//! `Lindera::TokenizerBuilder`.
//!
//! # Examples
//!
//! ```ruby
//! normalize = Lindera::CharacterFilter.new('unicode_normalize', { 'kind' => 'nfkc' })
//! filtered = normalize.apply('㍿の本')
//! puts filtered.text # 株式会社の本
//! puts filtered.correct_end_offset(12) # 3, the end of ㍿
//! ```

use magnus::prelude::*;
use magnus::scan_args::scan_args;
use magnus::{Error, Integer, RHash, RString, Ruby, Value, function, method};

use lindera_binding::{CoreCharacterFilter, CoreFilteredText};

use crate::error::to_magnus_error;
use crate::util::{filter_args, integer_arg};

/// A character filter on its own.
///
/// A filter does not change after it is made. One filter can be applied to
/// any number of texts, and appended to several builders.
#[magnus::wrap(class = "Lindera::CharacterFilter", free_immediately, size)]
pub struct RbCharacterFilter {
    /// Inner lindera-binding character filter.
    pub inner: CoreCharacterFilter,
}

impl RbCharacterFilter {
    /// Makes a character filter: `CharacterFilter.new(kind, args = nil)`.
    ///
    /// # Arguments
    ///
    /// * `ruby` - Ruby runtime handle (passed by magnus, not by the caller).
    /// * `args` - The Ruby arguments:
    ///   * `kind` - Type of character filter, as
    ///     `TokenizerBuilder#append_character_filter` takes it.
    ///   * `args` - Optional hash of filter arguments.
    ///
    /// # Returns
    ///
    /// The filter, a `RuntimeError` for a type that is not a character filter
    /// and for arguments it cannot work with, an `ArgumentError` for a wrong
    /// number of arguments, or a `TypeError` for a value of `args` that cannot
    /// be converted. Some mistakes, such as an argument that the filter does
    /// not know, are ignored with a warning in v7, and will be errors in
    /// v8.0.0.
    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let args = scan_args::<(String,), (Option<Option<RHash>>,), (), (), (), ()>(args)?;
        let (kind,) = args.required;
        let (filter_arguments,) = args.optional;
        let filter_arguments = filter_args(ruby, filter_arguments.flatten())?;
        let inner = CoreCharacterFilter::new(&kind, &filter_arguments)
            .map_err(|err| to_magnus_error(ruby, err.to_string()))?;
        Ok(Self { inner })
    }

    /// Applies the filter to a text.
    ///
    /// # Arguments
    ///
    /// * `ruby` - Ruby runtime handle (passed by magnus, not by the caller).
    /// * `rb_self` - The filter.
    /// * `text` - The text.
    ///
    /// # Returns
    ///
    /// A `FilteredText`: the filtered text, which corrects offsets to `text`.
    fn apply(ruby: &Ruby, rb_self: &Self, text: String) -> Result<RbFilteredText, Error> {
        let inner = rb_self
            .inner
            .apply(&text)
            .map_err(|err| to_magnus_error(ruby, err.to_string()))?;
        Ok(RbFilteredText { inner })
    }
}

/// What a character filter made of a text, with the offsets of that text.
#[magnus::wrap(class = "Lindera::FilteredText", free_immediately, size)]
pub struct RbFilteredText {
    /// Inner lindera-binding filtered text.
    inner: CoreFilteredText,
}

impl RbFilteredText {
    /// Returns the filtered text.
    ///
    /// # Arguments
    ///
    /// * `ruby` - Ruby runtime handle (passed by magnus, not by the caller).
    /// * `rb_self` - The filtered text.
    ///
    /// # Returns
    ///
    /// A new String.
    fn text(ruby: &Ruby, rb_self: &Self) -> RString {
        ruby.str_new(rb_self.inner.text())
    }

    /// Returns where the start of a token of the filtered text is in the text
    /// before the filter, as a tokenizer with the filter corrects it.
    ///
    /// Where the filter deleted characters, it is the offset after them, as the
    /// token starts after them, and `correct_end_offset` gives the one before them.
    /// Everywhere else the two give the same.
    ///
    /// Both offsets are in bytes of UTF-8, as `Token#byte_start` is. After
    /// several character filters, correct an offset by the last one first.
    ///
    /// # Arguments
    ///
    /// * `ruby` - Ruby runtime handle (passed by magnus, not by the caller).
    /// * `rb_self` - The filtered text.
    /// * `offset` - The offset in `text`, 0 or more. One past the end is
    ///   taken as the end.
    ///
    /// # Returns
    ///
    /// The offset in the text before the filter, or a `RangeError` for an
    /// offset that is negative or larger than a `usize` holds.
    fn correct_start_offset(ruby: &Ruby, rb_self: &Self, offset: Integer) -> Result<usize, Error> {
        let offset = integer_arg(ruby, "offset", offset)?;
        Ok(rb_self.inner.correct_start_offset(offset))
    }

    /// Returns where the end of a token of the filtered text is in the text
    /// before the filter, as a tokenizer with the filter corrects it.
    ///
    /// Where the filter deleted characters, it is the offset before them. The
    /// rest is as in `correct_start_offset`, for `Token#byte_end`.
    ///
    /// Where the filter deleted characters, the end of an empty range comes out
    /// before its start. A tokenizer takes the start for both.
    ///
    /// # Arguments
    ///
    /// * `ruby` - Ruby runtime handle (passed by magnus, not by the caller).
    /// * `rb_self` - The filtered text.
    /// * `offset` - The offset in `text`, 0 or more. One past the end is
    ///   taken as the end.
    ///
    /// # Returns
    ///
    /// The offset in the text before the filter, or a `RangeError` for an
    /// offset that is negative or larger than a `usize` holds.
    fn correct_end_offset(ruby: &Ruby, rb_self: &Self, offset: Integer) -> Result<usize, Error> {
        let offset = integer_arg(ruby, "offset", offset)?;
        Ok(rb_self.inner.correct_end_offset(offset))
    }

    /// Returns the inspect representation of the filtered text.
    fn inspect(&self) -> String {
        format!("#<Lindera::FilteredText text='{}'>", self.inner.text())
    }
}

/// Defines the CharacterFilter and FilteredText classes in the given Ruby
/// module.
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
    let filter_class = module.define_class("CharacterFilter", ruby.class_object())?;
    filter_class.define_singleton_method("new", function!(RbCharacterFilter::new, -1))?;
    filter_class.define_method("apply", method!(RbCharacterFilter::apply, 1))?;

    let text_class = module.define_class("FilteredText", ruby.class_object())?;
    // magnus undefines the allocator only when the class first wraps a
    // value, so until then `new` would return an empty object (#1775).
    text_class.undef_default_alloc_func();
    text_class.define_method("text", method!(RbFilteredText::text, 0))?;
    text_class.define_method(
        "correct_start_offset",
        method!(RbFilteredText::correct_start_offset, 1),
    )?;
    text_class.define_method(
        "correct_end_offset",
        method!(RbFilteredText::correct_end_offset, 1),
    )?;
    text_class.define_method("inspect", method!(RbFilteredText::inspect, 0))?;

    Ok(())
}
