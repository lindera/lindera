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
use lindera_binding::dependency_trainer::{
    self, CoreChunkerTrainerConfig, CoreParserTrainerConfig,
};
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

    /// Trains the chunker of a dependency model on a file of training data
    /// and writes a model file with it, as `lindera dependency train-chunker`
    /// does, printing the summary to the standard error (#1544).
    ///
    /// # Arguments
    ///
    /// * `input` - Training data in the lattice format, with the bunsetsu.
    /// * `output` - The model file to write.
    /// * `dictionary` - `'ipadic'` (default), `'unidic'`, `'unidic-cwj'` or
    ///   `'unidic-csj'`.
    /// * `template` - A file with the template (default: the one of the
    ///   dictionary).
    /// * `columns` - The columns the template reads, as `'surface,pos,cform'`
    ///   (default: those of the dictionary).
    /// * `regularization` - `'l1'` (default) or `'l2'`.
    /// * `lambda` - The regularization coefficient, finite and >= 0
    ///   (default: the one of the dictionary).
    /// * `max_iterations` - The largest number of iterations, 1 or more
    ///   (default: 1000).
    /// * `eta` - The tolerance of the convergence test, finite and >= 0.
    /// * `threads` - The number of threads, 1 or more (default: the CPUs).
    /// * `sentences_only` - Train on the sentences alone, without the texts
    ///   made from them (default: `false`).
    ///
    /// `null` selects the default of each optional parameter. A setting that
    /// is not accepted throws a `ValueError` before any file is read; so does
    /// a file that cannot be read or written, or training data that cannot
    /// be trained on.
    #[allow(clippy::too_many_arguments)]
    pub fn train_chunker(
        input: String,
        output: String,
        dictionary: Option<String>,
        template: Option<String>,
        columns: Option<String>,
        regularization: Option<String>,
        lambda: Option<f64>,
        max_iterations: Option<i64>,
        eta: Option<f64>,
        threads: Option<i64>,
        sentences_only: Option<bool>,
    ) -> PhpResult<()> {
        let mut config = CoreChunkerTrainerConfig::new();
        if let Some(dictionary) = dictionary.as_deref() {
            config.set_dictionary(dictionary).map_err(value_error)?;
        }
        config
            .set_columns(columns.as_deref())
            .map_err(value_error)?;
        if let Some(regularization) = regularization.as_deref() {
            config
                .set_regularization(regularization)
                .map_err(value_error)?;
        }
        config.set_lambda(lambda).map_err(value_error)?;
        if let Some(Positive(max_iterations)) =
            nullable_int_arg::<Positive<u64>>("max_iterations", max_iterations)?
        {
            config
                .set_max_iterations(max_iterations)
                .map_err(value_error)?;
        }
        config.set_eta(eta).map_err(value_error)?;
        let threads = nullable_int_arg::<Positive<usize>>("threads", threads)?;
        config
            .set_threads(threads.map(|Positive(threads)| threads))
            .map_err(value_error)?;
        config.set_sentences_only(sentences_only.unwrap_or(false));
        config.input = Some(PathBuf::from(input));
        config.output = Some(PathBuf::from(output));
        config.template = template.map(PathBuf::from);
        dependency_trainer::train_chunker(&config).map_err(value_error)
    }

    /// Trains the parser of a dependency model on a file of training data
    /// and writes a model file with it, as `lindera dependency train-parser`
    /// does: the parser is added to the model file of the chunker when one
    /// is given. Prints the summary to the standard error (#1544).
    ///
    /// # Arguments
    ///
    /// * `input` - Training data in the lattice format, with the head of
    ///   every bunsetsu.
    /// * `output` - The model file to write.
    /// * `chunker` - The model file of a chunker for the same dictionary
    ///   (default: a model file with the parser alone).
    /// * `dictionary` - `'ipadic'` (default), `'unidic'`, `'unidic-cwj'` or
    ///   `'unidic-csj'`.
    /// * `features` - The groups of features (default: every group but
    ///   `agree`).
    /// * `algorithm` - `'dcd'` (default) or `'pa'`.
    /// * `cost` - The cost, finite and > 0 (default: the one of the
    ///   algorithm).
    /// * `iterations` - The passes of `'pa'`, 1 or more (default: 10).
    /// * `averaged` - Whether `'pa'` averages its weights (default: `false`).
    /// * `pairs` - `'hashed'` (default) or `'exact'`.
    /// * `min_support` - With `'exact'`, the decisions a pair has to be in
    ///   (default: 1).
    /// * `bits` - With `'hashed'`, the bits of the table, 1 to 30 (default:
    ///   22).
    /// * `min_count` - The times a feature has to be seen (default: 1).
    /// * `pair_threshold` - With `'exact'`, how close to 0 the weight of a
    ///   pair is left out, finite and >= 0 (default: 0).
    /// * `quantization` - `'i8'` (default), `'i16'` or `'f32'`.
    /// * `seed` - With `'dcd'`, the seed of the order of the decisions
    ///   (default: 1).
    ///
    /// `null` selects the default of each optional parameter. A setting that
    /// is not accepted throws a `ValueError` before any file is read; so does
    /// a file that cannot be read or written, a model file of a chunker that
    /// cannot be used, or training data that cannot be trained on.
    #[allow(clippy::too_many_arguments)]
    pub fn train_parser(
        input: String,
        output: String,
        chunker: Option<String>,
        dictionary: Option<String>,
        features: Option<String>,
        algorithm: Option<String>,
        cost: Option<f64>,
        iterations: Option<i64>,
        averaged: Option<bool>,
        pairs: Option<String>,
        min_support: Option<i64>,
        bits: Option<i64>,
        min_count: Option<i64>,
        pair_threshold: Option<f64>,
        quantization: Option<String>,
        seed: Option<i64>,
    ) -> PhpResult<()> {
        let mut config = CoreParserTrainerConfig::new();
        if let Some(dictionary) = dictionary.as_deref() {
            config.set_dictionary(dictionary).map_err(value_error)?;
        }
        config
            .set_features(features.as_deref())
            .map_err(value_error)?;
        if let Some(algorithm) = algorithm.as_deref() {
            config.set_algorithm(algorithm).map_err(value_error)?;
        }
        config.set_cost(cost).map_err(value_error)?;
        if let Some(Positive(iterations)) =
            nullable_int_arg::<Positive<u32>>("iterations", iterations)?
        {
            config.set_iterations(iterations).map_err(value_error)?;
        }
        config.set_averaged(averaged.unwrap_or(false));
        if let Some(pairs) = pairs.as_deref() {
            config.set_pairs(pairs).map_err(value_error)?;
        }
        if let Some(min_support) = nullable_int_arg::<u32>("min_support", min_support)? {
            config.set_min_support(min_support);
        }
        if let Some(bits) = nullable_int_arg::<u32>("bits", bits)? {
            config.set_bits(bits).map_err(value_error)?;
        }
        if let Some(min_count) = nullable_int_arg::<u32>("min_count", min_count)? {
            config.set_min_count(min_count);
        }
        if let Some(pair_threshold) = pair_threshold {
            config
                .set_pair_threshold(pair_threshold)
                .map_err(value_error)?;
        }
        if let Some(quantization) = quantization.as_deref() {
            config.set_quantization(quantization).map_err(value_error)?;
        }
        if let Some(seed) = nullable_int_arg::<u64>("seed", seed)? {
            config.set_seed(seed);
        }
        config.input = Some(PathBuf::from(input));
        config.output = Some(PathBuf::from(output));
        config.chunker = chunker.map(PathBuf::from);
        dependency_trainer::train_parser(&config).map_err(value_error)
    }
}
