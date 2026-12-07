//! Training functionality for custom morphological models.
//!
//! This module provides functions for training custom morphological analysis models
//! from annotated corpora.
//!
//! The steps of the training and of the export are those of
//! `lindera_binding::trainer`, which the C API uses too (#1550). This module
//! reads the arguments, checks them and the input files with the names of
//! the signatures, and raises the exceptions of Ruby.

use std::path::{Path, PathBuf};

use magnus::scan_args::{get_kwargs, scan_args};
use magnus::{Error, Integer, RHash, Ruby, Value, function};

use lindera::dictionary::trainer::{DEFAULT_ELASTIC_NET_L1_RATIO, DEFAULT_ETA, DEFAULT_LAMBDA};
use lindera_binding::argument::{Positive, non_negative_float_argument, unit_interval_argument};
use lindera_binding::error::CoreError;
use lindera_binding::trainer::{self, CoreTrainerConfig};

use crate::error::to_magnus_error;
use crate::util::optional_integer_arg;

/// The `RuntimeError` of a failure of `lindera_binding::trainer` once the
/// files are read, as it was before they used it.
///
/// # Arguments
///
/// * `ruby` - Ruby runtime handle.
/// * `err` - The error.
fn failure(ruby: &Ruby, err: CoreError) -> Error {
    to_magnus_error(ruby, err.message().to_string())
}

/// Trains a morphological analysis model from an annotated corpus.
///
/// Ruby signature: `Lindera.train(seed, corpus, char_def, unk_def,
/// feature_def, rewrite_def, output, lambda = nil, max_iter = nil,
/// max_threads = nil, regularization: nil, elastic_net_l1_ratio: nil,
/// eta: nil)`.
///
/// # Arguments
///
/// * `ruby` - Ruby runtime handle (passed by magnus, not by the caller).
/// * `args` - The Ruby arguments:
///   * `seed` - Seed lexicon file path (CSV format).
///   * `corpus` - Training corpus file path (annotated text).
///   * `char_def` - Character definition file path (char.def).
///   * `unk_def` - Unknown word definition file path (unk.def).
///   * `feature_def` - Feature definition file path (feature.def).
///   * `rewrite_def` - Rewrite rule definition file path (rewrite.def).
///   * `output` - Output model file path.
///   * `lambda` - Regularization coefficient, finite and >= 0, default
///     (also for `nil`): 1.0; with L2, MeCab's `-c C` is `1 / C`, so 1.0 is
///     MeCab's `-c 1.0`.
///     Zero disables regularization for every type.
///   * `max_iter` - Maximum number of iterations, 1 or more, default: 100.
///   * `max_threads` - Maximum number of threads, 1 or more (nil =
///     auto-detect CPU cores).
///   * `regularization:` - Regularization type: `"l1"`, `"l2"` or
///     `"elasticnet"` (in any case; also `"elastic_net"` or
///     `"elastic-net"`), default (also for `nil`): `"l2"`.
///   * `elastic_net_l1_ratio:` - L1 ratio of Elastic Net regularization,
///     between 0 and 1, default (also for `nil`): 0.5; used only with
///     `"elasticnet"`.
///     Zero uses only L2; one uses only L1.
///   * `eta:` - Tolerance of the convergence test, finite and >= 0, default
///     (also for `nil`): 5e-5: training stops before `max_iter` once the
///     relative change of the objective stays below it for 3 iterations in
///     a row; 0 disables the test.
///
/// # Returns
///
/// `Ok(())` on success; checked before the files, an `ArgumentError` for a
/// wrong number of arguments, an unknown keyword or an unknown
/// `regularization`, and a `RangeError` for a `lambda`, `max_iter`,
/// `max_threads`, `elastic_net_l1_ratio` or `eta` outside its range; then an
/// `ArgumentError` for a missing input file, or a `RuntimeError` when
/// training fails.
fn train(ruby: &Ruby, args: &[Value]) -> Result<(), Error> {
    let args = scan_args::<
        (String, String, String, String, String, String, String),
        (
            Option<Option<f64>>,
            Option<Option<Integer>>,
            Option<Option<Integer>>,
        ),
        (),
        (),
        RHash,
        (),
    >(args)?;
    let (seed, corpus, char_def, unk_def, feature_def, rewrite_def, output) = args.required;
    let (lambda, max_iter, max_threads) = args.optional;
    let keywords = get_kwargs::<
        _,
        (),
        (
            Option<Option<String>>,
            Option<Option<f64>>,
            Option<Option<f64>>,
        ),
        (),
    >(
        args.keywords,
        &[],
        &["regularization", "elastic_net_l1_ratio", "eta"],
    )?;
    let (regularization, elastic_net_l1_ratio, eta) = keywords.optional;

    // Check the settings before touching any file, with the names of the
    // signature.
    let range_error = |message: String| Error::new(ruby.exception_range_error(), message);
    let mut config = CoreTrainerConfig::new();
    if let Some(name) = regularization.flatten() {
        config
            .set_regularization(&name)
            .map_err(|err| Error::new(ruby.exception_arg_error(), err.message().to_string()))?;
    }
    let lambda_val =
        non_negative_float_argument("lambda", lambda.flatten().unwrap_or(DEFAULT_LAMBDA))
            .map_err(range_error)?;
    let elastic_net_l1_ratio = unit_interval_argument(
        "elastic_net_l1_ratio",
        elastic_net_l1_ratio
            .flatten()
            .unwrap_or(DEFAULT_ELASTIC_NET_L1_RATIO),
    )
    .map_err(range_error)?;
    let eta = non_negative_float_argument("eta", eta.flatten().unwrap_or(DEFAULT_ETA))
        .map_err(range_error)?;
    let max_iter: Option<Positive<u64>> =
        optional_integer_arg(ruby, "max_iter", max_iter.flatten())?;
    let max_threads: Option<Positive<usize>> =
        optional_integer_arg(ruby, "max_threads", max_threads.flatten())?;
    // The setters accept the values checked above; a setting left out keeps
    // the default.
    let setting_error = |err: CoreError| range_error(err.message().to_string());
    config.set_lambda(lambda_val).map_err(setting_error)?;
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
        (&seed, "seed"),
        (&corpus, "corpus"),
        (&char_def, "char_def"),
        (&unk_def, "unk_def"),
        (&feature_def, "feature_def"),
        (&rewrite_def, "rewrite_def"),
    ] {
        let path = Path::new(path);
        if !path.exists() {
            return Err(Error::new(
                ruby.exception_arg_error(),
                format!("{} file does not exist: {}", name, path.display()),
            ));
        }
    }
    config.seed = Some(PathBuf::from(seed));
    config.corpus = Some(PathBuf::from(corpus));
    config.char_def = Some(PathBuf::from(char_def));
    config.unk_def = Some(PathBuf::from(unk_def));
    config.feature_def = Some(PathBuf::from(feature_def));
    config.rewrite_def = Some(PathBuf::from(rewrite_def));
    config.output = Some(PathBuf::from(output));

    trainer::train(&config).map_err(|err| failure(ruby, err))
}

/// Export dictionary files from trained model.
///
/// Writes the files `lindera dictionary export` writes, with the same method
/// (`SerializableModel::export`): `lex.csv`, `matrix.def`, `unk.def`,
/// `char.def`, `feature.def`, `rewrite.def`, `left-id.def` and
/// `right-id.def`, and `metadata.json` when `metadata` is given.
///
/// # Arguments
///
/// * `ruby` - Ruby runtime handle.
/// * `model` - Trained model file path (.dat format).
/// * `output` - Output directory path.
/// * `metadata` - Optional base metadata.json file to update with trained model values.
///
/// # Returns
///
/// `Ok(())` on success, or a Magnus `Error` on failure.
fn export(
    ruby: &Ruby,
    model: String,
    output: String,
    metadata: Option<String>,
) -> Result<(), Error> {
    let model_path = Path::new(&model);
    let metadata_path = metadata.as_deref().map(Path::new);

    // The model and the metadata must exist.
    if !model_path.exists() {
        return Err(Error::new(
            ruby.exception_arg_error(),
            format!("Model file does not exist: {}", model_path.display()),
        ));
    }
    if let Some(metadata_path) = metadata_path
        && !metadata_path.exists()
    {
        return Err(Error::new(
            ruby.exception_arg_error(),
            format!("Metadata file does not exist: {}", metadata_path.display()),
        ));
    }

    trainer::export(model_path, Path::new(&output), metadata_path).map_err(|err| failure(ruby, err))
}

/// Defines train and export module functions in the given Ruby module.
///
/// # Arguments
///
/// * `_ruby` - Ruby runtime handle.
/// * `module` - Parent Ruby module.
///
/// # Returns
///
/// `Ok(())` on success, or a Magnus `Error` on failure.
pub fn define(_ruby: &Ruby, module: &magnus::RModule) -> Result<(), Error> {
    module.define_module_function("train", function!(train, -1))?;
    module.define_module_function("export", function!(export, 3))?;
    Ok(())
}
