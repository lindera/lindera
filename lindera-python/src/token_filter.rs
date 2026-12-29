//! Token filters for post-processing tokens.
//!
//! A filter is made and applied on its own, or appended to a
//! `TokenizerBuilder`.
//!
//! # Examples
//!
//! ```python
//! dictionary = lindera.load_dictionary("/path/to/lindera-ipadic")
//! tokenizer = lindera.Tokenizer(dictionary)
//! stop_tags = lindera.TokenFilter("japanese_stop_tags", {"tags": ["助詞,係助詞"]})
//! tokens = stop_tags.apply(tokenizer.tokenize("彼は本を読んだ。"), dictionary)
//! ```

use pyo3::prelude::*;
use pyo3::types::PyDict;

use lindera_binding::{CoreTokenFilter, TokenView};

use crate::dictionary::PyDictionary;
use crate::error::to_py_error;
use crate::token::PyToken;
use crate::util::filter_args;

/// A token filter on its own.
///
/// A filter does not change after it is made. One filter can be applied to
/// any number of lists of tokens, also by several threads, and appended to
/// several builders.
#[pyclass(name = "TokenFilter", frozen)]
pub struct PyTokenFilter {
    pub inner: CoreTokenFilter,
}

#[pymethods]
impl PyTokenFilter {
    /// Makes a token filter.
    ///
    /// # Arguments
    ///
    /// * `kind` - Type of token filter, as
    ///   `TokenizerBuilder.append_token_filter` takes it.
    /// * `args` - Optional dictionary of filter arguments.
    ///
    /// # Returns
    ///
    /// The filter, or `ValueError` for a type that is not a token filter and
    /// for arguments it cannot work with, `IOError` for a file it cannot read,
    /// such as a dependency model, and `TypeError` or `OverflowError` for a
    /// value of `args` that cannot be converted. Some mistakes, such as an
    /// argument that the filter does not know, are ignored with a warning in
    /// v7, and will be errors in v8.0.0.
    #[new]
    #[pyo3(signature = (kind, args=None))]
    fn new(kind: &str, args: Option<&Bound<'_, PyDict>>) -> PyResult<Self> {
        let inner = CoreTokenFilter::new(kind, &filter_args(args)?).map_err(to_py_error)?;
        Ok(Self { inner })
    }

    /// Applies the filter to the tokens of a text.
    ///
    /// # Arguments
    ///
    /// * `tokens` - A list of `Token` objects, of a tokenizer or made by a
    ///   program, in the order of the text. They stay as they are.
    /// * `dictionary` - The `Dictionary` of the tokens. The filter reads its
    ///   schema, which names the details of a token, and its name; it does
    ///   not look a word up.
    ///
    /// # Returns
    ///
    /// A list with the filtered tokens, new `Token` objects, or `ValueError`
    /// for a token that ends before its start or has the position length 0,
    /// and for tokens the filter refuses.
    #[pyo3(signature = (tokens, dictionary))]
    fn apply(
        &self,
        tokens: Vec<PyRef<'_, PyToken>>,
        dictionary: PyRef<'_, PyDictionary>,
    ) -> PyResult<Vec<PyToken>> {
        let views: Vec<&TokenView> = tokens.iter().map(|token| token.view()).collect();
        let filtered = self
            .inner
            .apply(&views, &dictionary.inner)
            .map_err(to_py_error)?;
        Ok(filtered.into_iter().map(PyToken::from_view).collect())
    }
}

pub fn register(parent_module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = parent_module.py();
    let m = PyModule::new(py, "token_filter")?;
    m.add_class::<PyTokenFilter>()?;
    parent_module.add_submodule(&m)?;
    Ok(())
}
