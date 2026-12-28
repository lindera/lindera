//! Tokenizer implementation for morphological analysis.
//!
//! This module provides a builder pattern for creating tokenizers and the tokenizer itself.
//! The build-flow orchestration is delegated to
//! [`lindera_binding::CoreTokenizerBuilder`] / [`lindera_binding::CoreTokenizer`];
//! this module only adds the PyO3 wrappers and the PyDict-to-JSON conversion.
//!
//! # Examples
//!
//! ```python
//! # Create a tokenizer with custom configuration
//! tokenizer = (lindera.TokenizerBuilder()
//!     .set_mode(lindera.Mode.normal())
//!     .append_token_filter("japanese_stop_tags", {"tags": ["助詞"]})
//!     .build())
//!
//! # Tokenize text
//! tokens = tokenizer.tokenize("すもももももももものうち")
//! ```

use std::num::NonZeroUsize;
use std::path::Path;

use pyo3::exceptions::{PyOverflowError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::PyDict;

use lindera_binding::argument::{Positive, integer_argument_message};
use lindera_binding::{CoreTokenizer, CoreTokenizerBuilder};

use crate::character_filter::PyCharacterFilter;
use crate::dictionary::{PyDictionary, PyUserDictionary};
use crate::error::to_py_error;
use crate::mode::PyMode;
use crate::token::PyToken;
use crate::token_filter::PyTokenFilter;
use crate::util::{NameOr, filter_args, no_filter_args, pyany_to_value, pydict_to_value};

/// Converts a `set_space_penalty` argument into the JSON value the core
/// expects.
///
/// Only `None` becomes JSON `null`, which restores the dictionary default.
/// The generic converter also turns a non-finite float into `null` and raises
/// `OverflowError` for an integer beyond `i64`; both are rejected here with
/// `ValueError`, like every other value the core does not accept.
///
/// # Arguments
///
/// * `value` - The Python value passed to `set_space_penalty`.
///
/// # Returns
///
/// The JSON value to hand to `CoreTokenizerBuilder::set_space_penalty`.
///
/// # Errors
///
/// Raises `ValueError` for a non-finite float or an out-of-range integer
/// anywhere in `value`, and `TypeError` for an object with no JSON
/// equivalent.
fn space_penalty_value(value: &Bound<'_, PyAny>) -> PyResult<serde_json::Value> {
    if value.is_none() {
        return Ok(serde_json::Value::Null);
    }
    let json = pyany_to_value(value).map_err(|err| {
        if err.is_instance_of::<PyOverflowError>(value.py()) {
            PyValueError::new_err(format!("invalid space_penalty: {err}"))
        } else {
            err
        }
    })?;
    if json.is_null() {
        return Err(PyValueError::new_err(format!(
            "space_penalty must be None, a bool or a dict with \"rules\", got {value}"
        )));
    }
    Ok(json)
}

/// Builder for creating a `Tokenizer` with custom configuration.
///
/// The builder pattern allows for fluent configuration of tokenizer parameters including
/// dictionaries, modes, and filter pipelines.
///
/// # Examples
///
/// ```python
/// builder = lindera.TokenizerBuilder()
/// builder.set_mode(lindera.Mode.normal())
/// builder.set_dictionary("/path/to/dict")
/// tokenizer = builder.build()
/// ```
#[pyclass(name = "TokenizerBuilder")]
pub struct PyTokenizerBuilder {
    pub inner: CoreTokenizerBuilder,
}

#[pymethods]
impl PyTokenizerBuilder {
    /// Creates a new `TokenizerBuilder` with the default configuration, or with that of
    /// the file that the environment variable `LINDERA_CONFIG_FILE` names. A
    /// library should use `from_config`, which does not read the environment.
    ///
    /// # Returns
    ///
    /// A new instance of `TokenizerBuilder`.
    ///
    /// # Errors
    ///
    /// Returns an error if the configuration file cannot be read.
    #[new]
    #[pyo3(signature = ())]
    fn new() -> PyResult<Self> {
        let inner = CoreTokenizerBuilder::new().map_err(to_py_error)?;
        Ok(Self { inner })
    }

    /// Loads configuration from a file: `TokenizerBuilder.from_file(path)`.
    ///
    /// # Arguments
    ///
    /// * `file_path` - Path to the configuration file.
    ///
    /// # Returns
    ///
    /// A new `TokenizerBuilder` with the loaded configuration.
    #[staticmethod]
    #[pyo3(signature = (file_path))]
    fn from_file(file_path: &str) -> PyResult<Self> {
        let inner = CoreTokenizerBuilder::from_file(Path::new(file_path)).map_err(to_py_error)?;
        Ok(Self { inner })
    }

    /// Creates a builder from a configuration, without reading the
    /// environment: `TokenizerBuilder.from_config(config)`.
    ///
    /// # Arguments
    ///
    /// * `config` - A dictionary with what a configuration file holds:
    ///   `segmenter`, `character_filters` and `token_filters`, each of which
    ///   can be left out. `{}` is a builder without settings.
    ///
    /// # Returns
    ///
    /// A new `TokenizerBuilder`, `TypeError` for another value than a
    /// dictionary, or `ValueError` for a `segmenter` that is not one.
    #[staticmethod]
    #[pyo3(signature = (config))]
    fn from_config(config: &Bound<'_, PyDict>) -> PyResult<Self> {
        let config = pydict_to_value(config)?;
        let inner = CoreTokenizerBuilder::from_config(config).map_err(to_py_error)?;
        Ok(Self { inner })
    }

    /// Sets the tokenization mode.
    ///
    /// # Arguments
    ///
    /// * `mode` - The `Mode`, with its penalty for decompose mode.
    ///
    /// # Returns
    ///
    /// Self for method chaining, or `TypeError` for a value that is not a
    /// `Mode`.
    #[pyo3(signature = (mode))]
    fn set_mode<'a>(mut slf: PyRefMut<'a, Self>, mode: PyMode) -> PyRefMut<'a, Self> {
        slf.inner.set_mode(mode.as_lindera());
        slf
    }

    /// Sets the dictionary, in place of the one set before.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the dictionary directory, or a loaded
    ///   `Dictionary`.
    ///
    /// # Returns
    ///
    /// Self for method chaining, or `TypeError` for another value.
    #[pyo3(signature = (path))]
    fn set_dictionary<'a>(
        mut slf: PyRefMut<'a, Self>,
        path: NameOr<'_, PyDictionary>,
    ) -> PyRefMut<'a, Self> {
        match path {
            NameOr::Name(path) => slf.inner.set_dictionary(&path),
            NameOr::Object(dictionary) => slf
                .inner
                .set_dictionary_instance(dictionary.borrow().inner.clone()),
        };
        slf
    }

    /// Sets the user dictionary, in place of the one set before.
    ///
    /// # Arguments
    ///
    /// * `uri` - URI to the user dictionary, or a loaded `UserDictionary`.
    ///
    /// # Returns
    ///
    /// Self for method chaining, or `TypeError` for another value.
    #[pyo3(signature = (uri))]
    fn set_user_dictionary<'a>(
        mut slf: PyRefMut<'a, Self>,
        uri: NameOr<'_, PyUserDictionary>,
    ) -> PyRefMut<'a, Self> {
        match uri {
            NameOr::Name(uri) => slf.inner.set_user_dictionary(&uri),
            NameOr::Object(user_dictionary) => slf
                .inner
                .set_user_dictionary_instance(user_dictionary.borrow().inner.clone()),
        };
        slf
    }

    /// Sets whether to keep whitespace in tokenization results.
    ///
    /// Kept whitespace also stays in the lattice, so the other tokens can
    /// differ from those of the default output, which skips whitespace as
    /// MeCab does.
    ///
    /// # Arguments
    ///
    /// * `keep_whitespace` - If true, whitespace tokens will be included in results.
    ///
    /// # Returns
    ///
    /// Self for method chaining.
    #[pyo3(signature = (keep_whitespace))]
    fn set_keep_whitespace<'a>(
        mut slf: PyRefMut<'a, Self>,
        keep_whitespace: bool,
    ) -> PyResult<PyRefMut<'a, Self>> {
        slf.inner.set_keep_whitespace(keep_whitespace);
        Ok(slf)
    }

    /// Sets whether whitespace is skipped in the lattice, with the same
    /// meaning as `segmenter.skip_whitespace` in a YAML config.
    ///
    /// `True` skips whitespace, so the words on either side connect
    /// directly, as MeCab does; `False` keeps whitespace in the lattice as a
    /// node of its own, as before v7 (it is still dropped from the output);
    /// `None` goes back to the default of the dictionary's `metadata.json`
    /// (skipping, except with SudachiDict). No effect while whitespace tokens
    /// are kept (`set_keep_whitespace(True)`).
    ///
    /// # Arguments
    ///
    /// * `skip_whitespace` - The setting, or `None` for the dictionary's default.
    ///
    /// # Returns
    ///
    /// Self for method chaining.
    #[pyo3(signature = (skip_whitespace))]
    fn set_skip_whitespace<'a>(
        mut slf: PyRefMut<'a, Self>,
        skip_whitespace: Option<bool>,
    ) -> PyResult<PyRefMut<'a, Self>> {
        slf.inner.set_skip_whitespace(skip_whitespace);
        Ok(slf)
    }

    /// Sets the break characters, with the same meaning as
    /// `segmenter.break_characters` in a YAML config.
    ///
    /// Each character of the string is a break character: no unknown word,
    /// nor, in decompose mode, any system-dictionary word, crosses a
    /// boundary between a break character and another character. An empty
    /// string turns the rule off, which gives MeCab's segmentation; `None`
    /// goes back to the default, `・`.
    ///
    /// # Arguments
    ///
    /// * `break_characters` - The break characters, or `None` for the default.
    ///
    /// # Returns
    ///
    /// Self for method chaining.
    #[pyo3(signature = (break_characters))]
    fn set_break_characters<'a>(
        mut slf: PyRefMut<'a, Self>,
        break_characters: Option<String>,
    ) -> PyResult<PyRefMut<'a, Self>> {
        slf.inner.set_break_characters(break_characters.as_deref());
        Ok(slf)
    }

    /// Sets the left-space penalty (Korean), with the same meaning as
    /// `segmenter.space_penalty` in a YAML config.
    ///
    /// - `None` restores the default: the rules the dictionary ships, if any
    ///   (ko-dic ships mecab-ko-dic's rules, so they apply unless turned off).
    /// - `False` turns the penalty off.
    /// - `True` requires the dictionary's rules; `build()` then fails for a
    ///   dictionary that ships none.
    /// - A dict such as `{"rules": [{"pos": ["JKS"], "cost": 6000}]}` applies
    ///   those rules instead.
    ///
    /// # Arguments
    ///
    /// * `value` - `None`, a `bool`, or a dict with a `"rules"` list.
    ///
    /// # Returns
    ///
    /// Self for method chaining.
    ///
    /// # Errors
    ///
    /// Raises `ValueError` when `value` is not one of the forms above (for
    /// example a number, including `nan` and `inf`, or a dict whose `"rules"`
    /// is not a list of rules), and `TypeError` when it holds a Python object
    /// with no JSON equivalent.
    #[pyo3(signature = (value))]
    fn set_space_penalty<'a>(
        mut slf: PyRefMut<'a, Self>,
        value: &Bound<'_, PyAny>,
    ) -> PyResult<PyRefMut<'a, Self>> {
        let value = space_penalty_value(value)?;
        slf.inner.set_space_penalty(&value).map_err(to_py_error)?;
        Ok(slf)
    }

    /// Appends a character filter to the filter pipeline.
    ///
    /// # Arguments
    ///
    /// * `kind` - Type of character filter to add, or a `CharacterFilter`.
    /// * `args` - Optional dictionary of filter arguments, only with a type.
    ///
    /// # Returns
    ///
    /// Self for method chaining, or `TypeError` for another value and for
    /// arguments next to a `CharacterFilter`.
    #[pyo3(signature = (kind, args=None))]
    fn append_character_filter<'a>(
        mut slf: PyRefMut<'a, Self>,
        kind: NameOr<'_, PyCharacterFilter>,
        args: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<PyRefMut<'a, Self>> {
        match kind {
            NameOr::Name(kind) => {
                let args = filter_args(args)?;
                slf.inner.append_character_filter(&kind, &args);
            }
            NameOr::Object(filter) => {
                no_filter_args(args)?;
                slf.inner
                    .append_character_filter_instance(filter.get().inner.instance());
            }
        }
        Ok(slf)
    }

    /// Appends a token filter to the filter pipeline.
    ///
    /// # Arguments
    ///
    /// * `kind` - Type of token filter to add, or a `TokenFilter`.
    /// * `args` - Optional dictionary of filter arguments, only with a type.
    ///
    /// # Returns
    ///
    /// Self for method chaining, or `TypeError` for another value and for
    /// arguments next to a `TokenFilter`.
    #[pyo3(signature = (kind, args=None))]
    fn append_token_filter<'a>(
        mut slf: PyRefMut<'a, Self>,
        kind: NameOr<'_, PyTokenFilter>,
        args: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<PyRefMut<'a, Self>> {
        match kind {
            NameOr::Name(kind) => {
                let args = filter_args(args)?;
                slf.inner.append_token_filter(&kind, &args);
            }
            NameOr::Object(filter) => {
                no_filter_args(args)?;
                slf.inner
                    .append_token_filter_instance(filter.get().inner.instance());
            }
        }
        Ok(slf)
    }

    /// Builds the tokenizer with the configured settings.
    ///
    /// # Returns
    ///
    /// A configured `Tokenizer` instance ready for use.
    ///
    /// # Errors
    ///
    /// Returns an error if the tokenizer cannot be built with the current configuration.
    #[pyo3(signature = ())]
    fn build(&self) -> PyResult<PyTokenizer> {
        let inner = self.inner.build().map_err(to_py_error)?;
        Ok(PyTokenizer { inner })
    }
}

/// Tokenizer for performing morphological analysis.
///
/// The tokenizer processes text and returns tokens with their morphological features.
///
/// # Examples
///
/// ```python
/// # Using TokenizerBuilder (recommended)
/// tokenizer = lindera.TokenizerBuilder().build()
///
/// # Or create directly with a dictionary
/// dictionary = lindera.load_dictionary("ipadic")
/// tokenizer = lindera.Tokenizer(dictionary, mode=lindera.Mode.normal())
/// ```
#[pyclass(name = "Tokenizer")]
pub struct PyTokenizer {
    inner: CoreTokenizer,
}

#[pymethods]
impl PyTokenizer {
    /// Creates a new tokenizer with the given dictionary and mode.
    ///
    /// # Arguments
    ///
    /// * `dictionary` - Dictionary to use for tokenization.
    /// * `mode` - The `Mode`, as `TokenizerBuilder.set_mode` takes it.
    ///   `None` (the default) is normal mode.
    /// * `user_dictionary` - Optional user dictionary for custom words.
    /// * `space_penalty` - The left-space penalty, in the forms
    ///   `TokenizerBuilder.set_space_penalty` accepts. `None` (the default)
    ///   keeps the rules the dictionary ships.
    ///
    /// # Returns
    ///
    /// A new `Tokenizer` instance, or `ValueError` / `TypeError` for an
    /// invalid setting, as `set_space_penalty`, `set_mode` and `build()`
    /// raise them. A user dictionary with a context ID outside the
    /// dictionary's connection matrix raises `ValueError`.
    #[new]
    #[pyo3(signature = (dictionary, mode=None, user_dictionary=None, space_penalty=None))]
    fn new(
        dictionary: PyDictionary,
        mode: Option<PyMode>,
        user_dictionary: Option<PyUserDictionary>,
        space_penalty: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Self> {
        let space_penalty = match space_penalty {
            Some(value) => space_penalty_value(value)?,
            None => serde_json::Value::Null,
        };
        let mode = mode.unwrap_or_else(PyMode::normal);
        let inner = CoreTokenizer::from_segmenter_with_space_penalty(
            mode.as_lindera().clone(),
            dictionary.inner,
            user_dictionary.map(|d| d.inner),
            &space_penalty,
        )
        .map_err(to_py_error)?;

        Ok(Self { inner })
    }

    /// Tokenizes the given text.
    ///
    /// # Arguments
    ///
    /// * `text` - Text to tokenize.
    ///
    /// # Returns
    ///
    /// A list of Token objects containing morphological features.
    ///
    /// # Errors
    ///
    /// Returns an error if tokenization fails.
    #[pyo3(signature = (text))]
    fn tokenize(&self, text: &str) -> PyResult<Vec<PyToken>> {
        let views = self.inner.tokenize(text).map_err(to_py_error)?;
        Ok(views.into_iter().map(PyToken::from_view).collect())
    }

    /// Tokenizes the given text and returns only the token surfaces.
    ///
    /// This is the fast path for wakati-style use: no Token objects are
    /// created and no morphological details are loaded, so it is
    /// significantly faster than `tokenize` when only the surface strings
    /// are needed. The surfaces equal `[t.surface for t in tokenize(text)]`.
    ///
    /// # Arguments
    ///
    /// * `text` - Text to tokenize.
    ///
    /// # Returns
    ///
    /// A list of surface strings, in reading order.
    ///
    /// # Errors
    ///
    /// Returns an error if tokenization fails.
    #[pyo3(signature = (text))]
    fn tokenize_surfaces(&self, text: &str) -> PyResult<Vec<String>> {
        let views = self.inner.tokenize_surfaces(text).map_err(to_py_error)?;
        Ok(views.into_iter().map(|view| view.surface).collect())
    }

    /// Tokenizes the given text and returns N-best results.
    ///
    /// # Arguments
    ///
    /// * `text` - Text to tokenize.
    /// * `n` - Number of N-best results to return.
    ///
    /// # Returns
    ///
    /// A list of lists of Token objects, ordered by cost (best first).
    ///
    /// # Errors
    ///
    /// Returns an error if tokenization fails.
    #[pyo3(signature = (text, n, unique=false, cost_threshold=None))]
    fn tokenize_nbest(
        &self,
        text: &str,
        n: usize,
        unique: bool,
        cost_threshold: Option<i64>,
    ) -> PyResult<Vec<(Vec<PyToken>, i64)>> {
        let results = self
            .inner
            .tokenize_nbest(text, n, unique, cost_threshold)
            .map_err(to_py_error)?;

        let py_results: Vec<(Vec<PyToken>, i64)> = results
            .into_iter()
            .map(|(views, cost)| (views.into_iter().map(PyToken::from_view).collect(), cost))
            .collect();

        Ok(py_results)
    }

    /// Tokenizes every text of `texts`, each as `tokenize` does, on up to
    /// `max_threads` threads, and returns their tokens in the order of
    /// `texts`.
    ///
    /// The texts are tokenized with the GIL released, so other Python
    /// threads run meanwhile; the Token objects are made afterwards. The
    /// results are the same for every number of threads.
    ///
    /// # Arguments
    ///
    /// * `texts` - A list of texts (a single `str` raises `TypeError`).
    /// * `max_threads` - The most threads, 1 or more; `None` (the default)
    ///   is the number of CPUs.
    ///
    /// # Returns
    ///
    /// A list with the list of Token objects of each text.
    ///
    /// # Errors
    ///
    /// `ValueError` for a `max_threads` of 0 and `OverflowError` for a
    /// negative one; the error of the first text, in the order of `texts`,
    /// whose tokenization fails.
    #[pyo3(signature = (texts, max_threads=None))]
    fn tokenize_batch(
        &self,
        py: Python<'_>,
        texts: Vec<String>,
        max_threads: Option<usize>,
    ) -> PyResult<Vec<Vec<PyToken>>> {
        let max_threads = batch_threads(max_threads)?;
        let batch = py
            .detach(|| self.inner.tokenize_batch(&texts, max_threads))
            .map_err(to_py_error)?;
        Ok(batch
            .into_iter()
            .map(|views| views.into_iter().map(PyToken::from_view).collect())
            .collect())
    }

    /// Tokenizes every text of `texts` as `tokenize_surfaces` does, on up
    /// to `max_threads` threads, as `tokenize_batch` does.
    ///
    /// # Arguments
    ///
    /// * `texts` - A list of texts (a single `str` raises `TypeError`).
    /// * `max_threads` - The most threads, 1 or more; `None` (the default)
    ///   is the number of CPUs.
    ///
    /// # Returns
    ///
    /// A list with the surface strings of each text.
    ///
    /// # Errors
    ///
    /// As `tokenize_batch`.
    #[pyo3(signature = (texts, max_threads=None))]
    fn tokenize_surfaces_batch(
        &self,
        py: Python<'_>,
        texts: Vec<String>,
        max_threads: Option<usize>,
    ) -> PyResult<Vec<Vec<String>>> {
        let max_threads = batch_threads(max_threads)?;
        let batch = py
            .detach(|| self.inner.tokenize_surfaces_batch(&texts, max_threads))
            .map_err(to_py_error)?;
        Ok(batch
            .into_iter()
            .map(|views| views.into_iter().map(|view| view.surface).collect())
            .collect())
    }

    /// Tokenizes every text of `texts` as `tokenize_nbest` does, on up to
    /// `max_threads` threads, as `tokenize_batch` does.
    ///
    /// # Arguments
    ///
    /// * `texts` - A list of texts (a single `str` raises `TypeError`).
    /// * `n` - Number of N-best results per text.
    /// * `unique` - Deduplicate results with identical word boundaries.
    /// * `cost_threshold` - Discard results costing more than the best
    ///   result of their text + threshold.
    /// * `max_threads` - The most threads, 1 or more; `None` (the default)
    ///   is the number of CPUs.
    ///
    /// # Returns
    ///
    /// A list with the N-best results of each text, each a list of
    /// `(tokens, cost)` ordered by cost (best first).
    ///
    /// # Errors
    ///
    /// As `tokenize_batch`.
    #[pyo3(signature = (texts, n, unique=false, cost_threshold=None, max_threads=None))]
    fn tokenize_nbest_batch(
        &self,
        py: Python<'_>,
        texts: Vec<String>,
        n: usize,
        unique: bool,
        cost_threshold: Option<i64>,
        max_threads: Option<usize>,
    ) -> PyResult<Vec<PyNbestResults>> {
        let max_threads = batch_threads(max_threads)?;
        let batch = py
            .detach(|| {
                self.inner
                    .tokenize_nbest_batch(&texts, n, unique, cost_threshold, max_threads)
            })
            .map_err(to_py_error)?;
        Ok(batch
            .into_iter()
            .map(|results| {
                results
                    .into_iter()
                    .map(|(views, cost)| {
                        (views.into_iter().map(PyToken::from_view).collect(), cost)
                    })
                    .collect()
            })
            .collect())
    }
}

/// The N-best results of one text, as `tokenize_nbest` returns them: the
/// tokens and the cost of every result, best first.
type PyNbestResults = Vec<(Vec<PyToken>, i64)>;

/// Converts the `max_threads` argument of the batch methods, as the
/// training functions check theirs.
///
/// # Arguments
///
/// * `max_threads` - The argument; pyo3 already raises `OverflowError` for
///   a negative one.
///
/// # Returns
///
/// The thread count, `None` for the default, or `ValueError` for 0.
fn batch_threads(max_threads: Option<usize>) -> PyResult<Option<NonZeroUsize>> {
    match max_threads {
        None => Ok(None),
        Some(n) => NonZeroUsize::new(n).map(Some).ok_or_else(|| {
            PyValueError::new_err(integer_argument_message::<Positive<usize>>(
                "max_threads",
                n,
            ))
        }),
    }
}

pub fn register(parent_module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = parent_module.py();
    let m = PyModule::new(py, "tokenizer")?;
    m.add_class::<PyTokenizerBuilder>()?;
    m.add_class::<PyTokenizer>()?;
    parent_module.add_submodule(&m)?;
    Ok(())
}
