//! `dev.lindera.Trainer`: training the chunker and the parser of a dependency
//! model (#1544), as `lindera dependency train-chunker` and `train-parser`
//! do.
//!
//! Java makes a configuration, sets its values one by one (each setter
//! checks its value, with the messages of `lindera-binding`), trains with it
//! and frees it, as for the training of a dictionary. A library built
//! without the feature `train` registers the same natives: the trainings and
//! the setters of the columns and of the feature groups fail.

use std::path::PathBuf;

use jni::Env;
use jni::objects::{JByteArray, JClass};
use jni::sys::{jboolean, jdouble, jint, jlong};
use lindera_binding::dependency_trainer::{
    CoreChunkerTrainerConfig, CoreParserTrainerConfig, train_chunker, train_parser,
};

use crate::error::{NativeError, NativeResult, code};
use crate::handle::{borrow, borrow_mut, free, into_handle};
use crate::text::utf8;

/// The texts of the training of a chunker, by their number in Java.
const CHUNKER_TEXTS: [&str; 6] = [
    "input",
    "output",
    "template",
    "dictionary",
    "columns",
    "regularization",
];

/// The texts of the training of a parser, by their number in Java.
const PARSER_TEXTS: [&str; 8] = [
    "input",
    "output",
    "chunker",
    "dictionary",
    "features",
    "algorithm",
    "pairs",
    "quantization",
];

/// The counts of the training of a parser, by their number in Java.
const PARSER_COUNTS: [&str; 4] = ["iterations", "min_support", "bits", "min_count"];

/// The configuration of the training of a chunker at an address, mutably.
///
/// # Safety
///
/// `handle` is the address of a live configuration that no other call
/// holds (Java makes, sets and trains with one in one call).
unsafe fn chunker<'a>(handle: jlong) -> NativeResult<&'a mut CoreChunkerTrainerConfig> {
    // SAFETY: by the contract of this function.
    unsafe { borrow_mut::<CoreChunkerTrainerConfig>(handle, "configuration") }
}

/// The configuration of the training of a parser at an address, mutably.
///
/// # Safety
///
/// `handle` is the address of a live configuration that no other call
/// holds (Java makes, sets and trains with one in one call).
unsafe fn parser<'a>(handle: jlong) -> NativeResult<&'a mut CoreParserTrainerConfig> {
    // SAFETY: by the contract of this function.
    unsafe { borrow_mut::<CoreParserTrainerConfig>(handle, "configuration") }
}

/// The name of a field of a configuration, by its number.
///
/// # Arguments
///
/// * `names` - The names of the fields.
/// * `field` - The number Java passed.
/// * `what` - What the fields are, for the message of an error.
///
/// # Returns
///
/// The name, or an invalid-argument error for a number out of `names`.
fn field_name(names: &[&'static str], field: jint, what: &str) -> NativeResult<&'static str> {
    usize::try_from(field)
        .ok()
        .and_then(|index| names.get(index).copied())
        .ok_or_else(|| NativeError::new(code::INVALID_ARGUMENT, format!("no {what} {field}")))
}

/// A path of a configuration: an empty path is a file that is not set, as
/// in the C API.
fn path(text: String) -> Option<PathBuf> {
    (!text.is_empty()).then(|| PathBuf::from(text))
}

/// `Native.chunkerConfigNew()`: a configuration with the defaults.
pub(crate) fn chunker_config_new<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
) -> NativeResult<jlong> {
    Ok(into_handle(CoreChunkerTrainerConfig::new()))
}

/// `Native.chunkerConfigFree(long)`.
pub(crate) fn chunker_config_free<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<()> {
    // SAFETY: the Java library frees a configuration once, after its calls.
    unsafe { free::<CoreChunkerTrainerConfig>(handle) };
    Ok(())
}

/// `Native.chunkerConfigSetText(long, int, byte[])`: a text of the training,
/// by its number ([`CHUNKER_TEXTS`]). The empty columns are those of the
/// dictionary.
pub(crate) fn chunker_config_set_text<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    field: jint,
    text: JByteArray<'local>,
) -> NativeResult<()> {
    let what = field_name(&CHUNKER_TEXTS, field, "text of the training of a chunker")?;
    let text = utf8(env, &text, what)?;
    // SAFETY: the Java library passes the configuration it made.
    let config = unsafe { chunker(handle) }?;
    match field {
        0 => config.input = path(text),
        1 => config.output = path(text),
        2 => config.template = path(text),
        3 => config.set_dictionary(&text)?,
        4 => config.set_columns((!text.is_empty()).then_some(&text[..]))?,
        _ => config.set_regularization(&text)?,
    }
    Ok(())
}

/// `Native.chunkerConfigSetNumber(long, int, double)`: the lambda (0) or the
/// eta (1).
pub(crate) fn chunker_config_set_number<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    field: jint,
    value: jdouble,
) -> NativeResult<()> {
    let what = field_name(
        &["lambda", "eta"],
        field,
        "number of the training of a chunker",
    )?;
    // SAFETY: the Java library passes the configuration it made.
    let config = unsafe { chunker(handle) }?;
    match what {
        "lambda" => config.set_lambda(Some(value))?,
        _ => config.set_eta(Some(value))?,
    }
    Ok(())
}

/// `Native.chunkerConfigSetMaxIterations(long, long)`.
pub(crate) fn chunker_config_set_max_iterations<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    max_iterations: jlong,
) -> NativeResult<()> {
    let max_iterations = u64::try_from(max_iterations).map_err(|_| {
        NativeError::new(
            code::INVALID_ARGUMENT,
            format!("the most iterations is negative: {max_iterations}"),
        )
    })?;
    // SAFETY: the Java library passes the configuration it made.
    unsafe { chunker(handle) }?.set_max_iterations(max_iterations)?;
    Ok(())
}

/// `Native.chunkerConfigSetThreads(long, int)`: 0 for as many as the machine
/// has CPUs.
pub(crate) fn chunker_config_set_threads<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    threads: jint,
) -> NativeResult<()> {
    let threads = usize::try_from(threads).map_err(|_| {
        NativeError::new(
            code::INVALID_ARGUMENT,
            format!("the number of threads is negative: {threads}"),
        )
    })?;
    // SAFETY: the Java library passes the configuration it made.
    unsafe { chunker(handle) }?.set_threads((threads != 0).then_some(threads))?;
    Ok(())
}

/// `Native.chunkerConfigSetSentencesOnly(long, boolean)`.
pub(crate) fn chunker_config_set_sentences_only<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    sentences_only: jboolean,
) -> NativeResult<()> {
    // SAFETY: the Java library passes the configuration it made.
    unsafe { chunker(handle) }?.set_sentences_only(sentences_only);
    Ok(())
}

/// `Native.chunkerTrain(long)`: trains a chunker with a configuration, and
/// writes the model file to its output.
pub(crate) fn chunker_train<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<()> {
    // SAFETY: the Java library passes the configuration it made.
    let config = unsafe { borrow::<CoreChunkerTrainerConfig>(handle, "configuration") }?;
    train_chunker(config)?;
    Ok(())
}

/// `Native.parserConfigNew()`: a configuration with the defaults.
pub(crate) fn parser_config_new<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
) -> NativeResult<jlong> {
    Ok(into_handle(CoreParserTrainerConfig::new()))
}

/// `Native.parserConfigFree(long)`.
pub(crate) fn parser_config_free<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<()> {
    // SAFETY: the Java library frees a configuration once, after its calls.
    unsafe { free::<CoreParserTrainerConfig>(handle) };
    Ok(())
}

/// `Native.parserConfigSetText(long, int, byte[])`: a text of the training,
/// by its number ([`PARSER_TEXTS`]). The empty feature groups are the
/// default ones.
pub(crate) fn parser_config_set_text<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    field: jint,
    text: JByteArray<'local>,
) -> NativeResult<()> {
    let what = field_name(&PARSER_TEXTS, field, "text of the training of a parser")?;
    let text = utf8(env, &text, what)?;
    // SAFETY: the Java library passes the configuration it made.
    let config = unsafe { parser(handle) }?;
    match field {
        0 => config.input = path(text),
        1 => config.output = path(text),
        2 => config.chunker = path(text),
        3 => config.set_dictionary(&text)?,
        4 => config.set_features((!text.is_empty()).then_some(&text[..]))?,
        5 => config.set_algorithm(&text)?,
        6 => config.set_pairs(&text)?,
        _ => config.set_quantization(&text)?,
    }
    Ok(())
}

/// `Native.parserConfigSetNumber(long, int, double)`: the cost (0) or the
/// threshold of the pairs (1).
pub(crate) fn parser_config_set_number<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    field: jint,
    value: jdouble,
) -> NativeResult<()> {
    let what = field_name(
        &["cost", "pair_threshold"],
        field,
        "number of the training of a parser",
    )?;
    // SAFETY: the Java library passes the configuration it made.
    let config = unsafe { parser(handle) }?;
    match what {
        "cost" => config.set_cost(Some(value))?,
        _ => config.set_pair_threshold(value)?,
    }
    Ok(())
}

/// `Native.parserConfigSetCount(long, int, long)`: a count of the training,
/// by its number ([`PARSER_COUNTS`]): the passes, the support of a pair, the
/// bits of the table, or the count of a feature.
pub(crate) fn parser_config_set_count<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    field: jint,
    value: jlong,
) -> NativeResult<()> {
    let what = field_name(&PARSER_COUNTS, field, "count of the training of a parser")?;
    let count = u32::try_from(value).map_err(|_| {
        NativeError::new(
            code::INVALID_ARGUMENT,
            format!(
                "{what} must be an integer between 0 and {}, got {value}",
                u32::MAX
            ),
        )
    })?;
    // SAFETY: the Java library passes the configuration it made.
    let config = unsafe { parser(handle) }?;
    match what {
        "iterations" => config.set_iterations(count)?,
        "min_support" => config.set_min_support(count),
        "bits" => config.set_bits(count)?,
        _ => config.set_min_count(count),
    }
    Ok(())
}

/// `Native.parserConfigSetSeed(long, long)`.
pub(crate) fn parser_config_set_seed<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    seed: jlong,
) -> NativeResult<()> {
    let seed = u64::try_from(seed).map_err(|_| {
        NativeError::new(
            code::INVALID_ARGUMENT,
            format!("the seed is negative: {seed}"),
        )
    })?;
    // SAFETY: the Java library passes the configuration it made.
    unsafe { parser(handle) }?.set_seed(seed);
    Ok(())
}

/// `Native.parserConfigSetAveraged(long, boolean)`.
pub(crate) fn parser_config_set_averaged<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    averaged: jboolean,
) -> NativeResult<()> {
    // SAFETY: the Java library passes the configuration it made.
    unsafe { parser(handle) }?.set_averaged(averaged);
    Ok(())
}

/// `Native.parserTrain(long)`: trains a parser with a configuration, and
/// writes the model file to its output.
pub(crate) fn parser_train<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<()> {
    // SAFETY: the Java library passes the configuration it made.
    let config = unsafe { borrow::<CoreParserTrainerConfig>(handle, "configuration") }?;
    train_parser(config)?;
    Ok(())
}
