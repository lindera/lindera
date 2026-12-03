//! Training a dictionary, shared by the bindings.
//!
//! [`CoreTrainerConfig`] holds the settings of a training, with the defaults
//! and the checks `lindera dictionary train` and the training functions of
//! the bindings have. [`train`] trains a model from them and writes it, and
//! [`export`] writes the source files of a dictionary from a model, as
//! `lindera dictionary export` does.
//!
//! The settings and their checks need no feature. [`train`], [`export`] and
//! the name of a regularization need the feature `train`: without it they
//! fail with an [`ErrorKind::Runtime`] error, so a binding
//! that always has its training functions (the C API) calls them in every
//! build.

// The lines go through `console`, which does not panic when a standard stream
// is full or closed, as `println!` does (#1312).
#![cfg_attr(not(test), deny(clippy::print_stdout, clippy::print_stderr))]

#[cfg(feature = "train")]
use std::fs::File;
use std::path::{Path, PathBuf};

#[cfg(feature = "train")]
use lindera::dictionary::trainer::{
    Corpus, Model, RegularizationType, SerializableModel, Trainer, TrainerConfig,
    console::{self, Stream},
};

use crate::argument::{
    Positive, integer_argument_message, non_negative_float_argument, unit_interval_argument,
};
use crate::error::{CoreError, CoreResult, ErrorKind};

/// The default regularization coefficient: with L2, the coefficient of
/// MeCab's `-c 1.0`.
pub const DEFAULT_LAMBDA: f64 = 1.0;
/// The default maximum number of iterations.
pub const DEFAULT_MAX_ITER: u64 = 100;
/// The default L1 ratio of Elastic Net regularization.
pub const DEFAULT_ELASTIC_NET_L1_RATIO: f64 = 0.5;
/// The default tolerance of the convergence test.
pub const DEFAULT_ETA: f64 = 5e-5;

// The defaults are written here so that the settings need no feature; with
// the feature they must be those of lindera.
#[cfg(feature = "train")]
const _: () = {
    assert!(DEFAULT_LAMBDA == lindera::dictionary::trainer::DEFAULT_LAMBDA);
    assert!(
        DEFAULT_ELASTIC_NET_L1_RATIO == lindera::dictionary::trainer::DEFAULT_ELASTIC_NET_L1_RATIO
    );
    assert!(DEFAULT_ETA == lindera::dictionary::trainer::DEFAULT_ETA);
};

/// The error of what needs the feature `train` in a build without it.
///
/// # Arguments
///
/// * `what` - What was asked for, as the start of a sentence (for example
///   `"Training"`).
///
/// # Returns
///
/// An [`ErrorKind::Runtime`] error that names the feature.
#[cfg(not(feature = "train"))]
fn without_the_feature(what: &str) -> CoreError {
    CoreError::new(
        ErrorKind::Runtime,
        format!("{what} needs the feature `train`, which this build does not have"),
    )
}

/// The settings of a training: the files it reads and writes, and how it
/// regularizes and stops.
///
/// A new one has the defaults of `lindera dictionary train`: a
/// regularization coefficient of 1.0, at most 100 iterations, as many threads
/// as the machine has CPUs, L2 regularization, an Elastic Net L1 ratio of
/// 0.5, and a convergence tolerance of 5e-5. The files have no default:
/// [`train`] fails when one is not set.
#[derive(Clone, Debug)]
pub struct CoreTrainerConfig {
    /// The seed lexicon (CSV).
    pub seed: Option<PathBuf>,
    /// The training corpus (annotated text).
    pub corpus: Option<PathBuf>,
    /// The character definition (`char.def`).
    pub char_def: Option<PathBuf>,
    /// The unknown word definition (`unk.def`).
    pub unk_def: Option<PathBuf>,
    /// The feature definition (`feature.def`).
    pub feature_def: Option<PathBuf>,
    /// The rewrite rules (`rewrite.def`).
    pub rewrite_def: Option<PathBuf>,
    /// The model file to write.
    pub output: Option<PathBuf>,
    /// The regularization coefficient: finite and 0 or more.
    lambda: f64,
    /// The maximum number of iterations: 1 or more.
    max_iter: u64,
    /// The maximum number of threads: 1 or more, or `None` for as many as
    /// the machine has CPUs.
    max_threads: Option<usize>,
    /// The regularization type.
    #[cfg(feature = "train")]
    regularization: RegularizationType,
    /// The L1 ratio of Elastic Net regularization: between 0 and 1.
    elastic_net_l1_ratio: f64,
    /// The tolerance of the convergence test: finite and 0 or more.
    eta: f64,
}

impl Default for CoreTrainerConfig {
    /// Returns [`CoreTrainerConfig::new`].
    fn default() -> Self {
        Self::new()
    }
}

impl CoreTrainerConfig {
    /// Creates settings with the defaults, and no file.
    ///
    /// # Returns
    ///
    /// The settings.
    pub fn new() -> Self {
        Self {
            seed: None,
            corpus: None,
            char_def: None,
            unk_def: None,
            feature_def: None,
            rewrite_def: None,
            output: None,
            lambda: DEFAULT_LAMBDA,
            max_iter: DEFAULT_MAX_ITER,
            max_threads: None,
            #[cfg(feature = "train")]
            regularization: RegularizationType::default(),
            elastic_net_l1_ratio: DEFAULT_ELASTIC_NET_L1_RATIO,
            eta: DEFAULT_ETA,
        }
    }

    /// The regularization coefficient.
    pub fn lambda(&self) -> f64 {
        self.lambda
    }

    /// Sets the regularization coefficient. Zero disables regularization for
    /// every type.
    ///
    /// # Arguments
    ///
    /// * `lambda` - The coefficient, finite and 0 or more.
    ///
    /// # Returns
    ///
    /// `Ok(())`, or an [`ErrorKind::InvalidArgument`] error, with the
    /// settings as they were, for a value outside the range.
    pub fn set_lambda(&mut self, lambda: f64) -> CoreResult<()> {
        self.lambda =
            non_negative_float_argument("lambda", lambda).map_err(CoreError::invalid_argument)?;
        Ok(())
    }

    /// The maximum number of iterations.
    pub fn max_iter(&self) -> u64 {
        self.max_iter
    }

    /// Sets the maximum number of iterations.
    ///
    /// # Arguments
    ///
    /// * `max_iter` - The number, 1 or more.
    ///
    /// # Returns
    ///
    /// `Ok(())`, or an [`ErrorKind::InvalidArgument`] error, with the
    /// settings as they were, for 0.
    pub fn set_max_iter(&mut self, max_iter: u64) -> CoreResult<()> {
        if max_iter == 0 {
            return Err(CoreError::invalid_argument(integer_argument_message::<
                Positive<u64>,
            >(
                "max_iter", max_iter
            )));
        }
        self.max_iter = max_iter;
        Ok(())
    }

    /// The maximum number of threads, or `None` for as many as the machine
    /// has CPUs.
    pub fn max_threads(&self) -> Option<usize> {
        self.max_threads
    }

    /// Sets the maximum number of threads.
    ///
    /// # Arguments
    ///
    /// * `max_threads` - The number, 1 or more, or `None` for as many as the
    ///   machine has CPUs.
    ///
    /// # Returns
    ///
    /// `Ok(())`, or an [`ErrorKind::InvalidArgument`] error, with the
    /// settings as they were, for `Some(0)`.
    pub fn set_max_threads(&mut self, max_threads: Option<usize>) -> CoreResult<()> {
        if max_threads == Some(0) {
            return Err(CoreError::invalid_argument(integer_argument_message::<
                Positive<usize>,
            >("max_threads", 0)));
        }
        self.max_threads = max_threads;
        Ok(())
    }

    /// The regularization type.
    #[cfg(feature = "train")]
    pub fn regularization(&self) -> RegularizationType {
        self.regularization
    }

    /// Sets the regularization type by its name.
    ///
    /// # Arguments
    ///
    /// * `name` - `l1`, `l2` or `elasticnet` (also spelled `elastic_net` and
    ///   `elastic-net`), in any ASCII case.
    ///
    /// # Returns
    ///
    /// `Ok(())`; an [`ErrorKind::InvalidArgument`] error, with the settings
    /// as they were, for any other name; or, in a build without the feature
    /// `train`, an [`ErrorKind::Runtime`] error.
    pub fn set_regularization(&mut self, name: &str) -> CoreResult<()> {
        #[cfg(feature = "train")]
        {
            self.regularization = name.parse().map_err(
                |err: lindera::dictionary::trainer::ParseRegularizationTypeError| {
                    CoreError::invalid_argument(err.to_string())
                },
            )?;
            Ok(())
        }
        #[cfg(not(feature = "train"))]
        {
            let _ = name;
            Err(without_the_feature("The regularization of a training"))
        }
    }

    /// The L1 ratio of Elastic Net regularization.
    pub fn elastic_net_l1_ratio(&self) -> f64 {
        self.elastic_net_l1_ratio
    }

    /// Sets the L1 ratio of Elastic Net regularization, which is used only
    /// with that type. Zero uses only L2; one uses only L1.
    ///
    /// # Arguments
    ///
    /// * `ratio` - The ratio, between 0 and 1.
    ///
    /// # Returns
    ///
    /// `Ok(())`, or an [`ErrorKind::InvalidArgument`] error, with the
    /// settings as they were, for a value outside the range.
    pub fn set_elastic_net_l1_ratio(&mut self, ratio: f64) -> CoreResult<()> {
        self.elastic_net_l1_ratio = unit_interval_argument("elastic_net_l1_ratio", ratio)
            .map_err(CoreError::invalid_argument)?;
        Ok(())
    }

    /// The tolerance of the convergence test.
    pub fn eta(&self) -> f64 {
        self.eta
    }

    /// Sets the tolerance of the convergence test: training stops before the
    /// maximum number of iterations once the relative change of the
    /// objective stays below it for 3 iterations in a row. Zero disables the
    /// test.
    ///
    /// # Arguments
    ///
    /// * `eta` - The tolerance, finite and 0 or more.
    ///
    /// # Returns
    ///
    /// `Ok(())`, or an [`ErrorKind::InvalidArgument`] error, with the
    /// settings as they were, for a value outside the range.
    pub fn set_eta(&mut self, eta: f64) -> CoreResult<()> {
        self.eta = non_negative_float_argument("eta", eta).map_err(CoreError::invalid_argument)?;
        Ok(())
    }
}

/// A file of the settings that must be set and, for an input, must exist.
///
/// # Arguments
///
/// * `path` - The setting.
/// * `name` - The name of the setting, for the message of an error.
/// * `input` - Whether the file is read, and so must exist.
///
/// # Returns
///
/// The path; an [`ErrorKind::InvalidArgument`] error when the setting has
/// no path; or an [`ErrorKind::Io`] error when an input does not exist.
#[cfg(feature = "train")]
fn file<'a>(path: &'a Option<PathBuf>, name: &str, input: bool) -> CoreResult<&'a Path> {
    let path = path
        .as_deref()
        .ok_or_else(|| CoreError::invalid_argument(format!("{name} is not set")))?;
    if input && !path.exists() {
        return Err(CoreError::new(
            ErrorKind::Io,
            format!("{name} file does not exist: {}", path.display()),
        ));
    }
    Ok(path)
}

/// Trains a model from an annotated corpus and writes it, as
/// `lindera dictionary train` does.
///
/// The progress is written to the standard output, as the training
/// functions of the bindings write it.
///
/// # Arguments
///
/// * `config` - The settings. Its seven files must be set.
///
/// # Returns
///
/// `Ok(())` once the model is written; an [`ErrorKind::InvalidArgument`]
/// error when a file is not set; an [`ErrorKind::Io`] error when an input
/// file does not exist or cannot be opened, or the model cannot be written;
/// an [`ErrorKind::Runtime`] error when the files cannot be loaded or the
/// training fails, and in a build without the feature `train`.
pub fn train(config: &CoreTrainerConfig) -> CoreResult<()> {
    #[cfg(feature = "train")]
    {
        // Every setting is checked before a file is read.
        let seed = file(&config.seed, "seed", true)?;
        let corpus = file(&config.corpus, "corpus", true)?;
        let char_def = file(&config.char_def, "char_def", true)?;
        let unk_def = file(&config.unk_def, "unk_def", true)?;
        let feature_def = file(&config.feature_def, "feature_def", true)?;
        let rewrite_def = file(&config.rewrite_def, "rewrite_def", true)?;
        let output = file(&config.output, "output", false)?;

        let trainer_config =
            TrainerConfig::from_paths(seed, char_def, unk_def, feature_def, rewrite_def).map_err(
                |err| CoreError::runtime(format!("Failed to load trainer configuration: {err}")),
            )?;
        let trainer = Trainer::new(trainer_config)
            .map_err(|err| CoreError::runtime(format!("Failed to initialize trainer: {err}")))?
            .regularization_cost(config.lambda)
            .regularization_type(config.regularization, config.elastic_net_l1_ratio)
            .max_iter(config.max_iter)
            .eta(config.eta)
            .num_threads(config.max_threads.unwrap_or_else(num_cpus::get));

        let corpus_file = File::open(corpus).map_err(|err| {
            CoreError::new(ErrorKind::Io, format!("Failed to open corpus file: {err}"))
        })?;
        let examples = Corpus::from_reader(corpus_file)
            .map_err(|err| CoreError::runtime(format!("Failed to load corpus: {err}")))?;
        console::write_line(
            Stream::Stdout,
            format_args!("Training with {} examples...", examples.len()),
        );

        let model = trainer
            .train(examples)
            .map_err(|err| CoreError::runtime(format!("Training failed: {err}")))?;

        if let Some(parent) = output.parent() {
            std::fs::create_dir_all(parent).map_err(|err| {
                CoreError::new(
                    ErrorKind::Io,
                    format!("Failed to create output directory: {err}"),
                )
            })?;
        }
        let mut output_file = File::create(output).map_err(|err| {
            CoreError::new(
                ErrorKind::Io,
                format!("Failed to create output file: {err}"),
            )
        })?;
        model
            .write_model(&mut output_file)
            .map_err(|err| CoreError::runtime(format!("Failed to write model: {err}")))?;
        console::write_line(
            Stream::Stdout,
            format_args!("Model saved to {}", output.display()),
        );
        Ok(())
    }
    #[cfg(not(feature = "train"))]
    {
        let _ = config;
        Err(without_the_feature("Training"))
    }
}

/// Writes the source files of a dictionary from a trained model, as
/// `lindera dictionary export` does: `lex.csv`, `matrix.def`, `unk.def`,
/// `char.def`, `feature.def`, `rewrite.def`, `left-id.def` and
/// `right-id.def`, and `metadata.json` when `metadata` is given.
///
/// The files that were written are listed on the standard output, as the
/// export functions of the bindings list them.
///
/// # Arguments
///
/// * `model` - The model file [`train`] wrote.
/// * `output_dir` - The directory to write the files to.
/// * `metadata` - A `metadata.json` to update with the values of the model
///   and write with the files, or `None`.
///
/// # Returns
///
/// `Ok(())` once the files are written; an [`ErrorKind::Io`] error when the
/// model or the metadata does not exist or the model cannot be opened; an
/// [`ErrorKind::Runtime`] error when the model cannot be loaded or the files
/// cannot be written, and in a build without the feature `train`.
pub fn export(model: &Path, output_dir: &Path, metadata: Option<&Path>) -> CoreResult<()> {
    #[cfg(feature = "train")]
    {
        if !model.exists() {
            return Err(CoreError::new(
                ErrorKind::Io,
                format!("Model file does not exist: {}", model.display()),
            ));
        }
        if let Some(metadata) = metadata
            && !metadata.exists()
        {
            return Err(CoreError::new(
                ErrorKind::Io,
                format!("Metadata file does not exist: {}", metadata.display()),
            ));
        }

        let model_file = File::open(model).map_err(|err| {
            CoreError::new(ErrorKind::Io, format!("Failed to open model file: {err}"))
        })?;
        let serializable_model: SerializableModel = Model::read_model(model_file)
            .map_err(|err| CoreError::runtime(format!("Failed to load model: {err}")))?;
        let files = serializable_model
            .export(output_dir, metadata)
            .map_err(|err| {
                CoreError::runtime(format!("Failed to export dictionary files: {err}"))
            })?;

        if metadata.is_some() {
            console::write_line(
                Stream::Stdout,
                format_args!("Updated metadata.json with trained model values"),
            );
        }
        console::write_line(
            Stream::Stdout,
            format_args!("Dictionary files exported to: {}", output_dir.display()),
        );
        console::write_line(Stream::Stdout, format_args!("Files created:"));
        for file in &files {
            console::write_line(Stream::Stdout, format_args!("  - {}", file.display()));
        }
        Ok(())
    }
    #[cfg(not(feature = "train"))]
    {
        let _ = (model, output_dir, metadata);
        Err(without_the_feature("Exporting a dictionary"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The five settings that are numbers, in the order of their setters.
    fn numbers(config: &CoreTrainerConfig) -> (f64, u64, Option<usize>, f64, f64) {
        (
            config.lambda(),
            config.max_iter(),
            config.max_threads(),
            config.elastic_net_l1_ratio(),
            config.eta(),
        )
    }

    /// The kind and the message of a setter that must fail.
    fn refused(result: CoreResult<()>) -> (ErrorKind, String) {
        match result {
            Ok(()) => panic!("a value outside its range was set"),
            Err(err) => (err.kind(), err.message().to_string()),
        }
    }

    #[test]
    fn new_settings_have_the_defaults_and_no_file() {
        let config = CoreTrainerConfig::new();
        assert_eq!(numbers(&config), (1.0, 100, None, 0.5, 5e-5));
        for file in [
            &config.seed,
            &config.corpus,
            &config.char_def,
            &config.unk_def,
            &config.feature_def,
            &config.rewrite_def,
            &config.output,
        ] {
            assert!(file.is_none());
        }
        assert_eq!(numbers(&CoreTrainerConfig::default()), numbers(&config));
    }

    #[test]
    fn each_setter_sets_its_own_value() {
        let mut config = CoreTrainerConfig::new();
        config.set_lambda(0.25).unwrap();
        assert_eq!(numbers(&config), (0.25, 100, None, 0.5, 5e-5));
        config.set_max_iter(7).unwrap();
        assert_eq!(numbers(&config), (0.25, 7, None, 0.5, 5e-5));
        config.set_max_threads(Some(3)).unwrap();
        assert_eq!(numbers(&config), (0.25, 7, Some(3), 0.5, 5e-5));
        config.set_elastic_net_l1_ratio(0.75).unwrap();
        assert_eq!(numbers(&config), (0.25, 7, Some(3), 0.75, 5e-5));
        config.set_eta(0.125).unwrap();
        assert_eq!(numbers(&config), (0.25, 7, Some(3), 0.75, 0.125));
        // The ends of the ranges, and no limit on the threads again.
        config.set_lambda(0.0).unwrap();
        config.set_max_iter(1).unwrap();
        config.set_max_threads(None).unwrap();
        config.set_elastic_net_l1_ratio(1.0).unwrap();
        config.set_eta(0.0).unwrap();
        assert_eq!(numbers(&config), (0.0, 1, None, 1.0, 0.0));
        config.set_elastic_net_l1_ratio(0.0).unwrap();
        config.set_max_threads(Some(1)).unwrap();
        assert_eq!(numbers(&config), (0.0, 1, Some(1), 0.0, 0.0));
    }

    #[test]
    fn a_value_outside_its_range_is_refused_and_changes_nothing() {
        let mut config = CoreTrainerConfig::new();
        let before = numbers(&config);
        let mut wrong = Vec::new();
        let mut check = |name: &str, (kind, message): (ErrorKind, String), expected: &str| {
            if kind != ErrorKind::InvalidArgument || message != expected {
                wrong.push(format!("{name}: {kind:?}: {message}"));
            }
        };

        for (value, shown) in [
            (-0.5, "-0.5"),
            (f64::NAN, "NaN"),
            (f64::INFINITY, "Infinity"),
        ] {
            check(
                "lambda",
                refused(config.set_lambda(value)),
                &format!("lambda must be a finite number >= 0, got {shown}"),
            );
            check(
                "eta",
                refused(config.set_eta(value)),
                &format!("eta must be a finite number >= 0, got {shown}"),
            );
        }
        for (value, shown) in [(-0.5, "-0.5"), (1.5, "1.5"), (f64::NAN, "NaN")] {
            check(
                "elastic_net_l1_ratio",
                refused(config.set_elastic_net_l1_ratio(value)),
                &format!("elastic_net_l1_ratio must be a number between 0 and 1, got {shown}"),
            );
        }
        check(
            "max_iter",
            refused(config.set_max_iter(0)),
            "max_iter must be an integer between 1 and 18446744073709551615, got 0",
        );
        check(
            "max_threads",
            refused(config.set_max_threads(Some(0))),
            &format!(
                "max_threads must be an integer between 1 and {}, got 0",
                usize::MAX
            ),
        );
        assert!(wrong.is_empty(), "{wrong:?}");
        assert_eq!(numbers(&config), before);
    }

    /// Without the feature `train`, what needs it says so.
    #[cfg(not(feature = "train"))]
    #[test]
    fn without_the_feature_training_is_a_runtime_error() {
        let mut config = CoreTrainerConfig::new();
        let results = [
            config.set_regularization("l2"),
            train(&config),
            export(Path::new("model.dat"), Path::new("output"), None),
        ];
        for result in results {
            let (kind, message) = match result {
                Ok(()) => panic!("done without the feature"),
                Err(err) => (err.kind(), err.message().to_string()),
            };
            assert_eq!(kind, ErrorKind::Runtime);
            assert!(
                message.ends_with("needs the feature `train`, which this build does not have"),
                "{message}"
            );
        }
    }

    #[cfg(feature = "train")]
    mod with_the_feature {
        use std::path::{Path, PathBuf};

        use super::super::*;

        /// The files `lindera dictionary export` writes besides
        /// `metadata.json`.
        const EXPORTED_FILES: [&str; 8] = [
            "char.def",
            "feature.def",
            "left-id.def",
            "lex.csv",
            "matrix.def",
            "rewrite.def",
            "right-id.def",
            "unk.def",
        ];

        /// A small training: the files of the tests of the other bindings
        /// (`lindera-ruby/test/test_trainer.rb`).
        const INPUTS: [(&str, &str); 6] = [
            (
                "seed.csv",
                "これ,0,0,0,名詞,代名詞,一般,*,*,*,これ,コレ,コレ\nは,0,0,0,助詞,係助詞,*,*,*,*,は,ハ,ワ\n",
            ),
            (
                "corpus.txt",
                "これ\t名詞,代名詞,一般,*,*,*,これ,コレ,コレ\nは\t助詞,係助詞,*,*,*,*,は,ハ,ワ\nEOS\n",
            ),
            (
                "char.def",
                "DEFAULT 0 1 0\nHIRAGANA 1 1 0\n\n0x3041..0x3096 HIRAGANA\n",
            ),
            (
                "unk.def",
                "DEFAULT,0,0,0,名詞,一般,*,*,*,*,*,*,*\nHIRAGANA,0,0,0,名詞,一般,*,*,*,*,*,*,*\n",
            ),
            ("feature.def", "UNIGRAM U00:%F[0]\nBIGRAM B00:%L[0]/%R[0]\n"),
            ("rewrite.def", "名詞,一般\tNOUN\n"),
        ];

        /// The training files of the repository, on which every setting
        /// trains a different model: the default converges before 100
        /// iterations, so the tolerance changes where it stops.
        fn resources() -> PathBuf {
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../resources/training")
        }

        /// Settings that read the six input files of `dir` and write
        /// `dir/<model>`, on one thread.
        fn config_in(dir: &Path, model: &str) -> CoreTrainerConfig {
            let mut config = CoreTrainerConfig::new();
            config.seed = Some(dir.join("seed.csv"));
            config.corpus = Some(dir.join("corpus.txt"));
            config.char_def = Some(dir.join("char.def"));
            config.unk_def = Some(dir.join("unk.def"));
            config.feature_def = Some(dir.join("feature.def"));
            config.rewrite_def = Some(dir.join("rewrite.def"));
            config.output = Some(dir.join(model));
            config.set_max_threads(Some(1)).unwrap();
            config
        }

        /// Writes INPUTS to a directory.
        fn write_inputs(dir: &Path) {
            for (name, content) in INPUTS {
                std::fs::write(dir.join(name), content).unwrap();
            }
        }

        /// Trains with the files of the repository, after `change` changed
        /// the settings, and returns the bytes of the model.
        fn trained(dir: &Path, name: &str, change: impl FnOnce(&mut CoreTrainerConfig)) -> Vec<u8> {
            let mut config = config_in(&resources(), "unused");
            config.output = Some(dir.join(name));
            change(&mut config);
            if let Err(err) = train(&config) {
                panic!("{name}: {err}");
            }
            std::fs::read(dir.join(name)).unwrap()
        }

        /// The names of the files of a directory, sorted.
        fn children(dir: &Path) -> Vec<String> {
            let mut names: Vec<String> = std::fs::read_dir(dir)
                .unwrap()
                .map(|entry| entry.unwrap().file_name().into_string().unwrap())
                .collect();
            names.sort();
            names
        }

        /// The kind and the message of a call that must fail.
        fn failure(result: CoreResult<()>) -> (ErrorKind, String) {
            match result {
                Ok(()) => panic!("a call that must fail succeeded"),
                Err(err) => (err.kind(), err.message().to_string()),
            }
        }

        #[test]
        fn a_regularization_is_set_by_its_name() {
            let mut config = CoreTrainerConfig::new();
            assert_eq!(config.regularization(), RegularizationType::L2);
            for (name, expected) in [
                ("l1", RegularizationType::L1),
                ("L2", RegularizationType::L2),
                ("ElasticNet", RegularizationType::ElasticNet),
                ("elastic_net", RegularizationType::ElasticNet),
                ("elastic-net", RegularizationType::ElasticNet),
            ] {
                config.set_regularization(name).unwrap();
                assert_eq!(config.regularization(), expected, "{name}");
            }
            let (kind, message) = failure(config.set_regularization("l3"));
            assert_eq!(kind, ErrorKind::InvalidArgument);
            assert_eq!(
                message,
                "regularization must be 'l1', 'l2' or 'elasticnet', got 'l3'"
            );
            // The name that was refused changed nothing.
            assert_eq!(config.regularization(), RegularizationType::ElasticNet);
        }

        #[test]
        fn a_model_is_trained_and_exported() {
            let dir = tempfile::tempdir().unwrap();
            write_inputs(dir.path());
            // A directory that is not there yet: the training makes it.
            let mut config = config_in(dir.path(), "models/model.dat");
            config.set_lambda(0.01).unwrap();
            config.set_max_iter(5).unwrap();
            train(&config).unwrap();
            let model = dir.path().join("models/model.dat");
            assert!(std::fs::metadata(&model).unwrap().len() > 0);

            let output = dir.path().join("exported");
            export(&model, &output, None).unwrap();
            assert_eq!(children(&output), EXPORTED_FILES);
            for name in EXPORTED_FILES {
                assert!(
                    std::fs::metadata(output.join(name)).unwrap().len() > 0,
                    "{name}"
                );
            }
            // The definition files are those the model was trained with.
            for name in ["char.def", "feature.def", "rewrite.def"] {
                assert_eq!(
                    std::fs::read(output.join(name)).unwrap(),
                    std::fs::read(dir.path().join(name)).unwrap(),
                    "{name}"
                );
            }

            // With a metadata, `metadata.json` is written too.
            let metadata = dir.path().join("base.json");
            std::fs::write(
                &metadata,
                r#"{"name": "test-dict", "version": "1.0.0", "encoding": "utf-8"}"#,
            )
            .unwrap();
            let output = dir.path().join("exported-with-metadata");
            export(&model, &output, Some(&metadata)).unwrap();
            let mut expected: Vec<&str> = EXPORTED_FILES.to_vec();
            expected.push("metadata.json");
            expected.sort_unstable();
            assert_eq!(children(&output), expected);
        }

        #[test]
        fn the_defaults_are_the_values_they_document() {
            let dir = tempfile::tempdir().unwrap();
            let default = trained(dir.path(), "default.dat", |_| {});
            let explicit = trained(dir.path(), "explicit.dat", |config| {
                config.set_lambda(1.0).unwrap();
                config.set_max_iter(100).unwrap();
                config.set_regularization("l2").unwrap();
                config.set_elastic_net_l1_ratio(0.5).unwrap();
                config.set_eta(5e-5).unwrap();
            });
            assert!(!default.is_empty());
            assert!(
                default == explicit,
                "the defaults are not 1.0, 100, l2, 0.5 and 5e-5"
            );
        }

        #[test]
        fn each_setting_reaches_the_training() {
            let dir = tempfile::tempdir().unwrap();
            let default = trained(dir.path(), "default.dat", |_| {});
            let elastic_net = trained(dir.path(), "elasticnet.dat", |config| {
                config.set_regularization("elasticnet").unwrap();
            });
            let changed = [
                (
                    "lambda",
                    trained(dir.path(), "lambda.dat", |config| {
                        config.set_lambda(0.25).unwrap();
                    }),
                    &default,
                ),
                (
                    "max_iter",
                    trained(dir.path(), "max_iter.dat", |config| {
                        config.set_max_iter(2).unwrap();
                    }),
                    &default,
                ),
                (
                    "regularization",
                    trained(dir.path(), "l1.dat", |config| {
                        config.set_regularization("l1").unwrap();
                    }),
                    &default,
                ),
                ("elasticnet", elastic_net.clone(), &default),
                (
                    "elastic_net_l1_ratio",
                    trained(dir.path(), "ratio.dat", |config| {
                        config.set_regularization("elasticnet").unwrap();
                        config.set_elastic_net_l1_ratio(0.9).unwrap();
                    }),
                    &elastic_net,
                ),
                (
                    "eta",
                    trained(dir.path(), "eta.dat", |config| {
                        config.set_eta(0.0).unwrap();
                    }),
                    &default,
                ),
            ];
            let same: Vec<&str> = changed
                .iter()
                .filter(|(_, model, baseline)| model == *baseline)
                .map(|(name, _, _)| *name)
                .collect();
            assert!(same.is_empty(), "settings that changed nothing: {same:?}");
        }

        #[test]
        fn a_file_that_is_not_set_or_does_not_exist_is_named() {
            let dir = tempfile::tempdir().unwrap();
            write_inputs(dir.path());
            let complete = config_in(dir.path(), "model.dat");
            let model = dir.path().join("model.dat");

            type Field = fn(&mut CoreTrainerConfig) -> &mut Option<PathBuf>;
            let files: [(&str, Field); 7] = [
                ("seed", |config| &mut config.seed),
                ("corpus", |config| &mut config.corpus),
                ("char_def", |config| &mut config.char_def),
                ("unk_def", |config| &mut config.unk_def),
                ("feature_def", |config| &mut config.feature_def),
                ("rewrite_def", |config| &mut config.rewrite_def),
                ("output", |config| &mut config.output),
            ];
            let mut wrong = Vec::new();
            for (name, field) in files {
                let mut config = complete.clone();
                *field(&mut config) = None;
                let got = failure(train(&config));
                if got != (ErrorKind::InvalidArgument, format!("{name} is not set")) {
                    wrong.push(format!("{name} not set: {got:?}"));
                }
                if name == "output" {
                    continue;
                }
                let missing = dir.path().join("missing").join(name);
                let mut config = complete.clone();
                *field(&mut config) = Some(missing.clone());
                let got = failure(train(&config));
                let expected = format!("{name} file does not exist: {}", missing.display());
                if got != (ErrorKind::Io, expected) {
                    wrong.push(format!("{name} missing: {got:?}"));
                }
            }
            assert!(wrong.is_empty(), "{wrong:?}");
            // No training wrote a model.
            assert!(!model.exists());
        }

        #[test]
        fn an_export_that_fails_says_why() {
            let dir = tempfile::tempdir().unwrap();
            write_inputs(dir.path());
            let output = dir.path().join("exported");
            let missing = dir.path().join("missing.dat");

            let (kind, message) = failure(export(&missing, &output, None));
            assert_eq!(kind, ErrorKind::Io);
            assert_eq!(
                message,
                format!("Model file does not exist: {}", missing.display())
            );

            // A file that is no model.
            let no_model = dir.path().join("seed.csv");
            let (kind, message) = failure(export(&no_model, &output, None));
            assert_eq!(kind, ErrorKind::Runtime);
            assert!(message.starts_with("Failed to load model: "), "{message}");

            let (kind, message) = failure(export(&no_model, &output, Some(&missing)));
            assert_eq!(kind, ErrorKind::Io);
            assert_eq!(
                message,
                format!("Metadata file does not exist: {}", missing.display())
            );
            assert!(!output.exists());
        }

        #[test]
        fn an_input_that_cannot_be_loaded_is_a_runtime_error() {
            let dir = tempfile::tempdir().unwrap();
            write_inputs(dir.path());
            // A seed lexicon that exists and is no file.
            let mut config = config_in(dir.path(), "model.dat");
            config.seed = Some(dir.path().to_path_buf());
            let (kind, message) = failure(train(&config));
            assert_eq!(kind, ErrorKind::Runtime, "{message}");
            assert!(
                message.starts_with("Failed to load trainer configuration: "),
                "{message}"
            );
            assert!(!dir.path().join("model.dat").exists());
        }
    }
}
