//! Training functionality for custom morphological models.
//!
//! This module provides functions for training custom morphological analysis models
//! from annotated corpora. Requires the `train` feature.
//!
//! The steps of the training and of the export are those of
//! `lindera_binding::trainer`, which the C API uses too (#1550). This module
//! reads the options, checks them and the input files with the names of the
//! options, and makes the errors of Node.js.

use std::path::{Path, PathBuf};

use lindera::dictionary::trainer::{DEFAULT_ELASTIC_NET_L1_RATIO, DEFAULT_ETA, DEFAULT_LAMBDA};
use lindera_binding::argument::{Positive, non_negative_float_argument, unit_interval_argument};
use lindera_binding::error::CoreError;
use lindera_binding::trainer::{self, CoreTrainerConfig};

use crate::error::to_napi_error;
use crate::util::optional_integer_arg;

/// The `InvalidArg` error of a setting.
fn invalid_arg(message: impl Into<String>) -> napi::Error {
    napi::Error::new(napi::Status::InvalidArg, message.into())
}

/// The `InvalidArg` error of a setting `CoreTrainerConfig` refused.
fn setting_error(err: CoreError) -> napi::Error {
    invalid_arg(err.message())
}

/// The error of a failure of `lindera_binding::trainer` once the files are
/// read: a `GenericFailure`, as it was before they used it.
fn failure(err: CoreError) -> napi::Error {
    to_napi_error(err.message())
}

/// Options for training a CRF model.
#[napi(object)]
pub struct TrainOptions {
    /// Path to the seed lexicon file (CSV format).
    pub seed: String,
    /// Path to the annotated training corpus.
    pub corpus: String,
    /// Path to the character definition file (char.def).
    pub char_def: String,
    /// Path to the unknown word definition file (unk.def).
    pub unk_def: String,
    /// Path to the feature definition file (feature.def).
    pub feature_def: String,
    /// Path to the rewrite rule definition file (rewrite.def).
    pub rewrite_def: String,
    /// Output path for the trained model file.
    pub output: String,
    /// Regularization coefficient, finite and >= 0 (default: 1.0); with L2,
    /// MeCab's `-c C` is `1 / C`, so 1.0 is MeCab's `-c 1.0`.
    /// Zero disables regularization for every type.
    pub lambda: Option<f64>,
    /// Maximum number of training iterations, an integer of 1 or more
    /// (default: 100).
    pub max_iter: Option<f64>,
    /// Number of threads, an integer of 1 or more (undefined = auto-detect
    /// CPU cores).
    pub max_threads: Option<f64>,
    /// Regularization type: `"l1"`, `"l2"` or `"elasticnet"` (in any case;
    /// also `"elastic_net"` or `"elastic-net"`) (default: `"l2"`).
    pub regularization: Option<String>,
    /// L1 ratio of Elastic Net regularization, between 0 and 1 (default:
    /// 0.5); used only with `"elasticnet"`.
    /// Zero uses only L2; one uses only L1.
    pub elastic_net_l1_ratio: Option<f64>,
    /// Tolerance of the convergence test, finite and >= 0 (default: 5e-5):
    /// training stops before `maxIter` once the relative change of the
    /// objective stays below it for 3 iterations in a row; 0 disables the
    /// test.
    pub eta: Option<f64>,
}

/// Trains a morphological analysis model from an annotated corpus.
///
/// # Arguments
///
/// * `options` - Training options containing file paths and parameters.
///
/// # Returns
///
/// Nothing, or an error. A `maxIter` or `maxThreads` that is not an integer
/// of 1 or more, and a `regularization`, `lambda`, `elasticNetL1Ratio` or
/// `eta` that is not accepted, are an `InvalidArg` error, raised before any
/// file is read.
#[napi(catch_unwind)]
pub fn train(options: TrainOptions) -> napi::Result<()> {
    // Check the settings before touching any file, with the names of the
    // options.
    let mut config = CoreTrainerConfig::new();
    if let Some(name) = options.regularization.as_deref() {
        config.set_regularization(name).map_err(setting_error)?;
    }
    let lambda = non_negative_float_argument("lambda", options.lambda.unwrap_or(DEFAULT_LAMBDA))
        .map_err(invalid_arg)?;
    let elastic_net_l1_ratio = unit_interval_argument(
        "elasticNetL1Ratio",
        options
            .elastic_net_l1_ratio
            .unwrap_or(DEFAULT_ELASTIC_NET_L1_RATIO),
    )
    .map_err(invalid_arg)?;
    let eta = non_negative_float_argument("eta", options.eta.unwrap_or(DEFAULT_ETA))
        .map_err(invalid_arg)?;
    let max_iter = optional_integer_arg::<Positive<u64>>("maxIter", options.max_iter)?;
    let max_threads = optional_integer_arg::<Positive<usize>>("maxThreads", options.max_threads)?;
    // The setters accept the values checked above; a setting left out keeps
    // the default.
    config.set_lambda(lambda).map_err(setting_error)?;
    config
        .set_elastic_net_l1_ratio(elastic_net_l1_ratio)
        .map_err(setting_error)?;
    config.set_eta(eta).map_err(setting_error)?;
    if let Some(Positive(max_iter)) = max_iter {
        config.set_max_iter(max_iter).map_err(setting_error)?;
    }
    if let Some(Positive(max_threads)) = max_threads {
        config
            .set_max_threads(Some(max_threads))
            .map_err(setting_error)?;
    }

    // The input files must exist.
    for (path, name) in [
        (&options.seed, "seed"),
        (&options.corpus, "corpus"),
        (&options.char_def, "charDef"),
        (&options.unk_def, "unkDef"),
        (&options.feature_def, "featureDef"),
        (&options.rewrite_def, "rewriteDef"),
    ] {
        let path = Path::new(path);
        if !path.exists() {
            return Err(invalid_arg(format!(
                "{} file does not exist: {}",
                name,
                path.display()
            )));
        }
    }
    config.seed = Some(PathBuf::from(options.seed));
    config.corpus = Some(PathBuf::from(options.corpus));
    config.char_def = Some(PathBuf::from(options.char_def));
    config.unk_def = Some(PathBuf::from(options.unk_def));
    config.feature_def = Some(PathBuf::from(options.feature_def));
    config.rewrite_def = Some(PathBuf::from(options.rewrite_def));
    config.output = Some(PathBuf::from(options.output));

    trainer::train(&config).map_err(failure)
}

/// Options for exporting a trained model.
#[napi(object)]
pub struct ExportOptions {
    /// Path to the trained model file (.dat).
    pub model: String,
    /// Output directory for dictionary source files.
    pub output: String,
    /// Optional path to a base metadata.json file.
    pub metadata: Option<String>,
}

/// Exports dictionary files from a trained model.
///
/// Writes the files `lindera dictionary export` writes, with the same method
/// (`SerializableModel::export`): `lex.csv`, `matrix.def`, `unk.def`,
/// `char.def`, `feature.def`, `rewrite.def`, `left-id.def` and
/// `right-id.def`, and `metadata.json` when `options.metadata` is given.
///
/// # Arguments
///
/// * `options` - Export options containing file paths.
#[napi(catch_unwind)]
pub fn export_model(options: ExportOptions) -> napi::Result<()> {
    let model_path = Path::new(&options.model);
    let metadata_path = options.metadata.as_deref().map(Path::new);

    // The model and the metadata must exist.
    if !model_path.exists() {
        return Err(invalid_arg(format!(
            "Model file does not exist: {}",
            model_path.display()
        )));
    }
    if let Some(metadata_path) = metadata_path
        && !metadata_path.exists()
    {
        return Err(invalid_arg(format!(
            "Metadata file does not exist: {}",
            metadata_path.display()
        )));
    }

    trainer::export(model_path, Path::new(&options.output), metadata_path).map_err(failure)
}
