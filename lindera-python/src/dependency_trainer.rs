//! Training the chunker and the parser of a dependency model (#1544).
//!
//! `lindera.train_chunker` and `lindera.train_parser` do what
//! `lindera dependency train-chunker` and `train-parser` do, through
//! `lindera_binding::dependency_trainer`: the same settings give the same
//! model file. Their keyword arguments are the options of the command, in
//! snake case (`lambda_` for `--lambda`, a keyword of Python). Every error is
//! a `ValueError`, as for the training of a dictionary.
//!
//! # Examples
//!
//! ```python
//! lindera.train_chunker(input="train.lattice", output="model.bin")
//! lindera.train_parser(input="train.lattice", output="model.bin", chunker="model.bin")
//! ```

use std::path::PathBuf;

use pyo3::{exceptions::PyValueError, prelude::*};

use lindera_binding::argument::non_negative_float_argument;
use lindera_binding::dependency_trainer::{
    self, CoreChunkerTrainerConfig, CoreParserTrainerConfig, DEFAULT_BITS, DEFAULT_DICTIONARY,
    DEFAULT_ITERATIONS, DEFAULT_MAX_ITERATIONS, DEFAULT_SEED,
};
use lindera_binding::error::CoreError;

// The defaults in the signatures below are literals, which `help()` shows;
// they must be those of lindera-binding.
const _: () = {
    assert!(DEFAULT_MAX_ITERATIONS == 1000);
    assert!(DEFAULT_ITERATIONS == 10);
    assert!(DEFAULT_BITS == 22);
    assert!(DEFAULT_SEED == 1);
};

/// The `ValueError` of an error of `lindera_binding::dependency_trainer`.
fn value_error(err: CoreError) -> PyErr {
    PyValueError::new_err(err.message().to_string())
}

/// Trains the chunker of a dependency model on a file of training data and
/// writes a model file with it, as `lindera dependency train-chunker` does.
///
/// # Arguments
///
/// * `input` - Training data in the lattice format, with the bunsetsu.
/// * `output` - The model file to write.
/// * `dictionary` - The dictionary the model is for: `"ipadic"` (default),
///   `"unidic"`, `"unidic-cwj"` or `"unidic-csj"`.
/// * `template` - A file with the template, or `None` for the one of the
///   dictionary.
/// * `columns` - The columns the template reads (as `"surface,pos,cform"`),
///   or `None` for those of the dictionary.
/// * `regularization` - `"l1"` (default) or `"l2"`.
/// * `lambda_` - The regularization coefficient, finite and >= 0, or `None`
///   for the one of the dictionary.
/// * `max_iterations` - The largest number of iterations, 1 or more,
///   default: 1000.
/// * `eta` - The tolerance of the convergence test, finite and >= 0, or
///   `None` for the default.
/// * `threads` - The number of threads, 1 or more, or `None` for the CPUs.
/// * `sentences_only` - Train on the sentences alone, without the texts
///   made from them, default: `False`.
///
/// # Returns
///
/// `None` once the model file is written, and the summary is printed to
/// the standard error; a `ValueError` for a setting that is not accepted
/// (before any file is read), a file that cannot be read or written, or
/// training data that cannot be trained on.
#[pyfunction]
#[pyo3(signature = (input, output, dictionary=DEFAULT_DICTIONARY, template=None, columns=None, regularization="l1", lambda_=None, max_iterations=1000, eta=None, threads=None, sentences_only=false))]
#[allow(clippy::too_many_arguments)]
pub fn train_chunker(
    input: PathBuf,
    output: PathBuf,
    dictionary: &str,
    template: Option<PathBuf>,
    columns: Option<&str>,
    regularization: &str,
    lambda_: Option<f64>,
    max_iterations: u64,
    eta: Option<f64>,
    threads: Option<usize>,
    sentences_only: bool,
) -> PyResult<()> {
    let mut config = CoreChunkerTrainerConfig::new();
    config.set_dictionary(dictionary).map_err(value_error)?;
    config.set_columns(columns).map_err(value_error)?;
    config
        .set_regularization(regularization)
        .map_err(value_error)?;
    // The name of the signature, in the message.
    if let Some(lambda_) = lambda_ {
        non_negative_float_argument("lambda_", lambda_).map_err(PyValueError::new_err)?;
    }
    config.set_lambda(lambda_).map_err(value_error)?;
    config
        .set_max_iterations(max_iterations)
        .map_err(value_error)?;
    config.set_eta(eta).map_err(value_error)?;
    config.set_threads(threads).map_err(value_error)?;
    config.set_sentences_only(sentences_only);
    config.input = Some(input);
    config.output = Some(output);
    config.template = template;
    dependency_trainer::train_chunker(&config).map_err(value_error)
}

/// Trains the parser of a dependency model on a file of training data and
/// writes a model file with it, as `lindera dependency train-parser` does:
/// the parser is added to the model file of the chunker when one is given.
///
/// # Arguments
///
/// * `input` - Training data in the lattice format, with the head of every
///   bunsetsu.
/// * `output` - The model file to write.
/// * `chunker` - The model file of a chunker for the same dictionary, or
///   `None` for a model file with the parser alone.
/// * `dictionary` - The dictionary the model is for: `"ipadic"` (default),
///   `"unidic"`, `"unidic-cwj"` or `"unidic-csj"`.
/// * `features` - The groups of features, or `None` for every group but
///   `agree`.
/// * `algorithm` - `"dcd"` (dual coordinate descent, default) or `"pa"`
///   (passive-aggressive).
/// * `cost` - The cost, finite and > 0, or `None` for the one of the
///   algorithm.
/// * `iterations` - The passes of `"pa"`, 1 or more, default: 10.
/// * `averaged` - Whether `"pa"` averages its weights, default: `False`.
/// * `pairs` - `"hashed"` (default) or `"exact"`.
/// * `min_support` - With `"exact"`, the decisions a pair has to be in,
///   default: 1.
/// * `bits` - With `"hashed"`, the bits of the table, 1 to 30, default: 22.
/// * `min_count` - The times a feature has to be seen, default: 1.
/// * `pair_threshold` - With `"exact"`, how close to 0 the weight of a pair
///   is left out, finite and >= 0, default: 0.0.
/// * `quantization` - `"i8"` (default), `"i16"` or `"f32"`.
/// * `seed` - With `"dcd"`, the seed of the order of the decisions,
///   default: 1.
///
/// # Returns
///
/// `None` once the model file is written, and the summary is printed to
/// the standard error; a `ValueError` for a setting that is not accepted
/// (before any file is read), a file that cannot be read or written, a
/// model file of a chunker that cannot be used, or training data that
/// cannot be trained on.
#[pyfunction]
#[pyo3(signature = (input, output, chunker=None, dictionary=DEFAULT_DICTIONARY, features=None, algorithm="dcd", cost=None, iterations=10, averaged=false, pairs="hashed", min_support=1, bits=22, min_count=1, pair_threshold=0.0, quantization="i8", seed=1))]
#[allow(clippy::too_many_arguments)]
pub fn train_parser(
    input: PathBuf,
    output: PathBuf,
    chunker: Option<PathBuf>,
    dictionary: &str,
    features: Option<&str>,
    algorithm: &str,
    cost: Option<f64>,
    iterations: u32,
    averaged: bool,
    pairs: &str,
    min_support: u32,
    bits: u32,
    min_count: u32,
    pair_threshold: f64,
    quantization: &str,
    seed: u64,
) -> PyResult<()> {
    let mut config = CoreParserTrainerConfig::new();
    config.set_dictionary(dictionary).map_err(value_error)?;
    config.set_features(features).map_err(value_error)?;
    config.set_algorithm(algorithm).map_err(value_error)?;
    config.set_cost(cost).map_err(value_error)?;
    config.set_iterations(iterations).map_err(value_error)?;
    config.set_averaged(averaged);
    config.set_pairs(pairs).map_err(value_error)?;
    config.set_min_support(min_support);
    config.set_bits(bits).map_err(value_error)?;
    config.set_min_count(min_count);
    config
        .set_pair_threshold(pair_threshold)
        .map_err(value_error)?;
    config.set_quantization(quantization).map_err(value_error)?;
    config.set_seed(seed);
    config.input = Some(input);
    config.output = Some(output);
    config.chunker = chunker;
    dependency_trainer::train_parser(&config).map_err(value_error)
}
