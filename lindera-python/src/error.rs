//! Error types for Lindera operations.
//!
//! [`value_error`] and [`io_error`] make the exceptions that the binding
//! raises. They are a `ValueError` and an `IOError` for a program that knows
//! nothing of Lindera, and a `LinderaError` for one that catches what Lindera
//! raises (#1775).

use pyo3::exceptions::{PyException, PyIOError, PyValueError};
use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyDict, PyString, PyTuple, PyType};

use lindera_binding::{CoreError, ErrorKind};

/// The exception classes of the module.
///
/// They are made when the module is: a `#[pyclass]` cannot extend an
/// exception with the stable ABI of Python 3.10, and `create_exception!`
/// makes a class with one base only.
struct ErrorTypes {
    /// `LinderaError`, an `Exception`.
    lindera_error: Py<PyType>,
    /// `LinderaValueError`, a `LinderaError` and a `ValueError`.
    value_error: Py<PyType>,
    /// `LinderaIOError`, a `LinderaError` and an `OSError`.
    io_error: Py<PyType>,
}

static ERROR_TYPES: PyOnceLock<ErrorTypes> = PyOnceLock::new();

/// Makes an exception class, as `class name(*bases)` of Python does.
///
/// # Arguments
///
/// * `py` - The Python token.
/// * `name` - The name of the class.
/// * `bases` - Its base classes, in the order of the method resolution.
/// * `doc` - Its docstring.
/// * `members` - Its attributes, to which the module and the docstring are
///   added.
///
/// # Returns
///
/// The class.
fn exception_class(
    py: Python<'_>,
    name: &str,
    bases: &[&Bound<'_, PyType>],
    doc: &str,
    members: Bound<'_, PyDict>,
) -> PyResult<Py<PyType>> {
    members.set_item("__module__", "lindera")?;
    members.set_item("__doc__", doc)?;
    Ok(py
        .get_type::<PyType>()
        .call1((name, PyTuple::new(py, bases)?, members))?
        .cast_into::<PyType>()?
        .unbind())
}

/// Returns the exception classes, and makes them in the first call.
///
/// # Arguments
///
/// * `py` - The Python token.
///
/// # Returns
///
/// The classes.
fn error_types(py: Python<'_>) -> PyResult<&ErrorTypes> {
    ERROR_TYPES.get_or_try_init(py, || {
        // `message` is the text of the exception, as `str` gives it.
        let members = PyDict::new(py);
        let property = py.import("builtins")?.getattr("property")?;
        members.set_item("message", property.call1((py.get_type::<PyString>(),))?)?;
        let lindera_error = exception_class(
            py,
            "LinderaError",
            &[&py.get_type::<PyException>()],
            "An error that Lindera raises.\n\n\
             What Lindera raises is a LinderaValueError or a LinderaIOError. A wrong type of an\n\
             argument, or an integer out of the range of its type, is the TypeError or the\n\
             OverflowError of Python, and no LinderaError.",
            members,
        )?;
        let base = lindera_error.bind(py);
        let value_error = exception_class(
            py,
            "LinderaValueError",
            &[base, &py.get_type::<PyValueError>()],
            "A LinderaError that is a ValueError: everything but an I/O error.",
            PyDict::new(py),
        )?;
        let io_error = exception_class(
            py,
            "LinderaIOError",
            &[base, &py.get_type::<PyIOError>()],
            "A LinderaError that is an IOError (an OSError): a file cannot be read or written.",
            PyDict::new(py),
        )?;
        Ok(ErrorTypes {
            lindera_error,
            value_error,
            io_error,
        })
    })
}

/// Makes an exception of one of the classes of the module.
///
/// # Arguments
///
/// * `class` - Picks the class.
/// * `message` - The message.
///
/// # Returns
///
/// The exception, or the one that came up when the classes were made.
fn error(class: fn(&ErrorTypes) -> &Py<PyType>, message: String) -> PyErr {
    Python::attach(|py| match error_types(py) {
        Ok(types) => PyErr::from_type(class(types).bind(py).clone(), (message,)),
        Err(err) => err,
    })
}

/// Makes a `LinderaValueError`, which is a `ValueError` and a `LinderaError`.
///
/// # Arguments
///
/// * `message` - The message.
///
/// # Returns
///
/// The exception.
pub fn value_error(message: impl Into<String>) -> PyErr {
    error(|types| &types.value_error, message.into())
}

/// Makes a `LinderaIOError`, which is an `IOError` and a `LinderaError`.
///
/// # Arguments
///
/// * `message` - The message.
///
/// # Returns
///
/// The exception.
pub fn io_error(message: impl Into<String>) -> PyErr {
    error(|types| &types.io_error, message.into())
}

/// Maps a [`CoreError`] onto the matching Python exception.
///
/// I/O failures become a `LinderaIOError`; everything else becomes a
/// `LinderaValueError`.
/// (A `From<CoreError> for PyErr` impl is not possible here because of the
/// orphan rule, so binding methods use this with `map_err`.)
///
/// # Arguments
///
/// * `err` - The core error to convert.
///
/// # Returns
///
/// The equivalent Python exception.
pub fn to_py_error(err: CoreError) -> PyErr {
    let message = err.message().to_string();
    match err.kind() {
        ErrorKind::Io => io_error(message),
        _ => value_error(message),
    }
}

/// Maps a [`CoreError`] of a training or of an export onto a
/// `LinderaValueError`, whatever its kind: every error of them has been a
/// `ValueError` from the start.
///
/// # Arguments
///
/// * `err` - The core error to convert.
///
/// # Returns
///
/// The equivalent Python exception.
#[cfg(feature = "train")]
pub fn to_value_error(err: CoreError) -> PyErr {
    value_error(err.message())
}

/// Registers the exception classes in the submodule `error`.
///
/// # Arguments
///
/// * `parent_module` - The module `lindera`.
pub fn register(parent_module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = parent_module.py();
    let types = error_types(py)?;
    let m = PyModule::new(py, "error")?;
    m.add("LinderaError", types.lindera_error.bind(py))?;
    m.add("LinderaValueError", types.value_error.bind(py))?;
    m.add("LinderaIOError", types.io_error.bind(py))?;
    parent_module.add_submodule(&m)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    /// An exception that another file makes by itself would be no
    /// `LinderaError` (#1775).
    #[test]
    fn only_this_file_makes_a_value_error_or_an_io_error() {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut read = 0;
        for entry in fs::read_dir(&src).unwrap() {
            let path = entry.unwrap().path();
            if path.ends_with("error.rs") {
                continue;
            }
            let source = fs::read_to_string(&path).unwrap();
            for name in ["PyValueError", "PyIOError", "PyOSError"] {
                assert!(
                    !source.contains(name),
                    "{} uses {name}: use crate::error::value_error or io_error",
                    path.display()
                );
            }
            read += 1;
        }
        assert!(read > 10, "only {read} files in {}", src.display());
    }
}
