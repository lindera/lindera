use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};

use lindera::token::Token;
use lindera_binding::{DependencyView, TokenView, parse_role};

use crate::error::to_py_error;

/// The bunsetsu of a token and what that bunsetsu depends on: what the
/// token filter `japanese_dependency` writes on a token.
///
/// The bunsetsu of a sentence are numbered from 0, and each of them but the
/// last depends on a later one, its head.
#[pyclass(name = "TokenDependency", frozen)]
pub struct PyTokenDependency {
    view: DependencyView,
}

#[pymethods]
impl PyTokenDependency {
    /// Makes the dependency of a token that a program makes.
    ///
    /// # Arguments
    ///
    /// * `sentence` - The number of the sentence in the text, from 0.
    /// * `bunsetsu` - The number of the bunsetsu of the token in its
    ///   sentence, from 0.
    /// * `head` - The number of the bunsetsu that one depends on, or `None`
    ///   for the last bunsetsu of a sentence.
    /// * `role` - What the token is in its bunsetsu: `head`, `function`,
    ///   `head_function` or `other`.
    /// * `score` - The score of the decision that attached the bunsetsu to
    ///   its head.
    ///
    /// # Returns
    ///
    /// The dependency, or `ValueError` for another role.
    #[new]
    #[pyo3(signature = (sentence, bunsetsu, head, role, score=0.0))]
    fn new(
        sentence: u32,
        bunsetsu: u32,
        head: Option<u32>,
        role: &str,
        score: f64,
    ) -> PyResult<Self> {
        let role = parse_role(role).map_err(to_py_error)?;
        Ok(Self::from_view(DependencyView {
            sentence,
            bunsetsu,
            head,
            role,
            score,
        }))
    }

    /// The number of the sentence in the text, from 0.
    #[getter]
    fn sentence(&self) -> u32 {
        self.view.sentence
    }

    /// The number of the bunsetsu of the token in its sentence, from 0.
    #[getter]
    fn bunsetsu(&self) -> u32 {
        self.view.bunsetsu
    }

    /// The number of the bunsetsu that the bunsetsu of the token depends
    /// on, or None for the last bunsetsu of a sentence.
    #[getter]
    fn head(&self) -> Option<u32> {
        self.view.head
    }

    /// What the token is in its bunsetsu: `head`, `function`,
    /// `head_function` or `other`.
    #[getter]
    fn role(&self) -> &'static str {
        self.view.role()
    }

    /// The score of the decision that attached the bunsetsu to its head; 0
    /// where there was nothing to decide.
    #[getter]
    fn score(&self) -> f64 {
        self.view.score
    }

    /// Returns the dependency as a plain dictionary.
    ///
    /// # Returns
    ///
    /// A dict with the keys `sentence`, `bunsetsu`, `head` (None for the
    /// last bunsetsu of a sentence), `role` and `score`.
    fn to_dict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let dict = PyDict::new(py);
        dict.set_item("sentence", self.sentence())?;
        dict.set_item("bunsetsu", self.bunsetsu())?;
        dict.set_item("head", self.head())?;
        dict.set_item("role", self.role())?;
        dict.set_item("score", self.score())?;
        Ok(dict)
    }

    /// Returns a string representation of the dependency.
    fn __repr__(&self) -> String {
        let head = match self.head() {
            Some(head) => head.to_string(),
            None => "None".to_string(),
        };
        format!(
            "<TokenDependency sentence={}, bunsetsu={}, head={}, role='{}', score={}>",
            self.sentence(),
            self.bunsetsu(),
            head,
            self.role(),
            self.score()
        )
    }
}

impl PyTokenDependency {
    /// Builds a `PyTokenDependency` from a lindera-binding
    /// [`DependencyView`], which it keeps.
    fn from_view(view: DependencyView) -> Self {
        Self { view }
    }
}

/// Token object wrapping the Rust Token data.
///
/// This class provides robust access to token field and details. It keeps
/// the view of the token, whose surface and details are one string, and
/// makes the Python values of its attributes on every read (a new `list`
/// for `details`), as attributes of fields did.
#[pyclass(name = "Token")]
pub struct PyToken {
    view: TokenView,
}

#[pymethods]
impl PyToken {
    /// Makes a token, for a token filter that is applied to the tokens of a
    /// program.
    ///
    /// The values are taken as they are. `TokenFilter.apply` refuses a token
    /// that ends before its start or whose position length is 0.
    ///
    /// # Arguments
    ///
    /// * `surface` - The surface form.
    /// * `byte_start` - The start in the text, in bytes of UTF-8.
    /// * `byte_end` - The end in the text, in bytes of UTF-8.
    /// * `position` - The index of the token among the tokens of the text,
    ///   from 0.
    /// * `position_length` - The number of positions the token spans.
    /// * `word_id` - The word ID in the dictionary. No filter reads it.
    /// * `is_unknown` - Whether the word is not in the dictionary.
    /// * `details` - The details, in the order of the schema of the
    ///   dictionary; `None` for a token without details.
    /// * `dependency` - The `TokenDependency`, which the token filter
    ///   `japanese_dependency_pair` reads.
    ///
    /// # Returns
    ///
    /// The token.
    #[new]
    #[pyo3(signature = (
        surface,
        byte_start,
        byte_end,
        position,
        *,
        position_length=1,
        word_id=0,
        is_unknown=false,
        details=None,
        dependency=None,
    ))]
    #[allow(clippy::too_many_arguments)]
    fn new(
        surface: &str,
        byte_start: usize,
        byte_end: usize,
        position: usize,
        position_length: usize,
        word_id: u32,
        is_unknown: bool,
        details: Option<Vec<String>>,
        dependency: Option<PyRef<'_, PyTokenDependency>>,
    ) -> Self {
        let details = details.unwrap_or_default();
        let mut view = TokenView::from_strings(surface, details.iter().map(String::as_str));
        view.byte_start = byte_start;
        view.byte_end = byte_end;
        view.position = position;
        view.position_length = position_length;
        view.word_id = word_id;
        view.is_unknown = is_unknown;
        view.dependency = dependency.map(|dependency| dependency.view.clone());
        Self { view }
    }

    /// Surface form of the token.
    #[getter]
    fn surface(&self) -> &str {
        self.view.surface()
    }

    /// Start byte position in the original text.
    #[getter]
    fn byte_start(&self) -> usize {
        self.view.byte_start
    }

    /// End byte position in the original text.
    #[getter]
    fn byte_end(&self) -> usize {
        self.view.byte_end
    }

    /// Position index of the token.
    #[getter]
    fn position(&self) -> usize {
        self.view.position
    }

    /// Number of positions the token spans: 1, or more for a token that a
    /// token filter made of several.
    #[getter]
    fn position_length(&self) -> usize {
        self.view.position_length
    }

    /// Word ID in the dictionary.
    #[getter]
    fn word_id(&self) -> u32 {
        self.view.word_id
    }

    /// Whether this token is an unknown word (not found in the dictionary).
    #[getter]
    fn is_unknown(&self) -> bool {
        self.view.is_unknown
    }

    /// Morphological details of the token, a new list on every read.
    #[getter]
    fn details<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyList>> {
        PyList::new(py, self.view.details())
    }

    /// The bunsetsu of the token and its head, or None unless the token
    /// filter `japanese_dependency` ran.
    #[getter]
    fn dependency(&self) -> Option<PyTokenDependency> {
        self.view
            .dependency
            .clone()
            .map(PyTokenDependency::from_view)
    }

    /// Returns the detail at the specified index.
    ///
    /// # Arguments
    ///
    /// * `index` - Index of the detail to retrieve.
    ///
    /// # Returns
    ///
    /// The detail string if found, otherwise None.
    #[pyo3(signature = (index))]
    fn get_detail(&self, index: usize) -> Option<&str> {
        self.view.detail(index)
    }

    /// Returns the token as a plain dictionary.
    ///
    /// Field values keep their natural Python types (`int` for the
    /// positions and word id, `bool` for `is_unknown`, `list[str]` for
    /// `details`), so the result serializes directly with `json.dumps`.
    ///
    /// # Returns
    ///
    /// A dict with the keys `surface`, `byte_start`, `byte_end`,
    /// `position`, `position_length`, `word_id`, `is_unknown`, `details`,
    /// and `dependency`: None, or the dict of `TokenDependency.to_dict`.
    fn to_dict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let view = &self.view;
        let dict = PyDict::new(py);
        dict.set_item("surface", view.surface())?;
        dict.set_item("byte_start", view.byte_start)?;
        dict.set_item("byte_end", view.byte_end)?;
        dict.set_item("position", view.position)?;
        dict.set_item("position_length", view.position_length)?;
        dict.set_item("word_id", view.word_id)?;
        dict.set_item("is_unknown", view.is_unknown)?;
        dict.set_item("details", PyList::new(py, view.details())?)?;
        match self.dependency() {
            Some(dependency) => dict.set_item("dependency", dependency.to_dict(py)?)?,
            None => dict.set_item("dependency", py.None())?,
        }
        Ok(dict)
    }

    /// Returns a string representation of the token.
    fn __repr__(&self) -> String {
        let view = &self.view;
        format!(
            "<Token surface='{}', start={}, end={}, position={}, word_id={}, is_unknown={}>",
            view.surface(),
            view.byte_start,
            view.byte_end,
            view.position,
            view.word_id,
            view.is_unknown
        )
    }
}

impl PyToken {
    /// Builds a `PyToken` from a lindera-binding [`TokenView`], which it
    /// keeps.
    pub fn from_view(view: TokenView) -> Self {
        Self { view }
    }

    /// Builds a `PyToken` from a `lindera` token via [`TokenView`].
    pub fn from_token(token: Token) -> Self {
        Self::from_view(TokenView::from_token(token))
    }

    /// The view the token keeps.
    pub fn view(&self) -> &TokenView {
        &self.view
    }
}

pub fn register(parent_module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = parent_module.py();
    let m = PyModule::new(py, "token")?;
    m.add_class::<PyToken>()?;
    m.add_class::<PyTokenDependency>()?;
    parent_module.add_submodule(&m)?;
    Ok(())
}
