//! Training the chunker and the parser of a dependency model (#1544).
//!
//! `trainChunker` and `trainParser` do what `lindera dependency
//! train-chunker` and `train-parser` do, through
//! `lindera_binding::dependency_trainer`: the same settings give the same
//! model file. Their options are the options of the command in camelCase,
//! which the messages name. A setting that is not accepted is an
//! `InvalidArg` error, raised before any file is read; a failure once the
//! files are read is a `GenericFailure` error, as for the training of a
//! dictionary. Requires the `train` feature.

use std::path::PathBuf;

use lindera_binding::argument::{Positive, non_negative_float_argument, positive_float_argument};
use lindera_binding::dependency_trainer::{
    self, CoreChunkerTrainerConfig, CoreParserTrainerConfig,
};
use lindera_binding::error::{CoreError, ErrorKind};

use crate::error::to_napi_error;
use crate::util::optional_integer_arg;

/// The `InvalidArg` error of a setting.
fn invalid_arg(message: impl Into<String>) -> napi::Error {
    napi::Error::new(napi::Status::InvalidArg, message.into())
}

/// The error of `lindera_binding::dependency_trainer`: `InvalidArg` for a
/// setting, `GenericFailure` for a failure once the files are read.
fn error_of(err: CoreError) -> napi::Error {
    match err.kind() {
        ErrorKind::InvalidArgument => invalid_arg(err.message()),
        _ => to_napi_error(err.message()),
    }
}

/// Options for training the chunker of a dependency model.
#[napi(object)]
pub struct TrainChunkerOptions {
    /// Training data in the lattice format, with the bunsetsu.
    pub input: String,
    /// The model file to write.
    pub output: String,
    /// The dictionary the model is for: `"ipadic"` (default), `"unidic"`,
    /// `"unidic-cwj"` or `"unidic-csj"`.
    pub dictionary: Option<String>,
    /// A file with the template (default: the one of the dictionary).
    pub template: Option<String>,
    /// The columns the template reads, as `"surface,pos,cform"` (default:
    /// those of the dictionary).
    pub columns: Option<String>,
    /// `"l1"` (default) or `"l2"`.
    pub regularization: Option<String>,
    /// The regularization coefficient, finite and >= 0 (default: the one of
    /// the dictionary).
    pub lambda: Option<f64>,
    /// The largest number of iterations, an integer of 1 or more (default:
    /// 1000).
    pub max_iterations: Option<f64>,
    /// The tolerance of the convergence test, finite and >= 0.
    pub eta: Option<f64>,
    /// The number of threads, an integer of 1 or more (default: the CPUs).
    pub threads: Option<f64>,
    /// Train on the sentences alone, without the texts made from them
    /// (default: `false`).
    pub sentences_only: Option<bool>,
}

/// Trains the chunker of a dependency model on a file of training data and
/// writes a model file with it, as `lindera dependency train-chunker` does,
/// printing the summary to the standard error.
///
/// # Arguments
///
/// * `options` - The files and the settings.
///
/// # Returns
///
/// Nothing, or an `InvalidArg` error for a setting that is not accepted
/// (before any file is read), or a `GenericFailure` error for a file that
/// cannot be read or written or training data that cannot be trained on.
#[napi(catch_unwind)]
pub fn train_chunker(options: TrainChunkerOptions) -> napi::Result<()> {
    let mut config = CoreChunkerTrainerConfig::new();
    if let Some(dictionary) = options.dictionary.as_deref() {
        config.set_dictionary(dictionary).map_err(error_of)?;
    }
    config
        .set_columns(options.columns.as_deref())
        .map_err(error_of)?;
    if let Some(regularization) = options.regularization.as_deref() {
        config
            .set_regularization(regularization)
            .map_err(error_of)?;
    }
    config.set_lambda(options.lambda).map_err(error_of)?;
    if let Some(Positive(max_iterations)) =
        optional_integer_arg::<Positive<u64>>("maxIterations", options.max_iterations)?
    {
        config
            .set_max_iterations(max_iterations)
            .map_err(error_of)?;
    }
    config.set_eta(options.eta).map_err(error_of)?;
    let threads = optional_integer_arg::<Positive<usize>>("threads", options.threads)?;
    config
        .set_threads(threads.map(|Positive(threads)| threads))
        .map_err(error_of)?;
    config.set_sentences_only(options.sentences_only.unwrap_or(false));
    config.input = Some(PathBuf::from(options.input));
    config.output = Some(PathBuf::from(options.output));
    config.template = options.template.map(PathBuf::from);
    dependency_trainer::train_chunker(&config).map_err(error_of)
}

/// Options for training the parser of a dependency model.
#[napi(object)]
pub struct TrainParserOptions {
    /// Training data in the lattice format, with the head of every bunsetsu.
    pub input: String,
    /// The model file to write.
    pub output: String,
    /// The model file of a chunker for the same dictionary, which the model
    /// file written starts from (default: a model file with the parser
    /// alone).
    pub chunker: Option<String>,
    /// The dictionary the model is for: `"ipadic"` (default), `"unidic"`,
    /// `"unidic-cwj"` or `"unidic-csj"`.
    pub dictionary: Option<String>,
    /// The groups of features (default: every group but `agree`).
    pub features: Option<String>,
    /// `"dcd"` (dual coordinate descent, default) or `"pa"`
    /// (passive-aggressive).
    pub algorithm: Option<String>,
    /// The cost, finite and > 0 (default: the one of the algorithm).
    pub cost: Option<f64>,
    /// The passes of `"pa"`, an integer of 1 or more (default: 10).
    pub iterations: Option<f64>,
    /// Whether `"pa"` averages its weights (default: `false`).
    pub averaged: Option<bool>,
    /// `"hashed"` (default) or `"exact"`.
    pub pairs: Option<String>,
    /// With `"exact"`, the decisions a pair has to be in (default: 1).
    pub min_support: Option<f64>,
    /// With `"hashed"`, the bits of the table, 1 to 30 (default: 22).
    pub bits: Option<f64>,
    /// The times a feature has to be seen (default: 1).
    pub min_count: Option<f64>,
    /// With `"exact"`, how close to 0 the weight of a pair is left out,
    /// finite and >= 0 (default: 0).
    pub pair_threshold: Option<f64>,
    /// `"i8"` (default), `"i16"` or `"f32"`.
    pub quantization: Option<String>,
    /// With `"dcd"`, the seed of the order of the decisions (default: 1).
    pub seed: Option<f64>,
}

/// Trains the parser of a dependency model on a file of training data and
/// writes a model file with it, as `lindera dependency train-parser` does:
/// the parser is added to the model file of the chunker when one is given.
/// Prints the summary to the standard error.
///
/// # Arguments
///
/// * `options` - The files and the settings.
///
/// # Returns
///
/// Nothing, or an `InvalidArg` error for a setting that is not accepted
/// (before any file is read) or a model file of a chunker for another
/// dictionary or without a chunker, or a `GenericFailure` error for a file
/// that cannot be read or written or training data that cannot be trained
/// on.
#[napi(catch_unwind)]
pub fn train_parser(options: TrainParserOptions) -> napi::Result<()> {
    let mut config = CoreParserTrainerConfig::new();
    if let Some(dictionary) = options.dictionary.as_deref() {
        config.set_dictionary(dictionary).map_err(error_of)?;
    }
    config
        .set_features(options.features.as_deref())
        .map_err(error_of)?;
    if let Some(algorithm) = options.algorithm.as_deref() {
        config.set_algorithm(algorithm).map_err(error_of)?;
    }
    if let Some(cost) = options.cost {
        positive_float_argument("cost", cost).map_err(invalid_arg)?;
    }
    config.set_cost(options.cost).map_err(error_of)?;
    if let Some(Positive(iterations)) =
        optional_integer_arg::<Positive<u32>>("iterations", options.iterations)?
    {
        config.set_iterations(iterations).map_err(error_of)?;
    }
    config.set_averaged(options.averaged.unwrap_or(false));
    if let Some(pairs) = options.pairs.as_deref() {
        config.set_pairs(pairs).map_err(error_of)?;
    }
    if let Some(min_support) = optional_integer_arg::<u32>("minSupport", options.min_support)? {
        config.set_min_support(min_support);
    }
    if let Some(bits) = optional_integer_arg::<u32>("bits", options.bits)? {
        config.set_bits(bits).map_err(error_of)?;
    }
    if let Some(min_count) = optional_integer_arg::<u32>("minCount", options.min_count)? {
        config.set_min_count(min_count);
    }
    if let Some(pair_threshold) = options.pair_threshold {
        let pair_threshold =
            non_negative_float_argument("pairThreshold", pair_threshold).map_err(invalid_arg)?;
        config
            .set_pair_threshold(pair_threshold)
            .map_err(error_of)?;
    }
    if let Some(quantization) = options.quantization.as_deref() {
        config.set_quantization(quantization).map_err(error_of)?;
    }
    if let Some(seed) = optional_integer_arg::<u64>("seed", options.seed)? {
        config.set_seed(seed);
    }
    config.input = Some(PathBuf::from(options.input));
    config.output = Some(PathBuf::from(options.output));
    config.chunker = options.chunker.map(PathBuf::from);
    dependency_trainer::train_parser(&config).map_err(error_of)
}
