//! Character filters for preprocessing text.
//!
//! A filter is made and applied on its own, or appended to a
//! `TokenizerBuilder`.
//!
//! # Examples
//!
//! ```python
//! normalize = lindera.CharacterFilter("unicode_normalize", {"kind": "nfkc"})
//! filtered = normalize.apply("㍿の本")
//! print(filtered.text)  # 株式会社の本
//! print(filtered.correct_end_offset(12))  # 3, the end of ㍿
//! ```

use pyo3::prelude::*;
use pyo3::types::PyDict;

use lindera_binding::{CoreCharacterFilter, CoreFilteredText};

use crate::error::to_py_error;
use crate::util::filter_args;

/// A character filter on its own.
///
/// A filter does not change after it is made. One filter can be applied to
/// any number of texts, also by several threads, and appended to several
/// builders.
#[pyclass(name = "CharacterFilter", frozen)]
pub struct PyCharacterFilter {
    pub inner: CoreCharacterFilter,
}

#[pymethods]
impl PyCharacterFilter {
    /// Makes a character filter.
    ///
    /// # Arguments
    ///
    /// * `kind` - Type of character filter, as
    ///   `TokenizerBuilder.append_character_filter` takes it.
    /// * `args` - Optional dictionary of filter arguments.
    ///
    /// # Returns
    ///
    /// The filter, or `ValueError` for a type that is not a character filter
    /// and for arguments it cannot work with, and `TypeError` or
    /// `OverflowError` for a value of `args` that cannot be converted. Some
    /// mistakes, such as an argument that the filter does not know, are ignored
    /// with a warning in v7, and will be errors in v8.0.0.
    #[new]
    #[pyo3(signature = (kind, args=None))]
    fn new(kind: &str, args: Option<&Bound<'_, PyDict>>) -> PyResult<Self> {
        let inner = CoreCharacterFilter::new(kind, &filter_args(args)?).map_err(to_py_error)?;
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
    #[pyo3(signature = (text))]
    fn apply(&self, text: &str) -> PyResult<PyFilteredText> {
        let inner = self.inner.apply(text).map_err(to_py_error)?;
        Ok(PyFilteredText { inner })
    }
}

/// What a character filter made of a text, with the offsets of that text.
#[pyclass(name = "FilteredText", frozen)]
pub struct PyFilteredText {
    inner: CoreFilteredText,
}

#[pymethods]
impl PyFilteredText {
    /// The filtered text.
    #[getter]
    fn text(&self) -> &str {
        self.inner.text()
    }

    /// Returns where the start of a token of the filtered text is in the text
    /// before the filter, as a tokenizer with the filter corrects it.
    ///
    /// Where the filter deleted characters, it is the offset after them, as the
    /// token starts after them, and `correct_end_offset` gives the one before them.
    /// Everywhere else the two give the same.
    ///
    /// Both offsets are in bytes of UTF-8, as `Token.byte_start` is. After
    /// several character filters, correct an offset by the last one first.
    ///
    /// # Arguments
    ///
    /// * `offset` - The offset in `text`. One past the end is taken as the
    ///   end.
    ///
    /// # Returns
    ///
    /// The offset in the text before the filter.
    #[pyo3(signature = (offset))]
    fn correct_start_offset(&self, offset: usize) -> usize {
        self.inner.correct_start_offset(offset)
    }

    /// Returns where the end of a token of the filtered text is in the text
    /// before the filter, as a tokenizer with the filter corrects it.
    ///
    /// Where the filter deleted characters, it is the offset before them. The
    /// rest is as in `correct_start_offset`, for `Token.byte_end`.
    ///
    /// Where the filter deleted characters, the end of an empty range comes out
    /// before its start. A tokenizer takes the start for both.
    ///
    /// # Arguments
    ///
    /// * `offset` - The offset in `text`. One past the end is taken as the
    ///   end.
    ///
    /// # Returns
    ///
    /// The offset in the text before the filter.
    #[pyo3(signature = (offset))]
    fn correct_end_offset(&self, offset: usize) -> usize {
        self.inner.correct_end_offset(offset)
    }

    /// Returns a string representation of the filtered text.
    fn __repr__(&self) -> String {
        format!("<FilteredText text='{}'>", self.inner.text())
    }
}

pub fn register(parent_module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = parent_module.py();
    let m = PyModule::new(py, "character_filter")?;
    m.add_class::<PyCharacterFilter>()?;
    m.add_class::<PyFilteredText>()?;
    parent_module.add_submodule(&m)?;
    Ok(())
}
