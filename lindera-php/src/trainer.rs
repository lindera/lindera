//! Training functionality for custom morphological models in PHP.
//!
//! This module provides the PhpTrainer class with static methods for training
//! custom morphological analysis models from annotated corpora.
//!
//! The steps of the training and of the export are those of
//! `lindera_binding::trainer`, which the C API uses too (#1550). This module
//! reads the arguments, checks them and the input files with the names of
//! the signatures, and throws the exceptions of PHP.

use std::path::{Path, PathBuf};

use ext_php_rs::prelude::*;

use lindera::dictionary::trainer::{DEFAULT_ELASTIC_NET_L1_RATIO, DEFAULT_ETA, DEFAULT_LAMBDA};
use lindera_binding::argument::{Positive, non_negative_float_argument, unit_interval_argument};
use lindera_binding::error::CoreError;
use lindera_binding::trainer::{self, CoreTrainerConfig};

use crate::convert::nullable_int_arg;
use crate::error::lindera_value_err;

/// The `ValueError` of an error of `lindera_binding::trainer`: every error of
/// the training and of the export is one, as it was before they used it.
fn value_error(err: CoreError) -> PhpException {
    lindera_value_err(err.message())
}

/// Trainer for morphological analysis models.
///
/// Provides static methods for training and exporting models.
#[php_class]
#[php(name = "Lindera\\Trainer")]
pub struct PhpTrainer;

#[php_impl]
impl PhpTrainer {
    /// Trains a morphological analysis model from an annotated corpus.
    ///
    /// # Arguments
    ///
    /// * `seed` - Seed lexicon file path (CSV format).
    /// * `corpus` - Training corpus file path (annotated text).
    /// * `char_def` - Character definition file path (char.def).
    /// * `unk_def` - Unknown word definition file path (unk.def).
    /// * `feature_def` - Feature definition file path (feature.def).
    /// * `rewrite_def` - Rewrite rule definition file path (rewrite.def).
    /// * `output` - Output model file path.
    /// * `lambda` - Regularization coefficient, finite and >= 0, default:
    ///   1.0; with L2, MeCab's `-c C` is `1 / C`, so 1.0 is MeCab's `-c 1.0`.
    ///   Zero disables regularization for every type.
    ///   An `int` is widened to a float, as for a PHP `float` parameter.
    /// * `max_iter` - Maximum number of iterations, 1 or more, default: 100.
    /// * `max_threads` - Maximum number of threads, 1 or more (null =
    ///   auto-detect CPU cores).
    /// * `regularization` - Regularization type: `'l1'`, `'l2'` or
    ///   `'elasticnet'` (in any case; also `'elastic_net'` or
    ///   `'elastic-net'`), default: `'l2'`.
    /// * `elastic_net_l1_ratio` - L1 ratio of Elastic Net regularization,
    ///   between 0 and 1, default: 0.5; used only with `'elasticnet'`.
    ///   Zero uses only L2; one uses only L1.
    /// * `eta` - Tolerance of the convergence test, finite and >= 0,
    ///   default: 5e-5: training stops before `max_iter` once the relative
    ///   change of the objective stays below it for 3 iterations in a row; 0
    ///   disables the test.
    ///
    /// `null` selects the default of each optional parameter. A value of
    /// another type throws instead of selecting the default, and a `max_iter`
    /// or `max_threads` below 1, an unknown `regularization`, and a
    /// `lambda`, `elastic_net_l1_ratio` or `eta` outside its range throw a
    /// `ValueError` before any file is read.
    #[allow(clippy::too_many_arguments)]
    pub fn train(
        seed: String,
        corpus: String,
        char_def: String,
        unk_def: String,
        feature_def: String,
        rewrite_def: String,
        output: String,
        lambda: Option<f64>,
        max_iter: Option<i64>,
        max_threads: Option<i64>,
        regularization: Option<String>,
        elastic_net_l1_ratio: Option<f64>,
        eta: Option<f64>,
    ) -> PhpResult<()> {
        // Check the settings before touching any file, with the names of the
        // signature.
        let mut config = CoreTrainerConfig::new();
        if let Some(name) = regularization.as_deref() {
            config.set_regularization(name).map_err(value_error)?;
        }
        let lambda_val = non_negative_float_argument("lambda", lambda.unwrap_or(DEFAULT_LAMBDA))
            .map_err(lindera_value_err)?;
        let elastic_net_l1_ratio = unit_interval_argument(
            "elastic_net_l1_ratio",
            elastic_net_l1_ratio.unwrap_or(DEFAULT_ELASTIC_NET_L1_RATIO),
        )
        .map_err(lindera_value_err)?;
        let eta = non_negative_float_argument("eta", eta.unwrap_or(DEFAULT_ETA))
            .map_err(lindera_value_err)?;
        let max_iter = nullable_int_arg::<Positive<u64>>("max_iter", max_iter)?;
        let max_threads = nullable_int_arg::<Positive<usize>>("max_threads", max_threads)?;
        // The setters accept the values checked above; a setting left out
        // keeps the default.
        config.set_lambda(lambda_val).map_err(value_error)?;
        config
            .set_elastic_net_l1_ratio(elastic_net_l1_ratio)
            .map_err(value_error)?;
        config.set_eta(eta).map_err(value_error)?;
        if let Some(Positive(max_iter)) = max_iter {
            config.set_max_iter(max_iter).map_err(value_error)?;
        }
        if let Some(Positive(max_threads)) = max_threads {
            config
                .set_max_threads(Some(max_threads))
                .map_err(value_error)?;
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
                return Err(lindera_value_err(format!(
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

    /// Exports dictionary files from a trained model.
    ///
    /// Writes the files `lindera dictionary export` writes, with the same method
    /// (`SerializableModel::export`): `lex.csv`, `matrix.def`, `unk.def`,
    /// `char.def`, `feature.def`, `rewrite.def`, `left-id.def` and
    /// `right-id.def`, and `metadata.json` when `metadata` is given.
    ///
    /// # Arguments
    ///
    /// * `model` - Trained model file path (.dat format).
    /// * `output` - Output directory path.
    /// * `metadata` - Optional base metadata.json file to update. A value of
    ///   another type than `string` or `null` throws instead of leaving it out.
    ///
    /// # Returns
    ///
    /// `Ok(())` on success, or a `ValueError` on failure.
    pub fn export(model: String, output: String, metadata: Option<String>) -> PhpResult<()> {
        let model_path = Path::new(&model);
        let metadata_path = metadata.as_deref().map(Path::new);

        // The model and the metadata must exist.
        if !model_path.exists() {
            return Err(lindera_value_err(format!(
                "Model file does not exist: {}",
                model_path.display()
            )));
        }
        if let Some(metadata_path) = metadata_path
            && !metadata_path.exists()
        {
            return Err(lindera_value_err(format!(
                "Metadata file does not exist: {}",
                metadata_path.display()
            )));
        }

        trainer::export(model_path, Path::new(&output), metadata_path).map_err(value_error)
    }
}
