//! Training the chunker and the parser of a dependency model, shared by the
//! bindings (#1544).
//!
//! [`CoreChunkerTrainerConfig`] and [`CoreParserTrainerConfig`] hold the
//! settings of `lindera dependency train-chunker` and `train-parser`, with
//! their defaults, named as the options of the command line tool in snake
//! case. Their setters check a value before any file is read. [`train_chunker`]
//! and [`train_parser`] run the steps the command line tool runs
//! (`lindera_dependency::training`), so the same settings give the bytes it
//! writes, and print its summary to the standard error.
//!
//! The settings and their checks need no feature, except the columns of the
//! chunker and the feature groups of the parser, which only the training
//! reads. [`train_chunker`], [`train_parser`] and those two setters need the
//! feature `train`: without it they fail with an [`ErrorKind::Runtime`]
//! error.

// The summary goes through `console`, which does not panic when a standard
// stream is full or closed, as `eprintln!` does (#1312).
#![cfg_attr(not(test), deny(clippy::print_stdout, clippy::print_stderr))]

use std::path::PathBuf;

use crate::argument::{
    Positive, integer_argument_message, non_negative_float_argument, positive_float_argument,
};
use crate::error::{CoreError, CoreResult, ErrorKind};

/// The dictionaries a dependency model can be trained for: those
/// `lindera_dependency::Schema` has a schema of.
pub const DICTIONARIES: [&str; 4] = ["ipadic", "unidic", "unidic-cwj", "unidic-csj"];

/// The dictionary a training is for when none is set.
pub const DEFAULT_DICTIONARY: &str = "ipadic";

/// The largest number of iterations of the chunker's optimizer when none is
/// set.
pub const DEFAULT_MAX_ITERATIONS: u64 = 1000;

/// The number of passes of the passive-aggressive training when none is set.
pub const DEFAULT_ITERATIONS: u32 = 10;

/// The number of bits of the hashed table of the pairs when none is set.
pub const DEFAULT_BITS: u32 = 22;

/// The seed of the parser when none is set.
pub const DEFAULT_SEED: u64 = 1;

// The defaults are written here so that the settings need no feature; with
// the feature they must be those of lindera-dependency.
#[cfg(feature = "train")]
const _: () = {
    use lindera_dependency::training;
    assert!(DEFAULT_MAX_ITERATIONS == training::DEFAULT_MAX_ITERATIONS);
    assert!(DEFAULT_ITERATIONS == training::DEFAULT_PA_ITERATIONS);
    assert!(DEFAULT_BITS == training::DEFAULT_BITS);
};

/// The error of what needs the feature `train` in a build without it.
///
/// # Arguments
///
/// * `what` - What was asked for, as the start of a sentence.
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

/// The value of a setting that takes one of a few names, in any ASCII case.
///
/// # Arguments
///
/// * `setting` - The name of the setting, for the message.
/// * `value` - The name given.
/// * `names` - The names the setting takes.
///
/// # Returns
///
/// The index of the name in `names`, or an [`ErrorKind::InvalidArgument`]
/// error that lists them.
fn one_of(setting: &str, value: &str, names: &[&str]) -> CoreResult<usize> {
    names
        .iter()
        .position(|name| name.eq_ignore_ascii_case(value))
        .ok_or_else(|| {
            let quoted: Vec<String> = names.iter().map(|name| format!("'{name}'")).collect();
            let list = match quoted.split_last() {
                Some((last, [])) => last.clone(),
                Some((last, rest)) if rest.len() == 1 => format!("{} or {last}", rest[0]),
                Some((last, rest)) => format!("{} or {last}", rest.join(", ")),
                None => String::new(),
            };
            CoreError::invalid_argument(format!("{setting} must be {list}, got '{value}'"))
        })
}

/// The dictionary of a setting.
///
/// # Arguments
///
/// * `name` - The name given.
///
/// # Returns
///
/// The name, or the [`ErrorKind::InvalidArgument`] error of
/// `lindera dependency` for a dictionary without a schema.
fn dictionary(name: &str) -> CoreResult<String> {
    if DICTIONARIES.contains(&name) {
        Ok(name.to_string())
    } else {
        Err(CoreError::invalid_argument(format!(
            "there is no schema for the dictionary {name}; there are schemas for {}",
            DICTIONARIES.join(", ")
        )))
    }
}

/// The settings of the training of a chunker: the files it reads and
/// writes, and how it regularizes and stops.
///
/// A new one has the defaults of `lindera dependency train-chunker`: the
/// dictionary `ipadic`, L1 regularization with the coefficient, the
/// columns and the template of the dictionary, at most 1,000 iterations,
/// the default tolerance of the convergence test, as many threads as the
/// machine runs at once, and texts made from the sentences added to the
/// training data. The input and the output have no default: [`train_chunker`]
/// fails when one is not set.
#[derive(Clone, Debug, PartialEq)]
pub struct CoreChunkerTrainerConfig {
    /// The training data, in the lattice format.
    pub input: Option<PathBuf>,
    /// The model file to write.
    pub output: Option<PathBuf>,
    /// A file with the template, or `None` for the one of the dictionary.
    pub template: Option<PathBuf>,
    /// The dictionary.
    dictionary: String,
    /// The columns the template reads, or `None` for those of the
    /// dictionary.
    columns: Option<String>,
    /// Whether the regularization is L2 (else L1).
    l2: bool,
    /// The regularization coefficient, or `None` for the one of the
    /// dictionary.
    lambda: Option<f64>,
    /// The largest number of iterations: 1 or more.
    max_iterations: u64,
    /// The tolerance of the convergence test, or `None` for the default.
    eta: Option<f64>,
    /// The number of threads, or `None` for the available parallelism.
    threads: Option<usize>,
    /// Whether only the sentences are trained on.
    sentences_only: bool,
}

impl Default for CoreChunkerTrainerConfig {
    /// Returns [`CoreChunkerTrainerConfig::new`].
    fn default() -> Self {
        Self::new()
    }
}

impl CoreChunkerTrainerConfig {
    /// Creates settings with the defaults, and no file.
    ///
    /// # Returns
    ///
    /// The settings.
    pub fn new() -> Self {
        Self {
            input: None,
            output: None,
            template: None,
            dictionary: DEFAULT_DICTIONARY.to_string(),
            columns: None,
            l2: false,
            lambda: None,
            max_iterations: DEFAULT_MAX_ITERATIONS,
            eta: None,
            threads: None,
            sentences_only: false,
        }
    }

    /// Sets the dictionary the model is for, whose schema and defaults the
    /// training takes.
    ///
    /// # Arguments
    ///
    /// * `name` - `ipadic`, `unidic`, `unidic-cwj` or `unidic-csj`.
    ///
    /// # Returns
    ///
    /// `Ok(())`, or an [`ErrorKind::InvalidArgument`] error, with the
    /// settings as they were, for another name.
    pub fn set_dictionary(&mut self, name: &str) -> CoreResult<()> {
        self.dictionary = dictionary(name)?;
        Ok(())
    }

    /// Sets the columns the template reads.
    ///
    /// # Arguments
    ///
    /// * `columns` - The columns, separated by commas (as
    ///   `surface,pos,cform`), or `None` for those of the dictionary.
    ///
    /// # Returns
    ///
    /// `Ok(())`; an [`ErrorKind::InvalidArgument`] error, with the settings
    /// as they were, for columns that cannot be read; or, in a build without
    /// the feature `train`, an [`ErrorKind::Runtime`] error.
    pub fn set_columns(&mut self, columns: Option<&str>) -> CoreResult<()> {
        #[cfg(feature = "train")]
        {
            if let Some(columns) = columns {
                lindera_dependency::chunker::parse_columns(columns)
                    .map_err(|err| CoreError::invalid_argument(err.to_string()))?;
            }
            self.columns = columns.map(str::to_string);
            Ok(())
        }
        #[cfg(not(feature = "train"))]
        {
            let _ = columns;
            Err(without_the_feature("The columns of a training"))
        }
    }

    /// Sets the regularization.
    ///
    /// # Arguments
    ///
    /// * `name` - `l1` or `l2`, in any ASCII case.
    ///
    /// # Returns
    ///
    /// `Ok(())`, or an [`ErrorKind::InvalidArgument`] error, with the
    /// settings as they were, for another name.
    pub fn set_regularization(&mut self, name: &str) -> CoreResult<()> {
        self.l2 = one_of("regularization", name, &["l1", "l2"])? == 1;
        Ok(())
    }

    /// Sets the regularization coefficient.
    ///
    /// # Arguments
    ///
    /// * `lambda` - The coefficient, finite and 0 or more, or `None` for
    ///   the one of the dictionary.
    ///
    /// # Returns
    ///
    /// `Ok(())`, or an [`ErrorKind::InvalidArgument`] error, with the
    /// settings as they were, for a value outside the range.
    pub fn set_lambda(&mut self, lambda: Option<f64>) -> CoreResult<()> {
        if let Some(lambda) = lambda {
            non_negative_float_argument("lambda", lambda).map_err(CoreError::invalid_argument)?;
        }
        self.lambda = lambda;
        Ok(())
    }

    /// Sets the largest number of iterations of the optimizer.
    ///
    /// # Arguments
    ///
    /// * `max_iterations` - The number, 1 or more.
    ///
    /// # Returns
    ///
    /// `Ok(())`, or an [`ErrorKind::InvalidArgument`] error, with the
    /// settings as they were, for 0.
    pub fn set_max_iterations(&mut self, max_iterations: u64) -> CoreResult<()> {
        if max_iterations == 0 {
            return Err(CoreError::invalid_argument(integer_argument_message::<
                Positive<u64>,
            >(
                "max_iterations", 0
            )));
        }
        self.max_iterations = max_iterations;
        Ok(())
    }

    /// Sets the tolerance of the convergence test.
    ///
    /// # Arguments
    ///
    /// * `eta` - The tolerance, finite and 0 or more, or `None` for the
    ///   default.
    ///
    /// # Returns
    ///
    /// `Ok(())`, or an [`ErrorKind::InvalidArgument`] error, with the
    /// settings as they were, for a value outside the range.
    pub fn set_eta(&mut self, eta: Option<f64>) -> CoreResult<()> {
        if let Some(eta) = eta {
            non_negative_float_argument("eta", eta).map_err(CoreError::invalid_argument)?;
        }
        self.eta = eta;
        Ok(())
    }

    /// Sets the number of threads. The model does not depend on it.
    ///
    /// # Arguments
    ///
    /// * `threads` - The number, 1 or more, or `None` for as many as the
    ///   machine runs at once.
    ///
    /// # Returns
    ///
    /// `Ok(())`, or an [`ErrorKind::InvalidArgument`] error, with the
    /// settings as they were, for `Some(0)`.
    pub fn set_threads(&mut self, threads: Option<usize>) -> CoreResult<()> {
        if threads == Some(0) {
            return Err(CoreError::invalid_argument(integer_argument_message::<
                Positive<usize>,
            >("threads", 0)));
        }
        self.threads = threads;
        Ok(())
    }

    /// Sets whether only the sentences of the training data are trained
    /// on, without the texts that do not end a sentence the training makes
    /// from them.
    ///
    /// # Arguments
    ///
    /// * `sentences_only` - Whether only the sentences are trained on.
    pub fn set_sentences_only(&mut self, sentences_only: bool) {
        self.sentences_only = sentences_only;
    }
}

/// The settings of the training of a parser: the files it reads and writes,
/// and how it trains.
///
/// A new one has the defaults of `lindera dependency train-parser`: the
/// dictionary `ipadic`, every feature group, dual coordinate descent with
/// its default cost, a hashed table of the pairs of 22 bits, every feature,
/// every pair kept, weights quantized to `i8`, and the seed 1. The input and
/// the output have no default: [`train_parser`] fails when one is not set.
#[derive(Clone, Debug, PartialEq)]
pub struct CoreParserTrainerConfig {
    /// The training data, in the lattice format, with the head of every
    /// bunsetsu.
    pub input: Option<PathBuf>,
    /// The model file to write.
    pub output: Option<PathBuf>,
    /// The model file of a chunker for the same dictionary, which the model
    /// file written starts from, or `None` for a model file with the parser
    /// alone.
    pub chunker: Option<PathBuf>,
    /// The dictionary.
    dictionary: String,
    /// The feature groups, or `None` for every group but `agree`.
    features: Option<String>,
    /// Whether the algorithm is passive-aggressive (else dual coordinate
    /// descent).
    passive_aggressive: bool,
    /// The cost, or `None` for the one of the algorithm.
    cost: Option<f64>,
    /// The number of passes of the passive-aggressive training: 1 or more.
    iterations: u32,
    /// Whether the passive-aggressive training averages its weights.
    averaged: bool,
    /// Whether the pairs have a weight each (else a hashed table).
    exact_pairs: bool,
    /// The number of decisions a pair has to be in, with exact pairs.
    min_support: u32,
    /// The number of bits of the table, with hashed pairs: 1 to 30.
    bits: u32,
    /// The number of times a feature has to be seen.
    min_count: u32,
    /// How close to 0 the weight of a pair is left out, with exact pairs.
    pair_threshold: f64,
    /// The quantization: an index in `f32`, `i16`, `i8`.
    quantization: usize,
    /// The seed.
    seed: u64,
}

impl Default for CoreParserTrainerConfig {
    /// Returns [`CoreParserTrainerConfig::new`].
    fn default() -> Self {
        Self::new()
    }
}

/// The names of the quantizations, in the order of the setting.
const QUANTIZATIONS: [&str; 3] = ["f32", "i16", "i8"];

impl CoreParserTrainerConfig {
    /// Creates settings with the defaults, and no file.
    ///
    /// # Returns
    ///
    /// The settings.
    pub fn new() -> Self {
        Self {
            input: None,
            output: None,
            chunker: None,
            dictionary: DEFAULT_DICTIONARY.to_string(),
            features: None,
            passive_aggressive: false,
            cost: None,
            iterations: DEFAULT_ITERATIONS,
            averaged: false,
            exact_pairs: false,
            min_support: 1,
            bits: DEFAULT_BITS,
            min_count: 1,
            pair_threshold: 0.0,
            quantization: 2,
            seed: DEFAULT_SEED,
        }
    }

    /// Sets the dictionary the model is for, whose schema the features are
    /// made with.
    ///
    /// # Arguments
    ///
    /// * `name` - `ipadic`, `unidic`, `unidic-cwj` or `unidic-csj`.
    ///
    /// # Returns
    ///
    /// `Ok(())`, or an [`ErrorKind::InvalidArgument`] error, with the
    /// settings as they were, for another name.
    pub fn set_dictionary(&mut self, name: &str) -> CoreResult<()> {
        self.dictionary = dictionary(name)?;
        Ok(())
    }

    /// Sets the feature groups.
    ///
    /// # Arguments
    ///
    /// * `features` - The groups, as `lindera dependency train-parser
    ///   --features` takes them, or `None` for every group but `agree`.
    ///
    /// # Returns
    ///
    /// `Ok(())`; an [`ErrorKind::InvalidArgument`] error, with the settings
    /// as they were, for groups that cannot be read; or, in a build without
    /// the feature `train`, an [`ErrorKind::Runtime`] error.
    pub fn set_features(&mut self, features: Option<&str>) -> CoreResult<()> {
        #[cfg(feature = "train")]
        {
            if let Some(features) = features {
                lindera_dependency::parser::FeatureSet::parse(features)
                    .map_err(|err| CoreError::invalid_argument(err.to_string()))?;
            }
            self.features = features.map(str::to_string);
            Ok(())
        }
        #[cfg(not(feature = "train"))]
        {
            let _ = features;
            Err(without_the_feature("The features of a training"))
        }
    }

    /// Sets the training algorithm.
    ///
    /// # Arguments
    ///
    /// * `name` - `dcd` (dual coordinate descent, as CaboCha) or `pa`
    ///   (passive-aggressive, as J.DepP), in any ASCII case.
    ///
    /// # Returns
    ///
    /// `Ok(())`, or an [`ErrorKind::InvalidArgument`] error, with the
    /// settings as they were, for another name.
    pub fn set_algorithm(&mut self, name: &str) -> CoreResult<()> {
        self.passive_aggressive = one_of("algorithm", name, &["dcd", "pa"])? == 1;
        Ok(())
    }

    /// Sets the cost: the most one decision adds to the weights.
    ///
    /// # Arguments
    ///
    /// * `cost` - The cost, finite and above 0, or `None` for the one of the
    ///   algorithm (0.0015 for `dcd`, 0.001 for `pa`).
    ///
    /// # Returns
    ///
    /// `Ok(())`, or an [`ErrorKind::InvalidArgument`] error, with the
    /// settings as they were, for a value outside the range.
    pub fn set_cost(&mut self, cost: Option<f64>) -> CoreResult<()> {
        if let Some(cost) = cost {
            positive_float_argument("cost", cost).map_err(CoreError::invalid_argument)?;
        }
        self.cost = cost;
        Ok(())
    }

    /// Sets the number of passes of the passive-aggressive training.
    ///
    /// # Arguments
    ///
    /// * `iterations` - The number, 1 or more.
    ///
    /// # Returns
    ///
    /// `Ok(())`, or an [`ErrorKind::InvalidArgument`] error, with the
    /// settings as they were, for 0.
    pub fn set_iterations(&mut self, iterations: u32) -> CoreResult<()> {
        if iterations == 0 {
            return Err(CoreError::invalid_argument(integer_argument_message::<
                Positive<u32>,
            >("iterations", 0)));
        }
        self.iterations = iterations;
        Ok(())
    }

    /// Sets whether the passive-aggressive training averages its weights.
    ///
    /// # Arguments
    ///
    /// * `averaged` - Whether it does.
    pub fn set_averaged(&mut self, averaged: bool) {
        self.averaged = averaged;
    }

    /// Sets how the weights of the pairs of features are kept.
    ///
    /// # Arguments
    ///
    /// * `name` - `exact` (a weight for every pair) or `hashed` (a table of
    ///   a fixed size the pairs are hashed into), in any ASCII case.
    ///
    /// # Returns
    ///
    /// `Ok(())`, or an [`ErrorKind::InvalidArgument`] error, with the
    /// settings as they were, for another name.
    pub fn set_pairs(&mut self, name: &str) -> CoreResult<()> {
        self.exact_pairs = one_of("pairs", name, &["exact", "hashed"])? == 0;
        Ok(())
    }

    /// Sets the number of decisions a pair has to be in to be kept, with
    /// exact pairs.
    ///
    /// # Arguments
    ///
    /// * `min_support` - The number.
    pub fn set_min_support(&mut self, min_support: u32) {
        self.min_support = min_support;
    }

    /// Sets the number of bits of the table of the pairs, with hashed pairs.
    ///
    /// # Arguments
    ///
    /// * `bits` - The number, 1 to 30.
    ///
    /// # Returns
    ///
    /// `Ok(())`, or an [`ErrorKind::InvalidArgument`] error, with the
    /// settings as they were, for a number outside the range.
    pub fn set_bits(&mut self, bits: u32) -> CoreResult<()> {
        if !(1..=30).contains(&bits) {
            return Err(CoreError::invalid_argument(format!(
                "bits must be an integer from 1 to 30, got {bits}"
            )));
        }
        self.bits = bits;
        Ok(())
    }

    /// Sets the number of times a feature has to be seen to be used.
    ///
    /// # Arguments
    ///
    /// * `min_count` - The number (1 uses every feature).
    pub fn set_min_count(&mut self, min_count: u32) {
        self.min_count = min_count;
    }

    /// Sets how close to 0 the weight of a pair is left out of the model,
    /// with exact pairs.
    ///
    /// # Arguments
    ///
    /// * `pair_threshold` - The threshold, finite and 0 or more.
    ///
    /// # Returns
    ///
    /// `Ok(())`, or an [`ErrorKind::InvalidArgument`] error, with the
    /// settings as they were, for a value outside the range.
    pub fn set_pair_threshold(&mut self, pair_threshold: f64) -> CoreResult<()> {
        self.pair_threshold = non_negative_float_argument("pair_threshold", pair_threshold)
            .map_err(CoreError::invalid_argument)?;
        Ok(())
    }

    /// Sets how the weights are stored in the model file.
    ///
    /// # Arguments
    ///
    /// * `name` - `f32`, `i16` or `i8`, in any ASCII case.
    ///
    /// # Returns
    ///
    /// `Ok(())`, or an [`ErrorKind::InvalidArgument`] error, with the
    /// settings as they were, for another name.
    pub fn set_quantization(&mut self, name: &str) -> CoreResult<()> {
        self.quantization = one_of("quantization", name, &QUANTIZATIONS)?;
        Ok(())
    }

    /// Sets the seed of the order the decisions are visited in: the same
    /// data and settings give the same model.
    ///
    /// # Arguments
    ///
    /// * `seed` - The seed.
    pub fn set_seed(&mut self, seed: u64) {
        self.seed = seed;
    }
}

/// A file of the settings that must be set.
///
/// # Arguments
///
/// * `path` - The setting.
/// * `name` - The name of the setting, for the message of an error.
///
/// # Returns
///
/// The path, or an [`ErrorKind::InvalidArgument`] error when it is not set.
#[cfg(feature = "train")]
fn file<'a>(path: &'a Option<PathBuf>, name: &str) -> CoreResult<&'a std::path::Path> {
    path.as_deref()
        .ok_or_else(|| CoreError::invalid_argument(format!("{name} is not set")))
}

/// The error of a training of `lindera_dependency`, by what failed: a
/// setting is an [`ErrorKind::InvalidArgument`] error, a file that cannot be
/// opened, read or written an [`ErrorKind::Io`] error, and anything else an
/// [`ErrorKind::Runtime`] error.
#[cfg(feature = "train")]
fn training_error(err: lindera_dependency::Error) -> CoreError {
    use lindera_dependency::Error;
    use lindera_dependency::training::TrainingErrorKind;

    let kind = match &err {
        Error::Training {
            kind: TrainingErrorKind::Setting,
            ..
        } => ErrorKind::InvalidArgument,
        Error::Training {
            kind: TrainingErrorKind::File,
            ..
        } => ErrorKind::Io,
        _ => ErrorKind::Runtime,
    };
    CoreError::new(kind, err.to_string())
}

/// Trains a chunker on a file of training data and writes a model file with
/// it, as `lindera dependency train-chunker` does, and prints its summary to
/// the standard error.
///
/// # Arguments
///
/// * `config` - The settings. Its input and output must be set.
///
/// # Returns
///
/// `Ok(())` once the model file is written; an [`ErrorKind::InvalidArgument`]
/// error when the input or the output is not set, or a template cannot be
/// read; an [`ErrorKind::Io`] error when a file cannot be opened, read or
/// written; an [`ErrorKind::Runtime`] error when the training data cannot be
/// trained on, and in a build without the feature `train`.
pub fn train_chunker(config: &CoreChunkerTrainerConfig) -> CoreResult<()> {
    #[cfg(feature = "train")]
    {
        use lindera::dictionary::trainer::console::{self, Stream};
        use lindera_dependency::chunker::Regularization;
        use lindera_dependency::training::{self, ChunkerFileOptions};

        let input = file(&config.input, "input")?;
        let output = file(&config.output, "output")?;
        let mut options = ChunkerFileOptions::default();
        options.dictionary = config.dictionary.clone();
        options.template = config.template.clone();
        options.columns = config.columns.clone();
        options.regularization = if config.l2 {
            Regularization::L2
        } else {
            Regularization::L1
        };
        options.lambda = config.lambda;
        options.max_iterations = config.max_iterations;
        options.eta = config.eta;
        options.threads = config.threads.and_then(std::num::NonZeroUsize::new);
        options.unfinished_texts = !config.sentences_only;
        let summary =
            training::train_chunker_file(input, output, &options).map_err(training_error)?;
        console::write_line(Stream::Stderr, format_args!("{summary}"));
        Ok(())
    }
    #[cfg(not(feature = "train"))]
    {
        let _ = config;
        Err(without_the_feature("Training a chunker"))
    }
}

/// Trains a parser on a file of training data and writes a model file with
/// it, as `lindera dependency train-parser` does: the parser is added to the
/// model file of the chunker when one is set. Prints the summary to the
/// standard error.
///
/// # Arguments
///
/// * `config` - The settings. Its input and output must be set.
///
/// # Returns
///
/// `Ok(())` once the model file is written; an [`ErrorKind::InvalidArgument`]
/// error when the input or the output is not set, or the model file of the
/// chunker is for another dictionary or has no chunker; an [`ErrorKind::Io`]
/// error when a file cannot be opened, read or written; an
/// [`ErrorKind::Runtime`] error when the training data or the model file of
/// the chunker cannot be used, and in a build without the feature `train`.
pub fn train_parser(config: &CoreParserTrainerConfig) -> CoreResult<()> {
    #[cfg(feature = "train")]
    {
        use lindera::dictionary::trainer::console::{self, Stream};
        use lindera_dependency::parser::Quantization;
        use lindera_dependency::training::{self, ParserAlgorithm, ParserFileOptions, ParserPairs};

        let input = file(&config.input, "input")?;
        let output = file(&config.output, "output")?;
        let mut options = ParserFileOptions::default();
        options.dictionary = config.dictionary.clone();
        if let Some(features) = &config.features {
            options.features = features.clone();
        }
        options.algorithm = if config.passive_aggressive {
            ParserAlgorithm::PassiveAggressive
        } else {
            ParserAlgorithm::DualCoordinateDescent
        };
        options.cost = config.cost;
        options.iterations = config.iterations;
        options.averaged = config.averaged;
        options.pairs = if config.exact_pairs {
            ParserPairs::Exact
        } else {
            ParserPairs::Hashed
        };
        options.min_support = config.min_support;
        options.bits = config.bits;
        options.min_count = config.min_count;
        options.pair_threshold = config.pair_threshold;
        options.quantization = match config.quantization {
            0 => Quantization::F32,
            1 => Quantization::I16,
            _ => Quantization::I8,
        };
        options.seed = config.seed;
        let summary =
            training::train_parser_file(input, output, config.chunker.as_deref(), &options)
                .map_err(training_error)?;
        console::write_line(Stream::Stderr, format_args!("{summary}"));
        Ok(())
    }
    #[cfg(not(feature = "train"))]
    {
        let _ = config;
        Err(without_the_feature("Training a parser"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The kind and the message of a call that must fail.
    fn refused<T: std::fmt::Debug>(result: CoreResult<T>) -> (ErrorKind, String) {
        match result {
            Ok(value) => panic!("not refused: {value:?}"),
            Err(err) => (err.kind(), err.message().to_string()),
        }
    }

    #[test]
    fn each_setter_refuses_a_value_outside_its_range_and_keeps_the_settings() {
        let mut chunker = CoreChunkerTrainerConfig::new();
        let before = chunker.clone();
        for (result, message) in [
            (
                chunker.set_dictionary("jumandic"),
                "there is no schema for the dictionary jumandic; there are schemas for ipadic, unidic, unidic-cwj, unidic-csj",
            ),
            (
                chunker.set_regularization("elasticnet"),
                "regularization must be 'l1' or 'l2', got 'elasticnet'",
            ),
            (
                chunker.set_lambda(Some(-1.0)),
                "lambda must be a finite number >= 0, got -1",
            ),
            (
                chunker.set_max_iterations(0),
                "max_iterations must be an integer between 1 and 18446744073709551615, got 0",
            ),
            (
                chunker.set_eta(Some(f64::NAN)),
                "eta must be a finite number >= 0, got NaN",
            ),
        ] {
            assert_eq!(
                refused(result),
                (ErrorKind::InvalidArgument, message.to_string())
            );
        }
        assert_eq!(
            refused(chunker.set_threads(Some(0))).0,
            ErrorKind::InvalidArgument
        );
        assert_eq!(chunker, before);

        let mut parser = CoreParserTrainerConfig::new();
        let before = parser.clone();
        for (result, message) in [
            (
                parser.set_algorithm("sgd"),
                "algorithm must be 'dcd' or 'pa', got 'sgd'",
            ),
            (
                parser.set_cost(Some(0.0)),
                "cost must be a finite number > 0, got 0",
            ),
            (
                parser.set_pairs("all"),
                "pairs must be 'exact' or 'hashed', got 'all'",
            ),
            (
                parser.set_bits(31),
                "bits must be an integer from 1 to 30, got 31",
            ),
            (
                parser.set_pair_threshold(f64::INFINITY),
                "pair_threshold must be a finite number >= 0, got Infinity",
            ),
            (
                parser.set_quantization("f16"),
                "quantization must be 'f32', 'i16' or 'i8', got 'f16'",
            ),
        ] {
            assert_eq!(
                refused(result),
                (ErrorKind::InvalidArgument, message.to_string())
            );
        }
        assert_eq!(
            refused(parser.set_iterations(0)).0,
            ErrorKind::InvalidArgument
        );
        assert_eq!(refused(parser.set_bits(0)).0, ErrorKind::InvalidArgument);
        assert_eq!(parser, before);
    }

    #[test]
    fn the_names_are_taken_in_any_case() {
        let mut chunker = CoreChunkerTrainerConfig::new();
        chunker.set_regularization("L2").unwrap();
        assert!(chunker.l2);
        let mut parser = CoreParserTrainerConfig::new();
        parser.set_algorithm("PA").unwrap();
        parser.set_pairs("Exact").unwrap();
        parser.set_quantization("I16").unwrap();
        assert!(parser.passive_aggressive && parser.exact_pairs);
        assert_eq!(parser.quantization, 1);
    }

    #[cfg(feature = "train")]
    #[test]
    fn the_dictionaries_are_those_with_a_schema() {
        assert_eq!(DICTIONARIES, lindera_dependency::Schema::DICTIONARIES);
    }

    #[cfg(not(feature = "train"))]
    #[test]
    fn a_build_without_train_refuses_the_training() {
        let (kind, message) = refused(train_chunker(&CoreChunkerTrainerConfig::new()));
        assert_eq!(kind, ErrorKind::Runtime);
        assert!(message.contains("the feature `train`"), "{message}");
        assert_eq!(
            refused(train_parser(&CoreParserTrainerConfig::new())).0,
            ErrorKind::Runtime
        );
    }

    #[cfg(feature = "train")]
    mod with_train {
        use std::fs;
        use std::path::Path;

        use lindera_dependency::chunker::Regularization;
        use lindera_dependency::model::Model;
        use lindera_dependency::parser::Quantization;
        use lindera_dependency::training::{
            self, ChunkerFileOptions, ParserAlgorithm, ParserFileOptions, ParserPairs,
        };

        use super::*;

        /// The training data of the tests of the bindings.
        const TRAINING: &str = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../resources/dependency/training/train.lattice"
        );

        /// Settings of the chunker other than the defaults, each one.
        fn chunker_config(output: &Path) -> CoreChunkerTrainerConfig {
            let mut config = CoreChunkerTrainerConfig::new();
            config.input = Some(PathBuf::from(TRAINING));
            config.output = Some(output.to_path_buf());
            config.set_columns(Some("pos,surface,cform")).unwrap();
            config.set_regularization("l2").unwrap();
            config.set_lambda(Some(0.3)).unwrap();
            config.set_max_iterations(50).unwrap();
            config.set_eta(Some(1e-4)).unwrap();
            config.set_threads(Some(2)).unwrap();
            config.set_sentences_only(true);
            config
        }

        /// Settings of the parser other than the defaults, each one.
        fn parser_config(output: &Path, chunker: Option<&Path>) -> CoreParserTrainerConfig {
            let mut config = CoreParserTrainerConfig::new();
            config.input = Some(PathBuf::from(TRAINING));
            config.output = Some(output.to_path_buf());
            config.chunker = chunker.map(Path::to_path_buf);
            config.set_features(Some("source,target,distance")).unwrap();
            config.set_algorithm("pa").unwrap();
            config.set_cost(Some(0.002)).unwrap();
            config.set_iterations(3).unwrap();
            config.set_averaged(true);
            config.set_pairs("exact").unwrap();
            config.set_min_support(2);
            config.set_min_count(2);
            config.set_pair_threshold(0.01).unwrap();
            config.set_quantization("f32").unwrap();
            config.set_seed(7);
            config
        }

        #[test]
        fn every_setting_reaches_the_training_of_the_command_line_tool() {
            let directory = tempfile::tempdir().unwrap();
            let chunker_file = directory.path().join("chunker.bin");
            let model_file = directory.path().join("model.bin");
            train_chunker(&chunker_config(&chunker_file)).unwrap();
            train_parser(&parser_config(&model_file, Some(&chunker_file))).unwrap();

            let mut options = ChunkerFileOptions::default();
            options.columns = Some("pos,surface,cform".to_string());
            options.regularization = Regularization::L2;
            options.lambda = Some(0.3);
            options.max_iterations = 50;
            options.eta = Some(1e-4);
            options.threads = std::num::NonZeroUsize::new(2);
            options.unfinished_texts = false;
            let direct_chunker = directory.path().join("direct-chunker.bin");
            training::train_chunker_file(Path::new(TRAINING), &direct_chunker, &options).unwrap();
            assert_eq!(
                fs::read(&chunker_file).unwrap(),
                fs::read(&direct_chunker).unwrap()
            );

            let mut options = ParserFileOptions::default();
            options.features = "source,target,distance".to_string();
            options.algorithm = ParserAlgorithm::PassiveAggressive;
            options.cost = Some(0.002);
            options.iterations = 3;
            options.averaged = true;
            options.pairs = ParserPairs::Exact;
            options.min_support = 2;
            options.min_count = 2;
            options.pair_threshold = 0.01;
            options.quantization = Quantization::F32;
            options.seed = 7;
            let direct_model = directory.path().join("direct-model.bin");
            training::train_parser_file(
                Path::new(TRAINING),
                &direct_model,
                Some(&direct_chunker),
                &options,
            )
            .unwrap();
            assert_eq!(
                fs::read(&model_file).unwrap(),
                fs::read(&direct_model).unwrap()
            );
        }

        /// The settings of dual coordinate descent and of the hashed table,
        /// which the passive-aggressive settings above leave unread.
        #[test]
        fn the_settings_of_dual_coordinate_descent_reach_the_training() {
            let directory = tempfile::tempdir().unwrap();
            let model_file = directory.path().join("model.bin");
            let mut config = CoreParserTrainerConfig::new();
            config.input = Some(PathBuf::from(TRAINING));
            config.output = Some(model_file.clone());
            config.set_algorithm("dcd").unwrap();
            config.set_cost(Some(0.003)).unwrap();
            config.set_pairs("hashed").unwrap();
            config.set_bits(10).unwrap();
            config.set_quantization("i16").unwrap();
            config.set_seed(7);
            train_parser(&config).unwrap();

            let mut options = ParserFileOptions::default();
            options.cost = Some(0.003);
            options.bits = 10;
            options.quantization = Quantization::I16;
            options.seed = 7;
            let direct = directory.path().join("direct.bin");
            training::train_parser_file(Path::new(TRAINING), &direct, None, &options).unwrap();
            assert_eq!(fs::read(&model_file).unwrap(), fs::read(&direct).unwrap());
        }

        #[test]
        fn the_defaults_are_those_of_the_command_line_tool() {
            let directory = tempfile::tempdir().unwrap();
            let chunker_file = directory.path().join("chunker.bin");
            let direct = directory.path().join("direct.bin");
            let mut config = CoreChunkerTrainerConfig::new();
            config.input = Some(PathBuf::from(TRAINING));
            config.output = Some(chunker_file.clone());
            train_chunker(&config).unwrap();
            training::train_chunker_file(
                Path::new(TRAINING),
                &direct,
                &ChunkerFileOptions::default(),
            )
            .unwrap();
            assert_eq!(fs::read(&chunker_file).unwrap(), fs::read(&direct).unwrap());

            let model_file = directory.path().join("model.bin");
            let mut config = CoreParserTrainerConfig::new();
            config.input = Some(PathBuf::from(TRAINING));
            config.output = Some(model_file.clone());
            config.chunker = Some(chunker_file.clone());
            train_parser(&config).unwrap();
            training::train_parser_file(
                Path::new(TRAINING),
                &direct,
                Some(&chunker_file),
                &ParserFileOptions::default(),
            )
            .unwrap();
            assert_eq!(fs::read(&model_file).unwrap(), fs::read(&direct).unwrap());
            let model = Model::new(fs::read(&model_file).unwrap()).unwrap();
            assert!(model.chunker().is_some() && model.parser().is_some());
        }

        #[test]
        fn the_errors_have_the_kinds_of_what_failed() {
            let directory = tempfile::tempdir().unwrap();
            let output = directory.path().join("model.bin");

            let mut config = CoreChunkerTrainerConfig::new();
            assert_eq!(
                refused(train_chunker(&config)),
                (ErrorKind::InvalidArgument, "input is not set".to_string())
            );
            config.input = Some(directory.path().join("missing.lattice"));
            config.output = Some(output.clone());
            assert_eq!(refused(train_chunker(&config)).0, ErrorKind::Io);

            let not_lattice = directory.path().join("not.lattice");
            fs::write(&not_lattice, "* x\n").unwrap();
            config.input = Some(not_lattice);
            assert_eq!(refused(train_chunker(&config)).0, ErrorKind::Runtime);

            let chunker_file = directory.path().join("chunker.bin");
            let mut config = CoreChunkerTrainerConfig::new();
            config.input = Some(PathBuf::from(TRAINING));
            config.output = Some(chunker_file.clone());
            train_chunker(&config).unwrap();
            let mut config = CoreParserTrainerConfig::new();
            config.input = Some(PathBuf::from(TRAINING));
            config.output = Some(output);
            config.chunker = Some(chunker_file);
            config.set_dictionary("unidic").unwrap();
            assert_eq!(refused(train_parser(&config)).0, ErrorKind::InvalidArgument);
        }

        #[test]
        fn a_setting_read_by_the_training_is_checked_when_it_is_set() {
            let mut chunker = CoreChunkerTrainerConfig::new();
            assert_eq!(
                refused(chunker.set_columns(Some("surface,nothing"))).0,
                ErrorKind::InvalidArgument
            );
            assert_eq!(chunker.columns, None);
            let mut parser = CoreParserTrainerConfig::new();
            assert_eq!(
                refused(parser.set_features(Some("nothing"))).0,
                ErrorKind::InvalidArgument
            );
            assert_eq!(parser.features, None);
        }

        /// The model trained here is read by the token filter
        /// `japanese_dependency`, which gives every token a dependency.
        #[cfg(all(feature = "embed-ipadic", feature = "dependency"))]
        #[test]
        fn the_token_filter_reads_the_model() {
            use serde_json::json;

            use crate::tokenizer::CoreTokenizerBuilder;

            let directory = tempfile::tempdir().unwrap();
            let chunker_file = directory.path().join("chunker.bin");
            let model_file = directory.path().join("model.bin");
            let mut config = CoreChunkerTrainerConfig::new();
            config.input = Some(PathBuf::from(TRAINING));
            config.output = Some(chunker_file.clone());
            train_chunker(&config).unwrap();
            let mut config = CoreParserTrainerConfig::new();
            config.input = Some(PathBuf::from(TRAINING));
            config.output = Some(model_file.clone());
            config.chunker = Some(chunker_file);
            train_parser(&config).unwrap();

            let mut builder = CoreTokenizerBuilder::new().expect("builder");
            builder.set_dictionary("embedded://ipadic");
            builder.append_token_filter(
                "japanese_dependency",
                &json!({ "model": model_file.to_str().unwrap() }),
            );
            let tokenizer = builder.build().expect("tokenizer");
            let views = tokenizer.tokenize("彼は本を読んだ。").expect("tokens");
            assert!(!views.is_empty());
            assert!(views.iter().all(|view| view.dependency.is_some()));
        }
    }
}
