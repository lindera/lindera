//! Training functionality for custom morphological models.
//!
//! This module provides functions for training custom morphological analysis models
//! from annotated corpora. Requires the `train` feature.

// The lines go through `console`, which does not panic when a standard stream
// is full or closed, as `println!` does (#1312).
#![cfg_attr(not(test), deny(clippy::print_stdout, clippy::print_stderr))]

use std::fs::File;
use std::path::Path;

use lindera::dictionary::trainer::{
    Corpus, DEFAULT_ELASTIC_NET_L1_RATIO, DEFAULT_ETA, DEFAULT_LAMBDA, Model,
    ParseRegularizationTypeError, RegularizationType, SerializableModel, Trainer, TrainerConfig,
    console::{self, Stream},
};
use lindera_binding::argument::{Positive, non_negative_float_argument, unit_interval_argument};

use crate::error::to_napi_error;
use crate::util::optional_integer_arg;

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
    // Check the settings before touching any file.
    let invalid_arg = |message: String| napi::Error::new(napi::Status::InvalidArg, message);
    let regularization = match options.regularization.as_deref() {
        Some(name) => name
            .parse()
            .map_err(|e: ParseRegularizationTypeError| invalid_arg(e.to_string()))?,
        None => RegularizationType::default(),
    };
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
    let max_iter = optional_integer_arg::<Positive<u64>>("maxIter", options.max_iter)?
        .map_or(100, |Positive(n)| n);
    let num_threads = optional_integer_arg::<Positive<usize>>("maxThreads", options.max_threads)?
        .map_or_else(num_cpus::get, |Positive(n)| n);

    let seed_path = Path::new(&options.seed);
    let corpus_path = Path::new(&options.corpus);
    let char_def_path = Path::new(&options.char_def);
    let unk_def_path = Path::new(&options.unk_def);
    let feature_def_path = Path::new(&options.feature_def);
    let rewrite_def_path = Path::new(&options.rewrite_def);
    let output_path = Path::new(&options.output);

    // Validate input files
    for (path, name) in [
        (seed_path, "seed"),
        (corpus_path, "corpus"),
        (char_def_path, "charDef"),
        (unk_def_path, "unkDef"),
        (feature_def_path, "featureDef"),
        (rewrite_def_path, "rewriteDef"),
    ] {
        if !path.exists() {
            return Err(napi::Error::new(
                napi::Status::InvalidArg,
                format!("{} file does not exist: {}", name, path.display()),
            ));
        }
    }

    // Load configuration
    let config = TrainerConfig::from_paths(
        seed_path,
        char_def_path,
        unk_def_path,
        feature_def_path,
        rewrite_def_path,
    )
    .map_err(|e| to_napi_error(format!("Failed to load trainer configuration: {e}")))?;

    // Initialize trainer
    let trainer = Trainer::new(config)
        .map_err(|e| to_napi_error(format!("Failed to initialize trainer: {e}")))?
        .regularization_cost(lambda)
        .regularization_type(regularization, elastic_net_l1_ratio)
        .max_iter(max_iter)
        .eta(eta)
        .num_threads(num_threads);

    // Load corpus
    let corpus_file = File::open(corpus_path)
        .map_err(|e| to_napi_error(format!("Failed to open corpus file: {e}")))?;
    let corpus = Corpus::from_reader(corpus_file)
        .map_err(|e| to_napi_error(format!("Failed to load corpus: {e}")))?;

    console::write_line(
        Stream::Stdout,
        format_args!("Training with {} examples...", corpus.len()),
    );

    // Train model
    let model = trainer
        .train(corpus)
        .map_err(|e| to_napi_error(format!("Training failed: {e}")))?;

    // Save model
    if let Some(parent) = output_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| to_napi_error(format!("Failed to create output directory: {e}")))?;
    }

    let mut output_file = File::create(output_path)
        .map_err(|e| to_napi_error(format!("Failed to create output file: {e}")))?;

    model
        .write_model(&mut output_file)
        .map_err(|e| to_napi_error(format!("Failed to write model: {e}")))?;

    console::write_line(
        Stream::Stdout,
        format_args!("Model saved to {}", output_path.display()),
    );
    Ok(())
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
    let output_path = Path::new(&options.output);
    let metadata_path = options.metadata.as_deref().map(Path::new);

    if !model_path.exists() {
        return Err(napi::Error::new(
            napi::Status::InvalidArg,
            format!("Model file does not exist: {}", model_path.display()),
        ));
    }
    if let Some(metadata_path) = metadata_path
        && !metadata_path.exists()
    {
        return Err(napi::Error::new(
            napi::Status::InvalidArg,
            format!("Metadata file does not exist: {}", metadata_path.display()),
        ));
    }

    // Load trained model
    let model_file = File::open(model_path)
        .map_err(|e| to_napi_error(format!("Failed to open model file: {e}")))?;

    let serializable_model: SerializableModel = Model::read_model(model_file)
        .map_err(|e| to_napi_error(format!("Failed to load model: {e}")))?;

    // Export dictionary files
    let files_created = serializable_model
        .export(output_path, metadata_path)
        .map_err(|e| to_napi_error(format!("Failed to export dictionary files: {e}")))?;

    if metadata_path.is_some() {
        console::write_line(
            Stream::Stdout,
            format_args!("Updated metadata.json with trained model values"),
        );
    }

    console::write_line(
        Stream::Stdout,
        format_args!("Dictionary files exported to: {}", output_path.display()),
    );
    console::write_line(Stream::Stdout, format_args!("Files created:"));
    for file in &files_created {
        console::write_line(Stream::Stdout, format_args!("  - {}", file.display()));
    }

    Ok(())
}
