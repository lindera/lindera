//! Training a dependency model (#1544): the settings of the training of the
//! chunker and of the parser, and the two trainings, as
//! `lindera dependency train-chunker` and `train-parser` run them. The same
//! training data and settings give the same model file as the command.
//!
//! The training of the chunker writes a model file with the chunker alone;
//! the training of the parser adds the parser to the model file of a chunker
//! when one is set, and writes a model file with the parser alone otherwise.
//! The token filter `japanese_dependency` needs both.
//!
//! The functions are in every build of the library. In one without the
//! feature `train`, the two trainings and the setters of the columns and of
//! the feature groups fail with `LINDERA_STATUS_RUNTIME`.

use lindera_binding::dependency_trainer::{
    CoreChunkerTrainerConfig, CoreParserTrainerConfig, train_chunker, train_parser,
};
use lindera_binding::{CoreError, CoreResult};

use crate::error::{LinderaError, LinderaStatus};
use crate::string::text_arg;
use crate::trainer::file_arg;

/// The settings of the training of the chunker of a dependency model.
/// `lindera_chunker_trainer_config_new` makes one with the default values
/// and `lindera_chunker_trainer_config_free` frees it.
pub struct LinderaChunkerTrainerConfig {
    /// The settings of lindera-binding.
    inner: CoreChunkerTrainerConfig,
}

/// The settings of the training of the parser of a dependency model.
/// `lindera_parser_trainer_config_new` makes one with the default values
/// and `lindera_parser_trainer_config_free` frees it.
pub struct LinderaParserTrainerConfig {
    /// The settings of lindera-binding.
    inner: CoreParserTrainerConfig,
}

/// Borrows the settings of the chunker behind a pointer, to change them.
///
/// # Arguments
///
/// * `config` - The pointer a caller passed.
///
/// # Returns
///
/// The settings, or an invalid-argument error for null.
///
/// # Safety
///
/// `config` is null or settings that were not freed, which no other call
/// uses while the result is.
unsafe fn chunker_mut<'a>(
    config: *mut LinderaChunkerTrainerConfig,
) -> CoreResult<&'a mut CoreChunkerTrainerConfig> {
    // SAFETY: by the contract of this function.
    unsafe { config.as_mut() }
        .map(|config| &mut config.inner)
        .ok_or_else(|| CoreError::invalid_argument("config is null"))
}

/// Borrows the settings of the parser behind a pointer, to change them.
///
/// # Arguments
///
/// * `config` - The pointer a caller passed.
///
/// # Returns
///
/// The settings, or an invalid-argument error for null.
///
/// # Safety
///
/// `config` is null or settings that were not freed, which no other call
/// uses while the result is.
unsafe fn parser_mut<'a>(
    config: *mut LinderaParserTrainerConfig,
) -> CoreResult<&'a mut CoreParserTrainerConfig> {
    // SAFETY: by the contract of this function.
    unsafe { config.as_mut() }
        .map(|config| &mut config.inner)
        .ok_or_else(|| CoreError::invalid_argument("config is null"))
}

/// Reads a text a caller passed for a setting whose empty text is its
/// default.
///
/// # Arguments
///
/// * `name` - The name of the argument, for the message of an error.
/// * `text` - The first byte of the text.
/// * `text_len` - The number of bytes.
///
/// # Returns
///
/// The text, or `None` for the empty text; an invalid-argument error for
/// bytes that are not UTF-8.
///
/// # Safety
///
/// `text` is null with a `text_len` of 0, or points to `text_len` readable
/// bytes.
unsafe fn optional_text_arg<'a>(
    name: &str,
    text: *const u8,
    text_len: usize,
) -> CoreResult<Option<&'a str>> {
    // SAFETY: by the contract of this function.
    let text = unsafe { text_arg(name, text, text_len) }?;
    Ok((!text.is_empty()).then_some(text))
}

/// Makes the settings of the training of a chunker, with the default values
/// of `lindera dependency train-chunker`: the dictionary `ipadic`, its
/// columns, template and coefficient, L1 regularization, at most 1000
/// iterations, a convergence tolerance of 0.00005, as many threads as the
/// machine has CPUs, and the texts made from the sentences. The input and
/// the output have no default. Null when the library panics.
#[unsafe(no_mangle)]
pub extern "C" fn lindera_chunker_trainer_config_new() -> *mut LinderaChunkerTrainerConfig {
    guard_or!(std::ptr::null_mut(), {
        Box::into_raw(Box::new(LinderaChunkerTrainerConfig {
            inner: CoreChunkerTrainerConfig::new(),
        }))
    })
}

/// Frees the settings of the training of a chunker. Null does nothing.
///
/// # Safety
///
/// `config` is null or settings a function of this library gave, which were
/// not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_chunker_trainer_config_free(
    config: *mut LinderaChunkerTrainerConfig,
) {
    guard_or!((), {
        if !config.is_null() {
            // SAFETY: by the contract of this function, `config` came from
            // `Box::into_raw` and was not freed.
            drop(unsafe { Box::from_raw(config) });
        }
    })
}

/// Sets the training data: a file in the lattice format, with the bunsetsu
/// of every sentence. `path` is `path_len` bytes of UTF-8; the empty text
/// takes the file out of the settings.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `path` is null with a
/// `path_len` of 0, or points to `path_len` readable bytes. `error` is null
/// or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_chunker_trainer_config_set_input(
    config: *mut LinderaChunkerTrainerConfig,
    path: *const u8,
    path_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let config = unsafe { chunker_mut(config) }?;
        // SAFETY: by the contract of this function.
        config.input = unsafe { file_arg(path, path_len) }?;
        Ok(())
    })
}

/// Sets the model file the training writes. `path` is `path_len` bytes of
/// UTF-8; the empty text takes the file out of the settings.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `path` is null with a
/// `path_len` of 0, or points to `path_len` readable bytes. `error` is null
/// or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_chunker_trainer_config_set_output(
    config: *mut LinderaChunkerTrainerConfig,
    path: *const u8,
    path_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let config = unsafe { chunker_mut(config) }?;
        // SAFETY: by the contract of this function.
        config.output = unsafe { file_arg(path, path_len) }?;
        Ok(())
    })
}

/// Sets a file with the template of the features, in the format of CRF++.
/// `path` is `path_len` bytes of UTF-8; the empty text takes the file out of
/// the settings, so that the template of the dictionary applies.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `path` is null with a
/// `path_len` of 0, or points to `path_len` readable bytes. `error` is null
/// or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_chunker_trainer_config_set_template(
    config: *mut LinderaChunkerTrainerConfig,
    path: *const u8,
    path_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let config = unsafe { chunker_mut(config) }?;
        // SAFETY: by the contract of this function.
        config.template = unsafe { file_arg(path, path_len) }?;
        Ok(())
    })
}

/// Sets the dictionary the model is for, whose schema and defaults the
/// training takes: `ipadic` (the default), `unidic`, `unidic-cwj` or
/// `unidic-csj`, in lower case. `name` is `name_len` bytes of UTF-8.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for
/// any other name.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `name` is null with a
/// `name_len` of 0, or points to `name_len` readable bytes. `error` is null
/// or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_chunker_trainer_config_set_dictionary(
    config: *mut LinderaChunkerTrainerConfig,
    name: *const u8,
    name_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let config = unsafe { chunker_mut(config) }?;
        // SAFETY: by the contract of this function.
        let name = unsafe { text_arg("name", name, name_len) }?;
        config.set_dictionary(name)
    })
}

/// Sets the columns the template reads, as `surface,pos,cform`: `surface`,
/// `pos`, `ctype`, `cform` and `base`. `columns` is `columns_len` bytes of
/// UTF-8; the empty text restores the columns of the dictionary.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for
/// columns that cannot be read, and with `LINDERA_STATUS_RUNTIME` in a
/// library that was built without the feature `train`.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `columns` is null with
/// a `columns_len` of 0, or points to `columns_len` readable bytes. `error`
/// is null or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_chunker_trainer_config_set_columns(
    config: *mut LinderaChunkerTrainerConfig,
    columns: *const u8,
    columns_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let config = unsafe { chunker_mut(config) }?;
        // SAFETY: by the contract of this function.
        let columns = unsafe { optional_text_arg("columns", columns, columns_len) }?;
        config.set_columns(columns)
    })
}

/// Sets the regularization by its name: `l1` (the default) or `l2`, in any
/// ASCII case. `name` is `name_len` bytes of UTF-8.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for
/// any other name.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `name` is null with a
/// `name_len` of 0, or points to `name_len` readable bytes. `error` is null
/// or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_chunker_trainer_config_set_regularization(
    config: *mut LinderaChunkerTrainerConfig,
    name: *const u8,
    name_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let config = unsafe { chunker_mut(config) }?;
        // SAFETY: by the contract of this function.
        let name = unsafe { text_arg("name", name, name_len) }?;
        config.set_regularization(name)
    })
}

/// Sets the regularization coefficient: a finite number, 0 or more. Without
/// it, the coefficient is the one of the dictionary: 0.5 for IPADIC, 0.25
/// for the three UniDic dictionaries;
/// `lindera_chunker_trainer_config_reset_lambda` restores that.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for a
/// value outside the range.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_chunker_trainer_config_set_lambda(
    config: *mut LinderaChunkerTrainerConfig,
    lambda: f64,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { chunker_mut(config) }?.set_lambda(Some(lambda))
    })
}

/// Removes the setting of `lindera_chunker_trainer_config_set_lambda`, so
/// that the coefficient of the dictionary applies.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_chunker_trainer_config_reset_lambda(
    config: *mut LinderaChunkerTrainerConfig,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { chunker_mut(config) }?.set_lambda(None)
    })
}

/// Sets the largest number of iterations: 1 or more (1000 by default).
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for 0.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_chunker_trainer_config_set_max_iterations(
    config: *mut LinderaChunkerTrainerConfig,
    max_iterations: u64,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { chunker_mut(config) }?.set_max_iterations(max_iterations)
    })
}

/// Sets the tolerance of the convergence test: a finite number, 0 or more
/// (0.00005 by default). The training stops before the largest number of
/// iterations once the relative change of the objective stays below it for
/// 3 iterations in a row. Zero turns the test off.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for a
/// value outside the range.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_chunker_trainer_config_set_eta(
    config: *mut LinderaChunkerTrainerConfig,
    eta: f64,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { chunker_mut(config) }?.set_eta(Some(eta))
    })
}

/// Sets the number of threads. 0, the default, is as many as the machine
/// has CPUs. The model does not depend on it.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_chunker_trainer_config_set_threads(
    config: *mut LinderaChunkerTrainerConfig,
    threads: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { chunker_mut(config) }?.set_threads((threads != 0).then_some(threads))
    })
}

/// Sets whether the training reads the sentences alone (`true`), without
/// the texts that do not end as a sentence, which it makes from them by
/// default (`false`).
///
/// # Safety
///
/// `config` is null or settings that were not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_chunker_trainer_config_set_sentences_only(
    config: *mut LinderaChunkerTrainerConfig,
    sentences_only: bool,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { chunker_mut(config) }?.set_sentences_only(sentences_only);
        Ok(())
    })
}

/// Trains a chunker on the training data of the settings and writes a model
/// file with it, as `lindera dependency train-chunker` does. The call
/// returns when the training is over, and writes a line an iteration of the
/// optimizer and the summary of the command to the standard error.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when `config` is null, its
/// input or its output is not set, or its template cannot be parsed; with
/// `LINDERA_STATUS_IO` when a file cannot be opened, read or written; and
/// with `LINDERA_STATUS_RUNTIME` when the training data cannot be trained
/// on, and in a library that was built without the feature `train`.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_chunker_trainer_train(
    config: *const LinderaChunkerTrainerConfig,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let config = unsafe { config.as_ref() }
            .ok_or_else(|| CoreError::invalid_argument("config is null"))?;
        train_chunker(&config.inner)
    })
}

/// Makes the settings of the training of a parser, with the default values
/// of `lindera dependency train-parser`: the dictionary `ipadic`, every
/// group of features but `agree`, dual coordinate descent with its cost
/// (0.0015), a hashed table of 2^22 weights, features seen once or more,
/// weights of 1 byte (`i8`) and the seed 1. The input, the output and the
/// model file of a chunker have no default. Null when the library panics.
#[unsafe(no_mangle)]
pub extern "C" fn lindera_parser_trainer_config_new() -> *mut LinderaParserTrainerConfig {
    guard_or!(std::ptr::null_mut(), {
        Box::into_raw(Box::new(LinderaParserTrainerConfig {
            inner: CoreParserTrainerConfig::new(),
        }))
    })
}

/// Frees the settings of the training of a parser. Null does nothing.
///
/// # Safety
///
/// `config` is null or settings a function of this library gave, which were
/// not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_parser_trainer_config_free(
    config: *mut LinderaParserTrainerConfig,
) {
    guard_or!((), {
        if !config.is_null() {
            // SAFETY: by the contract of this function, `config` came from
            // `Box::into_raw` and was not freed.
            drop(unsafe { Box::from_raw(config) });
        }
    })
}

/// Sets the training data: a file in the lattice format, with the bunsetsu
/// of every sentence and the head of every bunsetsu. `path` is `path_len`
/// bytes of UTF-8; the empty text takes the file out of the settings.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `path` is null with a
/// `path_len` of 0, or points to `path_len` readable bytes. `error` is null
/// or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_parser_trainer_config_set_input(
    config: *mut LinderaParserTrainerConfig,
    path: *const u8,
    path_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let config = unsafe { parser_mut(config) }?;
        // SAFETY: by the contract of this function.
        config.input = unsafe { file_arg(path, path_len) }?;
        Ok(())
    })
}

/// Sets the model file the training writes. `path` is `path_len` bytes of
/// UTF-8; the empty text takes the file out of the settings.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `path` is null with a
/// `path_len` of 0, or points to `path_len` readable bytes. `error` is null
/// or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_parser_trainer_config_set_output(
    config: *mut LinderaParserTrainerConfig,
    path: *const u8,
    path_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let config = unsafe { parser_mut(config) }?;
        // SAFETY: by the contract of this function.
        config.output = unsafe { file_arg(path, path_len) }?;
        Ok(())
    })
}

/// Sets the model file of a chunker for the same dictionary, which the
/// model file the training writes starts from: the training adds the parser
/// to it. `path` is `path_len` bytes of UTF-8; the empty text takes the file
/// out of the settings, so that the training writes a model file with the
/// parser alone.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `path` is null with a
/// `path_len` of 0, or points to `path_len` readable bytes. `error` is null
/// or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_parser_trainer_config_set_chunker(
    config: *mut LinderaParserTrainerConfig,
    path: *const u8,
    path_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let config = unsafe { parser_mut(config) }?;
        // SAFETY: by the contract of this function.
        config.chunker = unsafe { file_arg(path, path_len) }?;
        Ok(())
    })
}

/// Sets the dictionary the model is for, whose schema the training takes:
/// `ipadic` (the default), `unidic`, `unidic-cwj` or `unidic-csj`, in lower
/// case. `name` is `name_len` bytes of UTF-8.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for
/// any other name.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `name` is null with a
/// `name_len` of 0, or points to `name_len` readable bytes. `error` is null
/// or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_parser_trainer_config_set_dictionary(
    config: *mut LinderaParserTrainerConfig,
    name: *const u8,
    name_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let config = unsafe { parser_mut(config) }?;
        // SAFETY: by the contract of this function.
        let name = unsafe { text_arg("name", name, name_len) }?;
        config.set_dictionary(name)
    })
}

/// Sets the groups of features, as `lindera dependency train-parser
/// --features` takes them: names among `distance`, `source`, `target`,
/// `left`, `right`, `children`, `gap`, `after` and `agree`, separated by
/// commas. `features` is `features_len` bytes of UTF-8; the empty text
/// restores the default, every group but `agree`.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for
/// groups that cannot be read, and with `LINDERA_STATUS_RUNTIME` in a
/// library that was built without the feature `train`.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `features` is null
/// with a `features_len` of 0, or points to `features_len` readable bytes.
/// `error` is null or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_parser_trainer_config_set_features(
    config: *mut LinderaParserTrainerConfig,
    features: *const u8,
    features_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let config = unsafe { parser_mut(config) }?;
        // SAFETY: by the contract of this function.
        let features = unsafe { optional_text_arg("features", features, features_len) }?;
        config.set_features(features)
    })
}

/// Sets the algorithm by its name, in any ASCII case: `dcd` (dual
/// coordinate descent on a support vector machine, as CaboCha trains; the
/// default) or `pa` (passive-aggressive, as J.DepP trains). `name` is
/// `name_len` bytes of UTF-8.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for
/// any other name.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `name` is null with a
/// `name_len` of 0, or points to `name_len` readable bytes. `error` is null
/// or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_parser_trainer_config_set_algorithm(
    config: *mut LinderaParserTrainerConfig,
    name: *const u8,
    name_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let config = unsafe { parser_mut(config) }?;
        // SAFETY: by the contract of this function.
        let name = unsafe { text_arg("name", name, name_len) }?;
        config.set_algorithm(name)
    })
}

/// Sets the cost: the most one training decision adds to the weights, a
/// finite number above 0. Without it, the cost is the one of the
/// algorithm: 0.0015 for `dcd`, 0.001 for `pa`;
/// `lindera_parser_trainer_config_reset_cost` restores that.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for a
/// value outside the range.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_parser_trainer_config_set_cost(
    config: *mut LinderaParserTrainerConfig,
    cost: f64,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { parser_mut(config) }?.set_cost(Some(cost))
    })
}

/// Removes the setting of `lindera_parser_trainer_config_set_cost`, so that
/// the cost of the algorithm applies.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_parser_trainer_config_reset_cost(
    config: *mut LinderaParserTrainerConfig,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { parser_mut(config) }?.set_cost(None)
    })
}

/// Sets the passes over the training decisions of `pa`: 1 or more (10 by
/// default).
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for 0.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_parser_trainer_config_set_iterations(
    config: *mut LinderaParserTrainerConfig,
    iterations: u32,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { parser_mut(config) }?.set_iterations(iterations)
    })
}

/// Sets whether `pa` averages the weights after every decision (`false` by
/// default).
///
/// # Safety
///
/// `config` is null or settings that were not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_parser_trainer_config_set_averaged(
    config: *mut LinderaParserTrainerConfig,
    averaged: bool,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { parser_mut(config) }?.set_averaged(averaged);
        Ok(())
    })
}

/// Sets the table of the pairs of features by its name, in any ASCII case:
/// `hashed` (a table of a fixed size the pairs share; the default) or
/// `exact` (a weight for every pair). `name` is `name_len` bytes of UTF-8.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for
/// any other name.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `name` is null with a
/// `name_len` of 0, or points to `name_len` readable bytes. `error` is null
/// or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_parser_trainer_config_set_pairs(
    config: *mut LinderaParserTrainerConfig,
    name: *const u8,
    name_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let config = unsafe { parser_mut(config) }?;
        // SAFETY: by the contract of this function.
        let name = unsafe { text_arg("name", name, name_len) }?;
        config.set_pairs(name)
    })
}

/// Sets, for `exact`, the training decisions a pair has to be in to get a
/// weight (1 by default).
///
/// # Safety
///
/// `config` is null or settings that were not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_parser_trainer_config_set_min_support(
    config: *mut LinderaParserTrainerConfig,
    min_support: u32,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { parser_mut(config) }?.set_min_support(min_support);
        Ok(())
    })
}

/// Sets, for `hashed`, the bits of the table, which has 2^bits weights: 1
/// to 30 (22 by default).
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for a
/// value outside the range.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_parser_trainer_config_set_bits(
    config: *mut LinderaParserTrainerConfig,
    bits: u32,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { parser_mut(config) }?.set_bits(bits)
    })
}

/// Sets the training decisions a feature has to be in to be used (1 by
/// default).
///
/// # Safety
///
/// `config` is null or settings that were not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_parser_trainer_config_set_min_count(
    config: *mut LinderaParserTrainerConfig,
    min_count: u32,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { parser_mut(config) }?.set_min_count(min_count);
        Ok(())
    })
}

/// Sets, for `exact`, the threshold under which a pair is left out: a pair
/// whose weight is closer to 0 is. A finite number, 0 or more (0 by
/// default).
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for a
/// value outside the range.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_parser_trainer_config_set_pair_threshold(
    config: *mut LinderaParserTrainerConfig,
    pair_threshold: f64,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { parser_mut(config) }?.set_pair_threshold(pair_threshold)
    })
}

/// Sets the weights in the file by their name, in any ASCII case: `f32` as
/// they are, or `i16` or `i8` (the default) as whole numbers times a scale.
/// `name` is `name_len` bytes of UTF-8.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for
/// any other name.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `name` is null with a
/// `name_len` of 0, or points to `name_len` readable bytes. `error` is null
/// or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_parser_trainer_config_set_quantization(
    config: *mut LinderaParserTrainerConfig,
    name: *const u8,
    name_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let config = unsafe { parser_mut(config) }?;
        // SAFETY: by the contract of this function.
        let name = unsafe { text_arg("name", name, name_len) }?;
        config.set_quantization(name)
    })
}

/// Sets, for `dcd`, the seed of the order of the training decisions (1 by
/// default).
///
/// # Safety
///
/// `config` is null or settings that were not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_parser_trainer_config_set_seed(
    config: *mut LinderaParserTrainerConfig,
    seed: u64,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { parser_mut(config) }?.set_seed(seed);
        Ok(())
    })
}

/// Trains a parser on the training data of the settings and writes a model
/// file with it, as `lindera dependency train-parser` does: the parser is
/// added to the model file of the chunker when one is set. The call returns
/// when the training is over, and writes the summary of the command to the
/// standard error.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when `config` is null, its
/// input or its output is not set, or the model file of the chunker is for
/// another dictionary or has no chunker; with `LINDERA_STATUS_IO` when a
/// file cannot be opened, read or written; and with
/// `LINDERA_STATUS_RUNTIME` when the training data cannot be trained on, and
/// in a library that was built without the feature `train`.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_parser_trainer_train(
    config: *const LinderaParserTrainerConfig,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let config = unsafe { config.as_ref() }
            .ok_or_else(|| CoreError::invalid_argument("config is null"))?;
        train_parser(&config.inner)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::{LINDERA_STATUS_INVALID_ARGUMENT, LINDERA_STATUS_OK};
    use crate::test_support::outcome;

    /// Calls a setter of the chunker that takes a text.
    fn set_chunker_text(
        setter: unsafe extern "C" fn(
            *mut LinderaChunkerTrainerConfig,
            *const u8,
            usize,
            *mut *mut LinderaError,
        ) -> LinderaStatus,
        config: *mut LinderaChunkerTrainerConfig,
        text: &str,
    ) -> (LinderaStatus, String) {
        // SAFETY: `config` is null or live, and the pointer and the length
        // are those of `text`.
        outcome(|error| unsafe { setter(config, text.as_ptr(), text.len(), error) })
    }

    /// Calls a setter of the parser that takes a text.
    fn set_parser_text(
        setter: unsafe extern "C" fn(
            *mut LinderaParserTrainerConfig,
            *const u8,
            usize,
            *mut *mut LinderaError,
        ) -> LinderaStatus,
        config: *mut LinderaParserTrainerConfig,
        text: &str,
    ) -> (LinderaStatus, String) {
        // SAFETY: `config` is null or live, and the pointer and the length
        // are those of `text`.
        outcome(|error| unsafe { setter(config, text.as_ptr(), text.len(), error) })
    }

    #[test]
    fn a_null_config_is_refused_by_every_function_that_takes_one() {
        let chunker = std::ptr::null_mut();
        let parser = std::ptr::null_mut();
        // SAFETY: null settings are not read; freeing null does nothing.
        let results = unsafe {
            lindera_chunker_trainer_config_free(chunker);
            lindera_parser_trainer_config_free(parser);
            [
                set_chunker_text(lindera_chunker_trainer_config_set_input, chunker, "x"),
                set_chunker_text(
                    lindera_chunker_trainer_config_set_dictionary,
                    chunker,
                    "ipadic",
                ),
                outcome(|error| lindera_chunker_trainer_config_set_lambda(chunker, 1.0, error)),
                outcome(|error| lindera_chunker_trainer_config_reset_lambda(chunker, error)),
                outcome(|error| lindera_chunker_trainer_config_set_threads(chunker, 1, error)),
                outcome(|error| {
                    lindera_chunker_trainer_config_set_sentences_only(chunker, true, error)
                }),
                outcome(|error| lindera_chunker_trainer_train(chunker, error)),
                set_parser_text(lindera_parser_trainer_config_set_chunker, parser, "x"),
                set_parser_text(lindera_parser_trainer_config_set_quantization, parser, "i8"),
                outcome(|error| lindera_parser_trainer_config_set_cost(parser, 1.0, error)),
                outcome(|error| lindera_parser_trainer_config_reset_cost(parser, error)),
                outcome(|error| lindera_parser_trainer_config_set_seed(parser, 1, error)),
                outcome(|error| lindera_parser_trainer_config_set_averaged(parser, true, error)),
                outcome(|error| lindera_parser_trainer_train(parser, error)),
            ]
        };
        for (index, (status, message)) in results.into_iter().enumerate() {
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT, "call {index}");
            assert_eq!(message, "config is null", "call {index}");
        }
    }

    /// A value outside its range is refused with the message of
    /// lindera-binding, which names the setting.
    #[test]
    fn a_value_outside_its_range_is_refused() {
        let chunker = lindera_chunker_trainer_config_new();
        let parser = lindera_parser_trainer_config_new();
        assert!(!chunker.is_null() && !parser.is_null());
        // SAFETY: the settings are live, and freed once.
        let results = unsafe {
            let results = [
                (
                    set_chunker_text(
                        lindera_chunker_trainer_config_set_dictionary,
                        chunker,
                        "jumandic",
                    ),
                    "there is no schema for the dictionary jumandic; there are schemas for ipadic, unidic, unidic-cwj, unidic-csj",
                ),
                (
                    set_chunker_text(
                        lindera_chunker_trainer_config_set_regularization,
                        chunker,
                        "elasticnet",
                    ),
                    "regularization must be 'l1' or 'l2', got 'elasticnet'",
                ),
                (
                    outcome(|error| {
                        lindera_chunker_trainer_config_set_lambda(chunker, -1.0, error)
                    }),
                    "lambda must be a finite number >= 0, got -1",
                ),
                (
                    outcome(|error| {
                        lindera_chunker_trainer_config_set_max_iterations(chunker, 0, error)
                    }),
                    "max_iterations must be an integer between 1 and 18446744073709551615, got 0",
                ),
                (
                    outcome(|error| {
                        lindera_chunker_trainer_config_set_eta(chunker, f64::NAN, error)
                    }),
                    "eta must be a finite number >= 0, got NaN",
                ),
                (
                    set_parser_text(lindera_parser_trainer_config_set_algorithm, parser, "svm"),
                    "algorithm must be 'dcd' or 'pa', got 'svm'",
                ),
                (
                    outcome(|error| lindera_parser_trainer_config_set_cost(parser, 0.0, error)),
                    "cost must be a finite number > 0, got 0",
                ),
                (
                    outcome(|error| lindera_parser_trainer_config_set_iterations(parser, 0, error)),
                    "iterations must be an integer between 1 and 4294967295, got 0",
                ),
                (
                    set_parser_text(lindera_parser_trainer_config_set_pairs, parser, "sparse"),
                    "pairs must be 'exact' or 'hashed', got 'sparse'",
                ),
                (
                    outcome(|error| lindera_parser_trainer_config_set_bits(parser, 31, error)),
                    "bits must be an integer from 1 to 30, got 31",
                ),
                (
                    outcome(|error| {
                        lindera_parser_trainer_config_set_pair_threshold(parser, -0.5, error)
                    }),
                    "pair_threshold must be a finite number >= 0, got -0.5",
                ),
                (
                    set_parser_text(
                        lindera_parser_trainer_config_set_quantization,
                        parser,
                        "f16",
                    ),
                    "quantization must be 'f32', 'i16' or 'i8', got 'f16'",
                ),
            ];
            lindera_chunker_trainer_config_free(chunker);
            lindera_parser_trainer_config_free(parser);
            results
        };
        for (index, ((status, message), expected)) in results.into_iter().enumerate() {
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT, "call {index}");
            assert_eq!(message, expected, "call {index}");
        }
    }

    /// Every value in its range is taken, and the names in any ASCII case.
    #[test]
    fn a_value_in_its_range_is_taken() {
        let chunker = lindera_chunker_trainer_config_new();
        let parser = lindera_parser_trainer_config_new();
        assert!(!chunker.is_null() && !parser.is_null());
        // SAFETY: the settings are live, and freed once.
        let results = unsafe {
            let results = [
                set_chunker_text(
                    lindera_chunker_trainer_config_set_dictionary,
                    chunker,
                    "unidic",
                ),
                set_chunker_text(
                    lindera_chunker_trainer_config_set_regularization,
                    chunker,
                    "L2",
                ),
                set_chunker_text(lindera_chunker_trainer_config_set_template, chunker, ""),
                outcome(|error| lindera_chunker_trainer_config_set_lambda(chunker, 0.0, error)),
                outcome(|error| lindera_chunker_trainer_config_reset_lambda(chunker, error)),
                outcome(|error| {
                    lindera_chunker_trainer_config_set_max_iterations(chunker, u64::MAX, error)
                }),
                outcome(|error| lindera_chunker_trainer_config_set_eta(chunker, 0.0, error)),
                outcome(|error| lindera_chunker_trainer_config_set_threads(chunker, 0, error)),
                outcome(|error| lindera_chunker_trainer_config_set_threads(chunker, 3, error)),
                set_parser_text(
                    lindera_parser_trainer_config_set_dictionary,
                    parser,
                    "unidic-csj",
                ),
                set_parser_text(lindera_parser_trainer_config_set_algorithm, parser, "PA"),
                set_parser_text(lindera_parser_trainer_config_set_pairs, parser, "Exact"),
                set_parser_text(
                    lindera_parser_trainer_config_set_quantization,
                    parser,
                    "F32",
                ),
                set_parser_text(lindera_parser_trainer_config_set_chunker, parser, ""),
                outcome(|error| lindera_parser_trainer_config_set_cost(parser, 1e-9, error)),
                outcome(|error| lindera_parser_trainer_config_reset_cost(parser, error)),
                outcome(|error| lindera_parser_trainer_config_set_iterations(parser, 1, error)),
                outcome(|error| lindera_parser_trainer_config_set_bits(parser, 1, error)),
                outcome(|error| lindera_parser_trainer_config_set_bits(parser, 30, error)),
                outcome(|error| lindera_parser_trainer_config_set_min_support(parser, 0, error)),
                outcome(|error| lindera_parser_trainer_config_set_min_count(parser, 0, error)),
                outcome(|error| {
                    lindera_parser_trainer_config_set_pair_threshold(parser, 0.0, error)
                }),
                outcome(|error| lindera_parser_trainer_config_set_seed(parser, u64::MAX, error)),
            ];
            lindera_chunker_trainer_config_free(chunker);
            lindera_parser_trainer_config_free(parser);
            results
        };
        for (index, (status, message)) in results.into_iter().enumerate() {
            assert_eq!(status, LINDERA_STATUS_OK, "call {index}: {message}");
        }
    }

    #[test]
    fn the_handles_cross_threads() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<LinderaChunkerTrainerConfig>();
        assert_send_sync::<LinderaParserTrainerConfig>();
    }

    /// In a library without the feature `train`, the functions are there and
    /// what needs the feature fails with its own status.
    #[cfg(not(feature = "train"))]
    #[test]
    fn without_the_feature_the_training_fails_with_a_status() {
        use crate::error::LINDERA_STATUS_RUNTIME;

        let chunker = lindera_chunker_trainer_config_new();
        let parser = lindera_parser_trainer_config_new();
        // SAFETY: the settings are live, and freed once.
        let results = unsafe {
            let results = [
                set_chunker_text(
                    lindera_chunker_trainer_config_set_columns,
                    chunker,
                    "surface,pos",
                ),
                outcome(|error| lindera_chunker_trainer_train(chunker, error)),
                set_parser_text(lindera_parser_trainer_config_set_features, parser, "source"),
                outcome(|error| lindera_parser_trainer_train(parser, error)),
            ];
            lindera_chunker_trainer_config_free(chunker);
            lindera_parser_trainer_config_free(parser);
            results
        };
        for (index, (status, message)) in results.into_iter().enumerate() {
            assert_eq!(status, LINDERA_STATUS_RUNTIME, "call {index}: {message}");
            assert!(
                message.ends_with("needs the feature `train`, which this build does not have"),
                "call {index}: {message}"
            );
        }
    }

    #[cfg(feature = "train")]
    mod with_the_feature {
        use std::fs;
        use std::path::{Path, PathBuf};

        use lindera_binding::dependency_trainer::{
            CoreChunkerTrainerConfig, CoreParserTrainerConfig, train_chunker, train_parser,
        };

        use super::super::*;
        use super::{set_chunker_text, set_parser_text};
        use crate::error::{LINDERA_STATUS_INVALID_ARGUMENT, LINDERA_STATUS_IO, LINDERA_STATUS_OK};
        use crate::test_support::outcome;

        /// The training data of the tests of the bindings.
        const TRAINING: &str = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../resources/dependency/training/train.lattice"
        );

        /// A template of the chunker, other than those of the dictionaries.
        const TEMPLATE: &str = "U00:%x[-1,0]\nU01:%x[0,0]\nU02:%x[1,0]\nU10:%x[0,1]\nB\n";

        /// Asserts that a call succeeded.
        fn ok((status, message): (LinderaStatus, String)) {
            assert_eq!(status, LINDERA_STATUS_OK, "{message}");
        }

        /// Settings of the chunker with the input and `output`. The caller
        /// frees them.
        fn chunker_settings(output: &Path) -> *mut LinderaChunkerTrainerConfig {
            let config = lindera_chunker_trainer_config_new();
            ok(set_chunker_text(
                lindera_chunker_trainer_config_set_input,
                config,
                TRAINING,
            ));
            ok(set_chunker_text(
                lindera_chunker_trainer_config_set_output,
                config,
                output.to_str().unwrap(),
            ));
            config
        }

        /// Settings of the parser with the input and `output`. The caller
        /// frees them.
        fn parser_settings(output: &Path) -> *mut LinderaParserTrainerConfig {
            let config = lindera_parser_trainer_config_new();
            ok(set_parser_text(
                lindera_parser_trainer_config_set_input,
                config,
                TRAINING,
            ));
            ok(set_parser_text(
                lindera_parser_trainer_config_set_output,
                config,
                output.to_str().unwrap(),
            ));
            config
        }

        /// Trains a chunker with settings, and frees them.
        fn train_and_free_chunker(config: *mut LinderaChunkerTrainerConfig) {
            // SAFETY: the settings are live, and freed once.
            let result = unsafe {
                let result = outcome(|error| lindera_chunker_trainer_train(config, error));
                lindera_chunker_trainer_config_free(config);
                result
            };
            ok(result);
        }

        /// Trains a parser with settings, and frees them.
        fn train_and_free_parser(config: *mut LinderaParserTrainerConfig) {
            // SAFETY: the settings are live, and freed once.
            let result = unsafe {
                let result = outcome(|error| lindera_parser_trainer_train(config, error));
                lindera_parser_trainer_config_free(config);
                result
            };
            ok(result);
        }

        /// The settings of lindera-binding with the input and `output`.
        fn core_chunker(output: &Path) -> CoreChunkerTrainerConfig {
            let mut config = CoreChunkerTrainerConfig::new();
            config.input = Some(PathBuf::from(TRAINING));
            config.output = Some(output.to_path_buf());
            config
        }

        /// The settings of lindera-binding with the input and `output`.
        fn core_parser(output: &Path) -> CoreParserTrainerConfig {
            let mut config = CoreParserTrainerConfig::new();
            config.input = Some(PathBuf::from(TRAINING));
            config.output = Some(output.to_path_buf());
            config
        }

        /// Each setting of the chunker, and each setting of the parser that
        /// passive-aggressive training reads, reaches the training: the
        /// model files are those of lindera-binding with the same settings.
        #[test]
        #[cfg_attr(miri, ignore)]
        fn every_setting_reaches_the_training() {
            let directory = tempfile::tempdir().unwrap();
            let path = |name: &str| directory.path().join(name);
            let template = path("template.txt");
            fs::write(&template, TEMPLATE).unwrap();

            let config = chunker_settings(&path("chunker.bin"));
            ok(set_chunker_text(
                lindera_chunker_trainer_config_set_template,
                config,
                template.to_str().unwrap(),
            ));
            ok(set_chunker_text(
                lindera_chunker_trainer_config_set_columns,
                config,
                "pos,surface",
            ));
            ok(set_chunker_text(
                lindera_chunker_trainer_config_set_regularization,
                config,
                "l2",
            ));
            // SAFETY: the settings are live.
            unsafe {
                ok(outcome(|error| {
                    lindera_chunker_trainer_config_set_lambda(config, 0.3, error)
                }));
                ok(outcome(|error| {
                    lindera_chunker_trainer_config_set_max_iterations(config, 50, error)
                }));
                ok(outcome(|error| {
                    lindera_chunker_trainer_config_set_eta(config, 1e-4, error)
                }));
                ok(outcome(|error| {
                    lindera_chunker_trainer_config_set_threads(config, 2, error)
                }));
                ok(outcome(|error| {
                    lindera_chunker_trainer_config_set_sentences_only(config, true, error)
                }));
            }
            train_and_free_chunker(config);

            let mut core = core_chunker(&path("core-chunker.bin"));
            core.template = Some(template.clone());
            core.set_columns(Some("pos,surface")).unwrap();
            core.set_regularization("l2").unwrap();
            core.set_lambda(Some(0.3)).unwrap();
            core.set_max_iterations(50).unwrap();
            core.set_eta(Some(1e-4)).unwrap();
            core.set_threads(Some(2)).unwrap();
            core.set_sentences_only(true);
            train_chunker(&core).unwrap();
            assert_eq!(
                fs::read(path("chunker.bin")).unwrap(),
                fs::read(path("core-chunker.bin")).unwrap()
            );

            let config = parser_settings(&path("model.bin"));
            ok(set_parser_text(
                lindera_parser_trainer_config_set_chunker,
                config,
                path("chunker.bin").to_str().unwrap(),
            ));
            ok(set_parser_text(
                lindera_parser_trainer_config_set_features,
                config,
                "source,target,distance",
            ));
            ok(set_parser_text(
                lindera_parser_trainer_config_set_algorithm,
                config,
                "pa",
            ));
            ok(set_parser_text(
                lindera_parser_trainer_config_set_pairs,
                config,
                "exact",
            ));
            ok(set_parser_text(
                lindera_parser_trainer_config_set_quantization,
                config,
                "f32",
            ));
            // SAFETY: the settings are live.
            unsafe {
                ok(outcome(|error| {
                    lindera_parser_trainer_config_set_cost(config, 0.002, error)
                }));
                ok(outcome(|error| {
                    lindera_parser_trainer_config_set_iterations(config, 3, error)
                }));
                ok(outcome(|error| {
                    lindera_parser_trainer_config_set_averaged(config, true, error)
                }));
                ok(outcome(|error| {
                    lindera_parser_trainer_config_set_min_support(config, 2, error)
                }));
                ok(outcome(|error| {
                    lindera_parser_trainer_config_set_min_count(config, 2, error)
                }));
                ok(outcome(|error| {
                    lindera_parser_trainer_config_set_pair_threshold(config, 0.01, error)
                }));
            }
            train_and_free_parser(config);

            let mut core = core_parser(&path("core-model.bin"));
            core.chunker = Some(path("chunker.bin"));
            core.set_features(Some("source,target,distance")).unwrap();
            core.set_algorithm("pa").unwrap();
            core.set_pairs("exact").unwrap();
            core.set_quantization("f32").unwrap();
            core.set_cost(Some(0.002)).unwrap();
            core.set_iterations(3).unwrap();
            core.set_averaged(true);
            core.set_min_support(2);
            core.set_min_count(2);
            core.set_pair_threshold(0.01).unwrap();
            train_parser(&core).unwrap();
            assert_eq!(
                fs::read(path("model.bin")).unwrap(),
                fs::read(path("core-model.bin")).unwrap()
            );
        }

        /// The settings of dual coordinate descent and of the hashed table,
        /// which passive-aggressive training leaves unread.
        #[test]
        #[cfg_attr(miri, ignore)]
        fn the_settings_of_dual_coordinate_descent_reach_the_training() {
            let directory = tempfile::tempdir().unwrap();
            let path = |name: &str| directory.path().join(name);

            let config = parser_settings(&path("model.bin"));
            ok(set_parser_text(
                lindera_parser_trainer_config_set_quantization,
                config,
                "i16",
            ));
            // SAFETY: the settings are live.
            unsafe {
                ok(outcome(|error| {
                    lindera_parser_trainer_config_set_bits(config, 10, error)
                }));
                ok(outcome(|error| {
                    lindera_parser_trainer_config_set_seed(config, 7, error)
                }));
            }
            train_and_free_parser(config);

            let mut core = core_parser(&path("core-model.bin"));
            core.set_quantization("i16").unwrap();
            core.set_bits(10).unwrap();
            core.set_seed(7);
            train_parser(&core).unwrap();
            assert_eq!(
                fs::read(path("model.bin")).unwrap(),
                fs::read(path("core-model.bin")).unwrap()
            );
        }

        /// A setting taken back (the empty text, a reset, 0 threads) is the
        /// default again: the model files are those of the default
        /// settings of lindera-binding.
        #[test]
        #[cfg_attr(miri, ignore)]
        fn a_setting_taken_back_is_the_default() {
            let directory = tempfile::tempdir().unwrap();
            let path = |name: &str| directory.path().join(name);
            let template = path("template.txt");
            fs::write(&template, TEMPLATE).unwrap();

            let config = chunker_settings(&path("chunker.bin"));
            ok(set_chunker_text(
                lindera_chunker_trainer_config_set_template,
                config,
                template.to_str().unwrap(),
            ));
            ok(set_chunker_text(
                lindera_chunker_trainer_config_set_template,
                config,
                "",
            ));
            ok(set_chunker_text(
                lindera_chunker_trainer_config_set_columns,
                config,
                "pos,surface",
            ));
            ok(set_chunker_text(
                lindera_chunker_trainer_config_set_columns,
                config,
                "",
            ));
            // SAFETY: the settings are live.
            unsafe {
                ok(outcome(|error| {
                    lindera_chunker_trainer_config_set_lambda(config, 0.3, error)
                }));
                ok(outcome(|error| {
                    lindera_chunker_trainer_config_reset_lambda(config, error)
                }));
                ok(outcome(|error| {
                    lindera_chunker_trainer_config_set_threads(config, 0, error)
                }));
            }
            train_and_free_chunker(config);
            train_chunker(&core_chunker(&path("core-chunker.bin"))).unwrap();
            assert_eq!(
                fs::read(path("chunker.bin")).unwrap(),
                fs::read(path("core-chunker.bin")).unwrap()
            );

            let config = parser_settings(&path("model.bin"));
            ok(set_parser_text(
                lindera_parser_trainer_config_set_chunker,
                config,
                path("chunker.bin").to_str().unwrap(),
            ));
            ok(set_parser_text(
                lindera_parser_trainer_config_set_chunker,
                config,
                "",
            ));
            ok(set_parser_text(
                lindera_parser_trainer_config_set_features,
                config,
                "source",
            ));
            ok(set_parser_text(
                lindera_parser_trainer_config_set_features,
                config,
                "",
            ));
            // The cost of passive-aggressive training: that of dual
            // coordinate descent changes no weight of this training data.
            ok(set_parser_text(
                lindera_parser_trainer_config_set_algorithm,
                config,
                "pa",
            ));
            // SAFETY: the settings are live.
            unsafe {
                ok(outcome(|error| {
                    lindera_parser_trainer_config_set_cost(config, 0.01, error)
                }));
                ok(outcome(|error| {
                    lindera_parser_trainer_config_reset_cost(config, error)
                }));
            }
            train_and_free_parser(config);
            let mut core = core_parser(&path("core-model.bin"));
            core.set_algorithm("pa").unwrap();
            train_parser(&core).unwrap();
            assert_eq!(
                fs::read(path("model.bin")).unwrap(),
                fs::read(path("core-model.bin")).unwrap()
            );
        }

        /// A training that cannot start or end says why, with the status of
        /// what failed.
        #[test]
        #[cfg_attr(miri, ignore)]
        fn a_training_that_fails_says_why() {
            let directory = tempfile::tempdir().unwrap();
            let path = |name: &str| directory.path().join(name);

            // No output.
            let config = lindera_chunker_trainer_config_new();
            ok(set_chunker_text(
                lindera_chunker_trainer_config_set_input,
                config,
                TRAINING,
            ));
            // SAFETY: the settings are live, and freed once.
            let (status, message) = unsafe {
                let result = outcome(|error| lindera_chunker_trainer_train(config, error));
                lindera_chunker_trainer_config_free(config);
                result
            };
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT, "{message}");
            assert_eq!(message, "output is not set");

            // A missing input.
            let missing = path("missing.lattice");
            let config = chunker_settings(&path("chunker.bin"));
            ok(set_chunker_text(
                lindera_chunker_trainer_config_set_input,
                config,
                missing.to_str().unwrap(),
            ));
            // SAFETY: the settings are live, and freed once.
            let (status, message) = unsafe {
                let result = outcome(|error| lindera_chunker_trainer_train(config, error));
                lindera_chunker_trainer_config_free(config);
                result
            };
            assert_eq!(status, LINDERA_STATUS_IO, "{message}");
            assert!(
                message.starts_with(&format!("cannot open {}: ", missing.display())),
                "{message}"
            );

            // The model file of a parser as the one of a chunker.
            let parser_only = path("parser.bin");
            train_and_free_parser(parser_settings(&parser_only));
            let config = parser_settings(&path("model.bin"));
            ok(set_parser_text(
                lindera_parser_trainer_config_set_chunker,
                config,
                parser_only.to_str().unwrap(),
            ));
            // SAFETY: the settings are live, and freed once.
            let (status, message) = unsafe {
                let result = outcome(|error| lindera_parser_trainer_train(config, error));
                lindera_parser_trainer_config_free(config);
                result
            };
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT, "{message}");
            assert_eq!(
                message,
                format!("{}: the model has no chunker", parser_only.display())
            );
        }
    }
}
