//! Training the chunker and the parser of a dependency model (#1544).
//!
//! `Lindera.train_chunker` and `Lindera.train_parser` do what
//! `lindera dependency train-chunker` and `train-parser` do, through
//! `lindera_binding::dependency_trainer`: the same settings give the same
//! model file. They take the input and the output, and the options of the
//! command as keywords in snake case. As for the training of a dictionary, a
//! name that is not accepted (of a dictionary, a regularization, an
//! algorithm, ...) is an `ArgumentError` and a number outside its range a
//! `RangeError`, both raised before any file is read; a failure once the
//! files are read is a `RuntimeError`.

use std::path::PathBuf;

use magnus::scan_args::{get_kwargs, scan_args};
use magnus::{Error, Integer, RHash, Ruby, Value, function};

use lindera_binding::argument::Positive;
use lindera_binding::dependency_trainer::{
    self, CoreChunkerTrainerConfig, CoreParserTrainerConfig,
};
use lindera_binding::error::{CoreError, ErrorKind};

use crate::util::optional_integer_arg;

/// The `ArgumentError` of a setting that takes a name.
fn argument_error(ruby: &Ruby, err: CoreError) -> Error {
    Error::new(ruby.exception_arg_error(), err.message().to_string())
}

/// The `RangeError` of a number outside its range.
fn range_error(ruby: &Ruby, err: CoreError) -> Error {
    Error::new(ruby.exception_range_error(), err.message().to_string())
}

/// The error of a training: an `ArgumentError` for a setting (a model file
/// of a chunker for another dictionary or without a chunker), a
/// `RuntimeError` for a failure once the files are read.
fn training_error(ruby: &Ruby, err: CoreError) -> Error {
    match err.kind() {
        ErrorKind::InvalidArgument => argument_error(ruby, err),
        _ => Error::new(ruby.exception_runtime_error(), err.message().to_string()),
    }
}

/// Trains the chunker of a dependency model on a file of training data and
/// writes a model file with it, as `lindera dependency train-chunker` does,
/// printing the summary to the standard error.
///
/// Ruby signature: `Lindera.train_chunker(input, output, dictionary: nil,
/// template: nil, columns: nil, regularization: nil, lambda: nil,
/// max_iterations: nil, eta: nil, threads: nil, sentences_only: nil)`;
/// `nil` is the default of each keyword.
///
/// # Arguments
///
/// * `ruby` - Ruby runtime handle (passed by magnus, not by the caller).
/// * `args` - The input (training data in the lattice format), the output
///   (the model file to write), and the keywords: `dictionary:`
///   (`"ipadic"`, `"unidic"`, `"unidic-cwj"` or `"unidic-csj"`), `template:`
///   (a file), `columns:` (as `"surface,pos,cform"`), `regularization:`
///   (`"l1"` or `"l2"`), `lambda:` (finite and >= 0), `max_iterations:` (1
///   or more), `eta:` (finite and >= 0), `threads:` (1 or more) and
///   `sentences_only:`.
///
/// # Returns
///
/// `Ok(())` once the model file is written; an `ArgumentError` or a
/// `RangeError` for a setting that is not accepted, or a `RuntimeError` for
/// a file that cannot be read or written or training data that cannot be
/// trained on.
fn train_chunker(ruby: &Ruby, args: &[Value]) -> Result<(), Error> {
    let args = scan_args::<(String, String), (), (), (), RHash, ()>(args)?;
    let (input, output) = args.required;
    let keywords = get_kwargs::<
        _,
        (),
        (
            Option<Option<String>>,
            Option<Option<String>>,
            Option<Option<String>>,
            Option<Option<String>>,
            Option<Option<f64>>,
            Option<Option<Integer>>,
            Option<Option<f64>>,
            Option<Option<Integer>>,
            Option<Option<bool>>,
        ),
        (),
    >(
        args.keywords,
        &[],
        &[
            "dictionary",
            "template",
            "columns",
            "regularization",
            "lambda",
            "max_iterations",
            "eta",
            "threads",
            "sentences_only",
        ],
    )?;
    let (
        dictionary,
        template,
        columns,
        regularization,
        lambda,
        max_iterations,
        eta,
        threads,
        sentences_only,
    ) = keywords.optional;

    let mut config = CoreChunkerTrainerConfig::new();
    if let Some(dictionary) = dictionary.flatten() {
        config
            .set_dictionary(&dictionary)
            .map_err(|err| argument_error(ruby, err))?;
    }
    config
        .set_columns(columns.flatten().as_deref())
        .map_err(|err| argument_error(ruby, err))?;
    if let Some(regularization) = regularization.flatten() {
        config
            .set_regularization(&regularization)
            .map_err(|err| argument_error(ruby, err))?;
    }
    config
        .set_lambda(lambda.flatten())
        .map_err(|err| range_error(ruby, err))?;
    if let Some(Positive(max_iterations)) =
        optional_integer_arg::<Positive<u64>>(ruby, "max_iterations", max_iterations.flatten())?
    {
        config
            .set_max_iterations(max_iterations)
            .map_err(|err| range_error(ruby, err))?;
    }
    config
        .set_eta(eta.flatten())
        .map_err(|err| range_error(ruby, err))?;
    let threads = optional_integer_arg::<Positive<usize>>(ruby, "threads", threads.flatten())?;
    config
        .set_threads(threads.map(|Positive(threads)| threads))
        .map_err(|err| range_error(ruby, err))?;
    config.set_sentences_only(sentences_only.flatten().unwrap_or(false));
    config.input = Some(PathBuf::from(input));
    config.output = Some(PathBuf::from(output));
    config.template = template.flatten().map(PathBuf::from);
    dependency_trainer::train_chunker(&config).map_err(|err| training_error(ruby, err))
}

/// Trains the parser of a dependency model on a file of training data and
/// writes a model file with it, as `lindera dependency train-parser` does:
/// the parser is added to the model file of the chunker when one is given.
/// Prints the summary to the standard error.
///
/// Ruby signature: `Lindera.train_parser(input, output, chunker: nil,
/// dictionary: nil, features: nil, algorithm: nil, cost: nil,
/// iterations: nil, averaged: nil, pairs: nil, min_support: nil, bits: nil,
/// min_count: nil, pair_threshold: nil, quantization: nil, seed: nil)`;
/// `nil` is the default of each keyword.
///
/// # Arguments
///
/// * `ruby` - Ruby runtime handle (passed by magnus, not by the caller).
/// * `args` - The input (training data in the lattice format, with the
///   head of every bunsetsu), the output (the model file to write), and the
///   keywords: `chunker:` (the model file of a chunker), `dictionary:`,
///   `features:`, `algorithm:` (`"dcd"` or `"pa"`), `cost:` (finite and >
///   0), `iterations:` (1 or more), `averaged:`, `pairs:` (`"hashed"` or
///   `"exact"`), `min_support:`, `bits:` (1 to 30), `min_count:`,
///   `pair_threshold:` (finite and >= 0), `quantization:` (`"i8"`, `"i16"`
///   or `"f32"`) and `seed:`.
///
/// # Returns
///
/// `Ok(())` once the model file is written; an `ArgumentError` or a
/// `RangeError` for a setting that is not accepted or a model file of a
/// chunker for another dictionary or without a chunker, or a `RuntimeError`
/// for a file that cannot be read or written or training data that cannot
/// be trained on.
fn train_parser(ruby: &Ruby, args: &[Value]) -> Result<(), Error> {
    let args = scan_args::<(String, String), (), (), (), RHash, ()>(args)?;
    let (input, output) = args.required;
    // `get_kwargs` takes at most nine optional keywords: the first nine,
    // then the others from what is left, which must be nothing else.
    let first = get_kwargs::<
        _,
        (),
        (
            Option<Option<String>>,
            Option<Option<String>>,
            Option<Option<String>>,
            Option<Option<String>>,
            Option<Option<f64>>,
            Option<Option<Integer>>,
            Option<Option<bool>>,
            Option<Option<String>>,
            Option<Option<Integer>>,
        ),
        RHash,
    >(
        args.keywords,
        &[],
        &[
            "chunker",
            "dictionary",
            "features",
            "algorithm",
            "cost",
            "iterations",
            "averaged",
            "pairs",
            "min_support",
        ],
    )?;
    let (chunker, dictionary, features, algorithm, cost, iterations, averaged, pairs, min_support) =
        first.optional;
    let second = get_kwargs::<
        _,
        (),
        (
            Option<Option<Integer>>,
            Option<Option<Integer>>,
            Option<Option<f64>>,
            Option<Option<String>>,
            Option<Option<Integer>>,
        ),
        (),
    >(
        first.splat,
        &[],
        &[
            "bits",
            "min_count",
            "pair_threshold",
            "quantization",
            "seed",
        ],
    )?;
    let (bits, min_count, pair_threshold, quantization, seed) = second.optional;

    let mut config = CoreParserTrainerConfig::new();
    if let Some(dictionary) = dictionary.flatten() {
        config
            .set_dictionary(&dictionary)
            .map_err(|err| argument_error(ruby, err))?;
    }
    config
        .set_features(features.flatten().as_deref())
        .map_err(|err| argument_error(ruby, err))?;
    if let Some(algorithm) = algorithm.flatten() {
        config
            .set_algorithm(&algorithm)
            .map_err(|err| argument_error(ruby, err))?;
    }
    config
        .set_cost(cost.flatten())
        .map_err(|err| range_error(ruby, err))?;
    if let Some(Positive(iterations)) =
        optional_integer_arg::<Positive<u32>>(ruby, "iterations", iterations.flatten())?
    {
        config
            .set_iterations(iterations)
            .map_err(|err| range_error(ruby, err))?;
    }
    config.set_averaged(averaged.flatten().unwrap_or(false));
    if let Some(pairs) = pairs.flatten() {
        config
            .set_pairs(&pairs)
            .map_err(|err| argument_error(ruby, err))?;
    }
    if let Some(min_support) =
        optional_integer_arg::<u32>(ruby, "min_support", min_support.flatten())?
    {
        config.set_min_support(min_support);
    }
    if let Some(bits) = optional_integer_arg::<u32>(ruby, "bits", bits.flatten())? {
        config
            .set_bits(bits)
            .map_err(|err| range_error(ruby, err))?;
    }
    if let Some(min_count) = optional_integer_arg::<u32>(ruby, "min_count", min_count.flatten())? {
        config.set_min_count(min_count);
    }
    if let Some(pair_threshold) = pair_threshold.flatten() {
        config
            .set_pair_threshold(pair_threshold)
            .map_err(|err| range_error(ruby, err))?;
    }
    if let Some(quantization) = quantization.flatten() {
        config
            .set_quantization(&quantization)
            .map_err(|err| argument_error(ruby, err))?;
    }
    if let Some(seed) = optional_integer_arg::<u64>(ruby, "seed", seed.flatten())? {
        config.set_seed(seed);
    }
    config.input = Some(PathBuf::from(input));
    config.output = Some(PathBuf::from(output));
    config.chunker = chunker.flatten().map(PathBuf::from);
    dependency_trainer::train_parser(&config).map_err(|err| training_error(ruby, err))
}

/// Defines `train_chunker` and `train_parser` in the given Ruby module.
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
    module.define_module_function("train_chunker", function!(train_chunker, -1))?;
    module.define_module_function("train_parser", function!(train_parser, -1))?;
    Ok(())
}
