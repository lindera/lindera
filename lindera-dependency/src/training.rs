//! Training a model file from a file of training data: the steps of
//! `lindera dependency train-chunker` and `train-parser`, which the command
//! line tool and the bindings (through `lindera-binding`) share (#1544).
//!
//! [`train_chunker_file`] reads the training data, trains the chunker with
//! the schema and the defaults of a dictionary, and writes a model file with
//! the chunker. [`train_parser_file`] trains the parser and writes a model
//! file with it, which may start from the model file of a chunker. Both
//! return a summary of the training, whose text ([`fmt::Display`]) is the one
//! the command line tool prints; they print nothing themselves, except the
//! line an iteration the optimizer of the chunker writes to the standard
//! error.
//!
//! The same data and settings give the same bytes: the chunker on any number
//! of threads, the parser from its seed.

use std::fmt;
use std::fs::{self, File};
use std::io::BufReader;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::chunker::{self, Regularization, Template};
use crate::error::{Error, Result};
use crate::lattice::{self, LatticeMorpheme};
use crate::model::{Model, ModelBuilder};
use crate::parser::{self, Algorithm, FeatureSet, Pairs, Quantization};
use crate::schema::Schema;
use crate::sentence::Sentence;

/// The dictionary a training is for when none is given: the one of the
/// first model.
pub const DEFAULT_DICTIONARY: &str = "ipadic";

/// The largest number of iterations of the optimizer of the chunker when
/// none is given.
pub const DEFAULT_MAX_ITERATIONS: u64 = 1000;

/// The cost of the dual coordinate descent of the parser when none is given.
pub const DEFAULT_DCD_COST: f64 = 0.0015;

/// The cost of the passive-aggressive training of the parser when none is
/// given.
pub const DEFAULT_PA_COST: f64 = 0.001;

/// The number of passes of the passive-aggressive training when none is
/// given.
pub const DEFAULT_PA_ITERATIONS: u32 = 10;

/// The number of bits of the hashed table of the pairs when none is given.
pub const DEFAULT_BITS: u32 = 22;

/// What a training from files failed at, for a caller that sorts the
/// errors: the bindings raise another exception for each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TrainingErrorKind {
    /// A setting cannot be used: a dictionary without a schema, columns, a
    /// template or a feature set that cannot be read, or the model file of a
    /// chunker for another dictionary or without a chunker.
    Setting,
    /// A file cannot be opened, read or written.
    File,
    /// What a file holds cannot be trained on or used: training data that
    /// is not in the lattice format or that the training refuses, or a model
    /// file that cannot be read.
    Data,
}

/// The settings of [`train_chunker_file`], with the defaults of
/// `lindera dependency train-chunker`.
///
/// A setting left out (`None`) is the one of the dictionary: its
/// coefficient, columns and template (`chunker::TrainOptions::for_dictionary`),
/// and the tolerance of the convergence test of the optimizer.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ChunkerFileOptions {
    /// The dictionary the model is for: `ipadic`, `unidic`, `unidic-cwj` or
    /// `unidic-csj`.
    pub dictionary: String,
    /// A file with the template, or `None` for the one of the dictionary.
    pub template: Option<PathBuf>,
    /// The columns the template reads (as `surface,pos,cform`), or `None`
    /// for those of the dictionary.
    pub columns: Option<String>,
    /// The regularization.
    pub regularization: Regularization,
    /// The regularization coefficient, or `None` for the one of the
    /// dictionary.
    pub lambda: Option<f64>,
    /// The largest number of iterations of the optimizer.
    pub max_iterations: u64,
    /// The tolerance of the convergence test, or `None` for the default.
    pub eta: Option<f64>,
    /// The number of threads, or `None` for the available parallelism.
    pub threads: Option<NonZeroUsize>,
    /// Whether texts that do not end a sentence are made from the sentences
    /// and added to the training data (`--sentences-only` turns it off).
    pub unfinished_texts: bool,
}

impl Default for ChunkerFileOptions {
    fn default() -> Self {
        Self {
            dictionary: DEFAULT_DICTIONARY.to_string(),
            template: None,
            columns: None,
            regularization: Regularization::L1,
            lambda: None,
            max_iterations: DEFAULT_MAX_ITERATIONS,
            eta: None,
            threads: None,
            unfinished_texts: true,
        }
    }
}

/// The training algorithm of [`train_parser_file`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParserAlgorithm {
    /// Dual coordinate descent, as CaboCha.
    DualCoordinateDescent,
    /// Passive-aggressive, as J.DepP.
    PassiveAggressive,
}

/// How [`train_parser_file`] keeps the weights of the pairs of features.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParserPairs {
    /// A weight of its own for every pair.
    Exact,
    /// A table of a fixed size the pairs are hashed into.
    Hashed,
}

/// The settings of [`train_parser_file`], with the defaults of
/// `lindera dependency train-parser`.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ParserFileOptions {
    /// The dictionary the model is for: `ipadic`, `unidic`, `unidic-cwj` or
    /// `unidic-csj`.
    pub dictionary: String,
    /// The groups of features, as `FeatureSet` writes them.
    pub features: String,
    /// The training algorithm.
    pub algorithm: ParserAlgorithm,
    /// The cost, or `None` for the one of the algorithm.
    pub cost: Option<f64>,
    /// The number of passes of the passive-aggressive training.
    pub iterations: u32,
    /// Whether the passive-aggressive training averages its weights.
    pub averaged: bool,
    /// How the weights of the pairs are kept.
    pub pairs: ParserPairs,
    /// The number of decisions a pair has to be in to be kept, with
    /// [`ParserPairs::Exact`].
    pub min_support: u32,
    /// The number of bits of the table, with [`ParserPairs::Hashed`].
    pub bits: u32,
    /// The number of times a feature has to be seen to be used.
    pub min_count: u32,
    /// The weights of the pairs this close to 0 are left out, with
    /// [`ParserPairs::Exact`].
    pub pair_threshold: f64,
    /// How the weights are stored in the model file.
    pub quantization: Quantization,
    /// The seed of the order the decisions are visited in.
    pub seed: u64,
}

impl Default for ParserFileOptions {
    fn default() -> Self {
        Self {
            dictionary: DEFAULT_DICTIONARY.to_string(),
            features: FeatureSet::default().to_string(),
            algorithm: ParserAlgorithm::DualCoordinateDescent,
            cost: None,
            iterations: DEFAULT_PA_ITERATIONS,
            averaged: false,
            pairs: ParserPairs::Hashed,
            min_support: 1,
            bits: DEFAULT_BITS,
            min_count: 1,
            pair_threshold: 0.0,
            quantization: Quantization::I8,
            seed: 1,
        }
    }
}

/// What [`train_chunker_file`] did. Its text is the summary
/// `lindera dependency train-chunker` prints.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ChunkerSummary {
    /// The file of the training data.
    pub input: PathBuf,
    /// The number of sentences in it.
    pub sentences: usize,
    /// The number of iterations of the optimizer.
    pub iterations: u64,
    /// Whether the optimizer converged before its largest number of
    /// iterations.
    pub converged: bool,
    /// The number of feature strings of the model.
    pub feature_strings: usize,
    /// The number of weights of the model.
    pub weights: usize,
    /// The size of the model file.
    pub bytes: usize,
}

impl fmt::Display for ChunkerSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {} sentences\niterations: {}{}\nfeature strings: {}\nweights: {}\nbytes: {}",
            self.input.display(),
            self.sentences,
            self.iterations,
            if self.converged {
                ""
            } else {
                " (not converged)"
            },
            self.feature_strings,
            self.weights,
            self.bytes
        )
    }
}

/// What [`train_parser_file`] did. Its text is the summary
/// `lindera dependency train-parser` prints.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ParserSummary {
    /// The file of the training data.
    pub input: PathBuf,
    /// The number of sentences in it.
    pub sentences: usize,
    /// The groups of features the parser was trained with.
    pub features: String,
    /// The number of decisions trained on.
    pub instances: usize,
    /// The number of passes over the decisions.
    pub passes: u32,
    /// Whether the training converged.
    pub converged: bool,
    /// The number of updates of the weights.
    pub updates: usize,
    /// The number of feature strings of the model.
    pub feature_strings: usize,
    /// The number of weights of pairs of the model.
    pub pair_weights: usize,
    /// The size of the model file.
    pub bytes: usize,
    /// The seconds the training took.
    pub seconds: f64,
}

impl fmt::Display for ParserSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {} sentences\nfeatures: {}\ninstances: {}\npasses: {}{}\nupdates: {}\nfeature strings: {}\npair weights: {}\nbytes: {}\nseconds: {:.1}",
            self.input.display(),
            self.sentences,
            self.features,
            self.instances,
            self.passes,
            if self.converged {
                ""
            } else {
                " (not converged)"
            },
            self.updates,
            self.feature_strings,
            self.pair_weights,
            self.bytes,
            self.seconds
        )
    }
}

/// Makes an [`Error::Training`].
///
/// # Arguments
///
/// * `kind` - What failed.
/// * `message` - The message, which names the file when there is one.
///
/// # Returns
///
/// The error.
fn training_error(kind: TrainingErrorKind, message: impl Into<String>) -> Error {
    Error::Training {
        kind,
        message: message.into(),
    }
}

/// The schema of a dictionary.
///
/// # Arguments
///
/// * `dictionary` - The name of the dictionary.
///
/// # Returns
///
/// The schema, or an error that lists the dictionaries with a schema.
pub fn schema_of(dictionary: &str) -> Result<Schema> {
    Schema::for_dictionary(dictionary).ok_or_else(|| {
        training_error(
            TrainingErrorKind::Setting,
            format!(
                "there is no schema for the dictionary {dictionary}; there are schemas for {}",
                Schema::DICTIONARIES.join(", ")
            ),
        )
    })
}

/// Reads the sentences of a file in the lattice format.
///
/// # Arguments
///
/// * `path` - The file.
///
/// # Returns
///
/// The sentences, or an error that names the file.
fn read_training_data(path: &Path) -> Result<Vec<Sentence<LatticeMorpheme>>> {
    let file = File::open(path).map_err(|error| {
        training_error(
            TrainingErrorKind::File,
            format!("cannot open {}: {error}", path.display()),
        )
    })?;
    lattice::Reader::new(BufReader::new(file))
        .collect::<Result<Vec<_>>>()
        .map_err(|error| {
            training_error(
                TrainingErrorKind::Data,
                format!("{}: {error}", path.display()),
            )
        })
}

/// Writes a model file.
///
/// # Arguments
///
/// * `path` - The file.
/// * `bytes` - The model.
///
/// # Returns
///
/// `Ok(())`, or an error that names the file.
fn write_model(path: &Path, bytes: &[u8]) -> Result<()> {
    fs::write(path, bytes).map_err(|error| {
        training_error(
            TrainingErrorKind::File,
            format!("cannot write {}: {error}", path.display()),
        )
    })
}

/// Trains the chunker on a file of training data and writes a model file
/// with it, as `lindera dependency train-chunker` does.
///
/// # Arguments
///
/// * `input` - The training data, in the lattice format.
/// * `output` - The model file to write.
/// * `options` - The settings.
///
/// # Returns
///
/// The summary of the training once the model file is written, or the
/// first error, an [`Error::Training`] of the kind of what failed (or an
/// error of the model, which the settings checked here cannot cause).
pub fn train_chunker_file(
    input: &Path,
    output: &Path,
    options: &ChunkerFileOptions,
) -> Result<ChunkerSummary> {
    // The settings of the dictionary, for what is left out.
    let schema = schema_of(&options.dictionary)?;
    let defaults = chunker::TrainOptions::for_dictionary(&options.dictionary).unwrap_or_default();
    let template = match &options.template {
        None => defaults.template,
        Some(path) => {
            let text = fs::read_to_string(path).map_err(|error| {
                training_error(
                    TrainingErrorKind::File,
                    format!("cannot read {}: {error}", path.display()),
                )
            })?;
            Template::parse(&text).map_err(|error| {
                training_error(
                    TrainingErrorKind::Setting,
                    format!("{}: {error}", path.display()),
                )
            })?
        }
    };
    let columns = match &options.columns {
        None => defaults.columns,
        Some(columns) => chunker::parse_columns(columns)
            .map_err(|error| training_error(TrainingErrorKind::Setting, error.to_string()))?,
    };
    let train_options = chunker::TrainOptions {
        schema,
        columns,
        template,
        regularization: options.regularization,
        lambda: options.lambda.unwrap_or(defaults.lambda),
        max_iterations: options.max_iterations,
        eta: options.eta.unwrap_or(defaults.eta),
        threads: options
            .threads
            .or_else(|| std::thread::available_parallelism().ok())
            .map_or(1, NonZeroUsize::get),
        unfinished_texts: options.unfinished_texts,
    };
    let sentences = read_training_data(input)?;
    let trained = chunker::train(&sentences, &train_options).map_err(|error| {
        training_error(
            TrainingErrorKind::Data,
            format!("{}: {error}", input.display()),
        )
    })?;
    let bytes = ModelBuilder::new(&options.dictionary, train_options.schema.clone())?
        .chunker(&trained.model)?
        .to_bytes();
    write_model(output, &bytes)?;
    Ok(ChunkerSummary {
        input: input.to_path_buf(),
        sentences: sentences.len(),
        iterations: trained.iterations,
        converged: trained.converged,
        feature_strings: trained.model.feature_count(),
        weights: trained.model.weight_count(),
        bytes: bytes.len(),
    })
}

/// Trains the parser on a file of training data and writes a model file
/// with it, as `lindera dependency train-parser` does: the parser is made
/// with the schema of the dictionary, and added to the model file of a
/// chunker when one is given.
///
/// # Arguments
///
/// * `input` - The training data, in the lattice format, with the head of
///   every bunsetsu.
/// * `output` - The model file to write.
/// * `chunker` - The model file of a chunker for the same dictionary, which
///   the model file written starts from, or `None` for a model file with
///   the parser alone.
/// * `options` - The settings.
///
/// # Returns
///
/// The summary of the training once the model file is written, or the
/// first error, an [`Error::Training`] of the kind of what failed (or an
/// error of the model, which the settings checked here cannot cause).
pub fn train_parser_file(
    input: &Path,
    output: &Path,
    chunker: Option<&Path>,
    options: &ParserFileOptions,
) -> Result<ParserSummary> {
    let schema = schema_of(&options.dictionary)?;
    let features = FeatureSet::parse(&options.features)
        .map_err(|error| training_error(TrainingErrorKind::Setting, error.to_string()))?;
    let train_options = parser::TrainOptions {
        schema,
        features,
        algorithm: match options.algorithm {
            ParserAlgorithm::DualCoordinateDescent => Algorithm::DualCoordinateDescent {
                cost: options.cost.unwrap_or(DEFAULT_DCD_COST),
            },
            ParserAlgorithm::PassiveAggressive => Algorithm::PassiveAggressive {
                cost: options.cost.unwrap_or(DEFAULT_PA_COST),
                iterations: options.iterations,
                averaged: options.averaged,
            },
        },
        pairs: match options.pairs {
            ParserPairs::Exact => Pairs::Exact {
                min_support: options.min_support,
            },
            ParserPairs::Hashed => Pairs::Hashed { bits: options.bits },
        },
        min_count: options.min_count,
        pair_threshold: options.pair_threshold,
        seed: options.seed,
    };
    // The file the chunker comes from is read before the training: a file
    // that cannot be used is found at once.
    let builder = match chunker {
        None => ModelBuilder::new(&options.dictionary, train_options.schema.clone())?,
        Some(path) => {
            let bytes = fs::read(path).map_err(|error| {
                training_error(
                    TrainingErrorKind::File,
                    format!("cannot read {}: {error}", path.display()),
                )
            })?;
            let model = Model::new(bytes).map_err(|error| {
                training_error(
                    TrainingErrorKind::Data,
                    format!("{}: {error}", path.display()),
                )
            })?;
            model
                .check_dictionary(&options.dictionary)
                .map_err(|error| {
                    training_error(
                        TrainingErrorKind::Setting,
                        format!("{}: {error}", path.display()),
                    )
                })?;
            if model.chunker().is_none() {
                return Err(training_error(
                    TrainingErrorKind::Setting,
                    format!("{}: the model has no chunker", path.display()),
                ));
            }
            ModelBuilder::from_model(&model)
        }
    };

    let sentences = read_training_data(input)?;
    let started = Instant::now();
    let trained = parser::train(&sentences, &train_options).map_err(|error| {
        training_error(
            TrainingErrorKind::Data,
            format!("{}: {error}", input.display()),
        )
    })?;
    let seconds = started.elapsed().as_secs_f64();
    let bytes = builder
        .parser(&trained.model, options.quantization)?
        .to_bytes();
    write_model(output, &bytes)?;
    Ok(ParserSummary {
        input: input.to_path_buf(),
        sentences: sentences.len(),
        features: train_options.features.to_string(),
        instances: trained.instances,
        passes: trained.passes,
        converged: trained.converged,
        updates: trained.updates,
        feature_strings: trained.model.feature_count(),
        pair_weights: trained.model.pair_count(),
        bytes: bytes.len(),
        seconds,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The training data of the tests of the bindings.
    const TRAINING: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../resources/dependency/training/train.lattice"
    );

    /// The sentences of [`TRAINING`].
    fn sentences() -> Vec<Sentence<LatticeMorpheme>> {
        read_training_data(Path::new(TRAINING)).expect("the training data")
    }

    /// The kind and the message of an error the training must give.
    fn refused<T: std::fmt::Debug>(result: Result<T>) -> (TrainingErrorKind, String) {
        match result {
            Err(Error::Training { kind, message }) => (kind, message),
            other => panic!("not a training error: {other:?}"),
        }
    }

    /// One thread, so that the options of the direct call are those of the
    /// file.
    fn chunker_options() -> ChunkerFileOptions {
        ChunkerFileOptions {
            threads: NonZeroUsize::new(1),
            ..ChunkerFileOptions::default()
        }
    }

    #[test]
    fn the_chunker_is_the_one_of_the_steps_called_directly() {
        let directory = tempfile::tempdir().unwrap();
        let output = directory.path().join("model.bin");
        let summary = train_chunker_file(Path::new(TRAINING), &output, &chunker_options()).unwrap();

        let options = chunker::TrainOptions {
            threads: 1,
            ..chunker::TrainOptions::default()
        };
        let trained = chunker::train(&sentences(), &options).unwrap();
        let bytes = ModelBuilder::new("ipadic", Schema::ipadic())
            .unwrap()
            .chunker(&trained.model)
            .unwrap()
            .to_bytes();
        assert_eq!(fs::read(&output).unwrap(), bytes);
        assert_eq!(summary.sentences, 6);
        assert_eq!(summary.iterations, trained.iterations);
        assert_eq!(summary.bytes, bytes.len());
        assert_eq!(
            summary.to_string(),
            format!(
                "{TRAINING}: 6 sentences\niterations: {}{}\nfeature strings: {}\nweights: {}\nbytes: {}",
                trained.iterations,
                if trained.converged {
                    ""
                } else {
                    " (not converged)"
                },
                trained.model.feature_count(),
                trained.model.weight_count(),
                bytes.len()
            )
        );
    }

    #[test]
    fn the_parser_is_the_one_of_the_steps_called_directly() {
        let directory = tempfile::tempdir().unwrap();
        let output = directory.path().join("model.bin");
        let summary = train_parser_file(
            Path::new(TRAINING),
            &output,
            None,
            &ParserFileOptions::default(),
        )
        .unwrap();

        let trained = parser::train(&sentences(), &parser::TrainOptions::default()).unwrap();
        let bytes = ModelBuilder::new("ipadic", Schema::ipadic())
            .unwrap()
            .parser(&trained.model, Quantization::I8)
            .unwrap()
            .to_bytes();
        assert_eq!(fs::read(&output).unwrap(), bytes);
        assert_eq!(summary.instances, trained.instances);
        assert_eq!(summary.features, FeatureSet::default().to_string());
    }

    #[test]
    fn the_parser_goes_into_the_model_file_of_the_chunker() {
        let directory = tempfile::tempdir().unwrap();
        let chunker_file = directory.path().join("chunker.bin");
        let output = directory.path().join("model.bin");
        train_chunker_file(Path::new(TRAINING), &chunker_file, &chunker_options()).unwrap();
        train_parser_file(
            Path::new(TRAINING),
            &output,
            Some(&chunker_file),
            &ParserFileOptions::default(),
        )
        .unwrap();

        let chunker_model = Model::new(fs::read(&chunker_file).unwrap()).unwrap();
        let trained = parser::train(&sentences(), &parser::TrainOptions::default()).unwrap();
        let bytes = ModelBuilder::from_model(&chunker_model)
            .parser(&trained.model, Quantization::I8)
            .unwrap()
            .to_bytes();
        assert_eq!(fs::read(&output).unwrap(), bytes);
        let model = Model::new(fs::read(&output).unwrap()).unwrap();
        assert!(model.chunker().is_some() && model.parser().is_some());
    }

    #[test]
    fn the_settings_of_the_dictionary_fill_what_is_left_out() {
        let directory = tempfile::tempdir().unwrap();
        let output = directory.path().join("model.bin");
        let mut options = chunker_options();
        options.dictionary = "unidic".to_string();
        // The training data has the columns of IPADIC, which are as many as
        // UniDic's template reads: the defaults of UniDic are what is tested.
        let result = train_chunker_file(Path::new(TRAINING), &output, &options);
        let defaults = chunker::TrainOptions::for_dictionary("unidic").unwrap();
        let mut direct = defaults.clone();
        direct.threads = 1;
        match (result, chunker::train(&sentences(), &direct)) {
            (Ok(_), Ok(trained)) => {
                let bytes = ModelBuilder::new("unidic", Schema::unidic())
                    .unwrap()
                    .chunker(&trained.model)
                    .unwrap()
                    .to_bytes();
                assert_eq!(fs::read(&output).unwrap(), bytes);
            }
            (Err(error), Err(direct)) => {
                assert_eq!(error.to_string(), format!("{TRAINING}: {direct}"));
            }
            (result, direct) => panic!("the file gave {result:?}, the direct call {direct:?}"),
        }
    }

    #[test]
    fn the_errors_are_those_of_the_command_line_tool() {
        let directory = tempfile::tempdir().unwrap();
        let output = directory.path().join("model.bin");
        let missing = directory.path().join("missing.lattice");

        let mut options = chunker_options();
        options.dictionary = "jumandic".to_string();
        assert_eq!(
            refused(train_chunker_file(Path::new(TRAINING), &output, &options)),
            (
                TrainingErrorKind::Setting,
                "there is no schema for the dictionary jumandic; there are schemas for ipadic, unidic, unidic-cwj, unidic-csj".to_string()
            )
        );

        let (kind, message) = refused(train_chunker_file(&missing, &output, &chunker_options()));
        assert_eq!(kind, TrainingErrorKind::File);
        assert!(message.starts_with(&format!("cannot open {}: ", missing.display())));

        let mut options = chunker_options();
        options.columns = Some("surface,nothing".to_string());
        assert_eq!(
            refused(train_chunker_file(Path::new(TRAINING), &output, &options)).0,
            TrainingErrorKind::Setting
        );

        let options = ParserFileOptions {
            features: "nothing".to_string(),
            ..ParserFileOptions::default()
        };
        assert_eq!(
            refused(train_parser_file(
                Path::new(TRAINING),
                &output,
                None,
                &options
            ))
            .0,
            TrainingErrorKind::Setting
        );

        let not_lattice = directory.path().join("not.lattice");
        fs::write(&not_lattice, "* x\n").unwrap();
        let (kind, message) = refused(train_chunker_file(
            &not_lattice,
            &output,
            &chunker_options(),
        ));
        assert_eq!(kind, TrainingErrorKind::Data);
        assert!(message.starts_with(&format!("{}: ", not_lattice.display())));

        let chunker_file = directory.path().join("chunker.bin");
        train_chunker_file(Path::new(TRAINING), &chunker_file, &chunker_options()).unwrap();
        let options = ParserFileOptions {
            dictionary: "unidic".to_string(),
            ..ParserFileOptions::default()
        };
        let (kind, message) = refused(train_parser_file(
            Path::new(TRAINING),
            &output,
            Some(&chunker_file),
            &options,
        ));
        assert_eq!(kind, TrainingErrorKind::Setting);
        assert!(message.starts_with(&format!("{}: ", chunker_file.display())));

        let parser_only = directory.path().join("parser.bin");
        train_parser_file(
            Path::new(TRAINING),
            &parser_only,
            None,
            &ParserFileOptions::default(),
        )
        .unwrap();
        assert_eq!(
            refused(train_parser_file(
                Path::new(TRAINING),
                &output,
                Some(&parser_only),
                &ParserFileOptions::default(),
            )),
            (
                TrainingErrorKind::Setting,
                format!("{}: the model has no chunker", parser_only.display())
            )
        );
    }
}
