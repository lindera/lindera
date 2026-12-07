//! Training functionality for custom morphological models.
//!
//! This module provides functions for training custom morphological analysis models
//! from annotated corpora.
//!
//! # Examples
//!
//! ```python
//! # Train a model
//! lindera.train(
//!     seed="seed.csv",
//!     corpus="corpus.txt",
//!     char_def="char.def",
//!     unk_def="unk.def",
//!     feature_def="feature.def",
//!     rewrite_def="rewrite.def",
//!     output="model.bin",
//!     lambda_=1.0,
//!     max_iter=100,
//!     regularization="l2",
//! )
//!
//! # Export trained model
//! lindera.export(
//!     model_file="model.bin",
//!     output_dir="/path/to/output"
//! )
//! ```
//!
//! The steps of the training and of the export are those of
//! `lindera_binding::trainer`, which the C API uses too (#1550). This module
//! reads the arguments, checks them and the input files with the names of
//! the signatures, and raises the exceptions of Python.

use std::path::{Path, PathBuf};

use pyo3::{exceptions::PyValueError, prelude::*};

use lindera::dictionary::trainer::{DEFAULT_ELASTIC_NET_L1_RATIO, DEFAULT_ETA, DEFAULT_LAMBDA};
use lindera_binding::argument::{
    Positive, integer_argument_message, non_negative_float_argument, unit_interval_argument,
};
use lindera_binding::error::CoreError;
use lindera_binding::trainer::{self, CoreTrainerConfig};

// The defaults of `lambda_`, `elastic_net_l1_ratio` and `eta` in the
// signature below are literals, which `help()` shows; they must be the
// core's.
const _: () = assert!(
    DEFAULT_LAMBDA == 1.0,
    "update the default of lambda_ in the signature of train"
);
const _: () = assert!(
    DEFAULT_ELASTIC_NET_L1_RATIO == 0.5,
    "update the default of elastic_net_l1_ratio in the signature of train"
);
const _: () = assert!(
    DEFAULT_ETA == 5e-5,
    "update the default of eta in the signature of train"
);

/// The `ValueError` of an error of `lindera_binding::trainer`: every error
/// of the training and of the export is one, as it was before they used it.
fn value_error(err: CoreError) -> PyErr {
    PyValueError::new_err(err.message().to_string())
}

/// Trains a morphological analysis model from an annotated corpus.
///
/// # Arguments
///
/// * `seed` - Seed lexicon file path (CSV format)
/// * `corpus` - Training corpus file path (annotated text)
/// * `char_def` - Character definition file path (char.def)
/// * `unk_def` - Unknown word definition file path (unk.def)
/// * `feature_def` - Feature definition file path (feature.def)
/// * `rewrite_def` - Rewrite rule definition file path (rewrite.def)
/// * `output` - Output model file path
/// * `lambda_` - Regularization coefficient, finite and >= 0, default: 1.0;
///   with L2, MeCab's `-c C` is `1 / C`, so 1.0 is MeCab's `-c 1.0`.
///   Zero disables regularization for every type.
/// * `max_iter` - Maximum number of iterations, 1 or more, default: 100
/// * `max_threads` - Maximum number of threads, 1 or more (None =
///   auto-detect CPU cores)
/// * `regularization` - Regularization type: `"l1"`, `"l2"` or
///   `"elasticnet"` (in any case; also `"elastic_net"` or `"elastic-net"`),
///   default: `"l2"`.
/// * `elastic_net_l1_ratio` - L1 ratio of Elastic Net regularization,
///   between 0 and 1, default: 0.5; used only with `"elasticnet"`.
///   Zero uses only L2; one uses only L1.
/// * `eta` - Tolerance of the convergence test, finite and >= 0, default:
///   5e-5: training stops before `max_iter` once the relative change of the
///   objective stays below it for 3 iterations in a row; 0 disables the
///   test.
///
/// # Returns
///
/// * `PyResult<()>` - Returns Ok(()) on success, or a `ValueError`, raised
///   before any file is read for a `max_iter` or `max_threads` of 0 and a
///   `regularization`, `lambda_`, `elastic_net_l1_ratio` or `eta` that is
///   not accepted. A negative `max_iter` or `max_threads` is pyo3's
///   `OverflowError`.
#[pyfunction]
#[pyo3(signature = (seed, corpus, char_def, unk_def, feature_def, rewrite_def, output, lambda_=1.0, max_iter=100, max_threads=None, regularization="l2", elastic_net_l1_ratio=0.5, eta=5e-5))]
#[allow(clippy::too_many_arguments)]
pub fn train(
    seed: &str,
    corpus: &str,
    char_def: &str,
    unk_def: &str,
    feature_def: &str,
    rewrite_def: &str,
    output: &str,
    lambda_: f64,
    max_iter: u64,
    max_threads: Option<usize>,
    regularization: &str,
    elastic_net_l1_ratio: f64,
    eta: f64,
) -> PyResult<()> {
    // Check the settings before touching any file, with the names of the
    // signature.
    let mut config = CoreTrainerConfig::new();
    config
        .set_regularization(regularization)
        .map_err(value_error)?;
    let lambda_ = non_negative_float_argument("lambda_", lambda_).map_err(PyValueError::new_err)?;
    let elastic_net_l1_ratio = unit_interval_argument("elastic_net_l1_ratio", elastic_net_l1_ratio)
        .map_err(PyValueError::new_err)?;
    let eta = non_negative_float_argument("eta", eta).map_err(PyValueError::new_err)?;
    // pyo3 rejects a negative count; the trainer would reject 0 only after
    // reading the corpus and building every lattice.
    if max_iter == 0 {
        return Err(PyValueError::new_err(integer_argument_message::<
            Positive<u64>,
        >("max_iter", 0)));
    }
    if max_threads == Some(0) {
        return Err(PyValueError::new_err(integer_argument_message::<
            Positive<usize>,
        >("max_threads", 0)));
    }
    // The setters accept the values checked above.
    config.set_lambda(lambda_).map_err(value_error)?;
    config
        .set_elastic_net_l1_ratio(elastic_net_l1_ratio)
        .map_err(value_error)?;
    config.set_eta(eta).map_err(value_error)?;
    config.set_max_iter(max_iter).map_err(value_error)?;
    config.set_max_threads(max_threads).map_err(value_error)?;

    // The input files must exist.
    for (path, name) in [
        (seed, "seed"),
        (corpus, "corpus"),
        (char_def, "char_def"),
        (unk_def, "unk_def"),
        (feature_def, "feature_def"),
        (rewrite_def, "rewrite_def"),
    ] {
        let path = Path::new(path);
        if !path.exists() {
            return Err(PyValueError::new_err(format!(
                "{} file does not exist: {}",
                name,
                path.display()
            )));
        }
    }
    config.seed = Some(PathBuf::from(seed));
    config.corpus = Some(PathBuf::from(corpus));
    config.char_def = Some(PathBuf::from(char_def));
    config.unk_def = Some(PathBuf::from(unk_def));
    config.feature_def = Some(PathBuf::from(feature_def));
    config.rewrite_def = Some(PathBuf::from(rewrite_def));
    config.output = Some(PathBuf::from(output));

    trainer::train(&config).map_err(value_error)
}

/// Export dictionary files from trained model
///
/// Writes the files `lindera dictionary export` writes, with the same method
/// (`SerializableModel::export`): `lex.csv`, `matrix.def`, `unk.def`,
/// `char.def`, `feature.def`, `rewrite.def`, `left-id.def` and
/// `right-id.def`, and `metadata.json` when `metadata` is given.
///
/// # Arguments
///
/// * `model` - Trained model file path (.dat format)
/// * `output` - Output directory path
/// * `metadata` - Optional base metadata.json file to update with trained model values
///
/// # Returns
///
/// * `PyResult<()>` - Returns Ok(()) on success
#[pyfunction]
#[pyo3(signature = (model, output, metadata=None))]
pub fn export(model: &str, output: &str, metadata: Option<&str>) -> PyResult<()> {
    let model_path = Path::new(model);
    let metadata_path = metadata.map(Path::new);

    // The model and the metadata must exist.
    if !model_path.exists() {
        return Err(PyValueError::new_err(format!(
            "Model file does not exist: {}",
            model_path.display()
        )));
    }
    if let Some(metadata_path) = metadata_path
        && !metadata_path.exists()
    {
        return Err(PyValueError::new_err(format!(
            "Metadata file does not exist: {}",
            metadata_path.display()
        )));
    }

    trainer::export(model_path, Path::new(output), metadata_path).map_err(value_error)
}
