//! Training a dictionary: the settings of a training, training a model, and
//! exporting the source files of a dictionary from a model.
//!
//! The functions are in every build of the library. In one without the
//! feature `train`, `lindera_trainer_train`, `lindera_trainer_export` and
//! `lindera_trainer_config_set_regularization` fail with
//! `LINDERA_STATUS_RUNTIME`; `lindera_has_feature` tells which build it is.

use std::path::{Path, PathBuf};

use lindera_binding::trainer::{export, train};
use lindera_binding::{CoreError, CoreResult, CoreTrainerConfig};

use crate::error::{LinderaError, LinderaStatus};
use crate::string::text_arg;

/// The settings of a training: the files it reads and writes, and how it
/// regularizes and stops. `lindera_trainer_config_new` makes one with the
/// default values and `lindera_trainer_config_free` frees it.
pub struct LinderaTrainerConfig {
    /// The settings of lindera-binding.
    inner: CoreTrainerConfig,
}

/// Borrows the settings behind a pointer, to change them.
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
unsafe fn config_mut<'a>(
    config: *mut LinderaTrainerConfig,
) -> CoreResult<&'a mut CoreTrainerConfig> {
    // SAFETY: by the contract of this function.
    unsafe { config.as_mut() }
        .map(|config| &mut config.inner)
        .ok_or_else(|| CoreError::invalid_argument("config is null"))
}

/// Reads the path a caller passed for a file of the settings.
///
/// # Arguments
///
/// * `path` - The first byte of the path.
/// * `path_len` - The number of bytes.
///
/// # Returns
///
/// The path, or `None` for the empty text, which takes the file out of the
/// settings; an invalid-argument error for bytes that are not UTF-8.
///
/// # Safety
///
/// `path` is null with a `path_len` of 0, or points to `path_len` readable
/// bytes.
pub(crate) unsafe fn file_arg(path: *const u8, path_len: usize) -> CoreResult<Option<PathBuf>> {
    // SAFETY: by the contract of this function.
    let path = unsafe { text_arg("path", path, path_len) }?;
    Ok((!path.is_empty()).then(|| PathBuf::from(path)))
}

/// Makes the settings of a training, with the default values: a
/// regularization coefficient of 1.0, at most 100 iterations, as many
/// threads as the machine has CPUs, L2 regularization, an Elastic Net L1
/// ratio of 0.5 and a convergence tolerance of 5e-5. The files have no
/// default. Null when the library panics.
#[unsafe(no_mangle)]
pub extern "C" fn lindera_trainer_config_new() -> *mut LinderaTrainerConfig {
    guard_or!(std::ptr::null_mut(), {
        Box::into_raw(Box::new(LinderaTrainerConfig {
            inner: CoreTrainerConfig::new(),
        }))
    })
}

/// Frees the settings of a training. Null does nothing.
///
/// # Safety
///
/// `config` is null or settings a function of this library gave, which were
/// not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_trainer_config_free(config: *mut LinderaTrainerConfig) {
    guard_or!((), {
        if !config.is_null() {
            // SAFETY: by the contract of this function, `config` came from
            // `Box::into_raw` and was not freed.
            drop(unsafe { Box::from_raw(config) });
        }
    })
}

/// Sets the seed lexicon: a CSV file of the words the dictionary starts
/// from. `path` is `path_len` bytes of UTF-8; the empty text takes the file
/// out of the settings.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `path` is null with a
/// `path_len` of 0, or points to `path_len` readable bytes. `error` is null
/// or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_trainer_config_set_seed(
    config: *mut LinderaTrainerConfig,
    path: *const u8,
    path_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let config = unsafe { config_mut(config) }?;
        // SAFETY: by the contract of this function.
        config.seed = unsafe { file_arg(path, path_len) }?;
        Ok(())
    })
}

/// Sets the training corpus: text annotated with the words and their
/// features. `path` is `path_len` bytes of UTF-8; the empty text takes the
/// file out of the settings.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `path` is null with a
/// `path_len` of 0, or points to `path_len` readable bytes. `error` is null
/// or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_trainer_config_set_corpus(
    config: *mut LinderaTrainerConfig,
    path: *const u8,
    path_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let config = unsafe { config_mut(config) }?;
        // SAFETY: by the contract of this function.
        config.corpus = unsafe { file_arg(path, path_len) }?;
        Ok(())
    })
}

/// Sets the character definition (`char.def`). `path` is `path_len` bytes
/// of UTF-8; the empty text takes the file out of the settings.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `path` is null with a
/// `path_len` of 0, or points to `path_len` readable bytes. `error` is null
/// or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_trainer_config_set_char_def(
    config: *mut LinderaTrainerConfig,
    path: *const u8,
    path_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let config = unsafe { config_mut(config) }?;
        // SAFETY: by the contract of this function.
        config.char_def = unsafe { file_arg(path, path_len) }?;
        Ok(())
    })
}

/// Sets the unknown word definition (`unk.def`). `path` is `path_len` bytes
/// of UTF-8; the empty text takes the file out of the settings.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `path` is null with a
/// `path_len` of 0, or points to `path_len` readable bytes. `error` is null
/// or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_trainer_config_set_unk_def(
    config: *mut LinderaTrainerConfig,
    path: *const u8,
    path_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let config = unsafe { config_mut(config) }?;
        // SAFETY: by the contract of this function.
        config.unk_def = unsafe { file_arg(path, path_len) }?;
        Ok(())
    })
}

/// Sets the feature definition (`feature.def`): the templates of the
/// features the model learns. `path` is `path_len` bytes of UTF-8; the empty
/// text takes the file out of the settings.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `path` is null with a
/// `path_len` of 0, or points to `path_len` readable bytes. `error` is null
/// or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_trainer_config_set_feature_def(
    config: *mut LinderaTrainerConfig,
    path: *const u8,
    path_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let config = unsafe { config_mut(config) }?;
        // SAFETY: by the contract of this function.
        config.feature_def = unsafe { file_arg(path, path_len) }?;
        Ok(())
    })
}

/// Sets the rewrite rules (`rewrite.def`). `path` is `path_len` bytes of
/// UTF-8; the empty text takes the file out of the settings.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `path` is null with a
/// `path_len` of 0, or points to `path_len` readable bytes. `error` is null
/// or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_trainer_config_set_rewrite_def(
    config: *mut LinderaTrainerConfig,
    path: *const u8,
    path_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let config = unsafe { config_mut(config) }?;
        // SAFETY: by the contract of this function.
        config.rewrite_def = unsafe { file_arg(path, path_len) }?;
        Ok(())
    })
}

/// Sets the model file the training writes. Its directory is made if it is
/// not there. `path` is `path_len` bytes of UTF-8; the empty text takes the
/// file out of the settings.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `path` is null with a
/// `path_len` of 0, or points to `path_len` readable bytes. `error` is null
/// or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_trainer_config_set_output(
    config: *mut LinderaTrainerConfig,
    path: *const u8,
    path_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let config = unsafe { config_mut(config) }?;
        // SAFETY: by the contract of this function.
        config.output = unsafe { file_arg(path, path_len) }?;
        Ok(())
    })
}

/// Sets the regularization coefficient: a finite number, 0 or more. With L2,
/// MeCab's `-c C` is `1 / C`, so the default, 1.0, is MeCab's `-c 1.0`. Zero
/// disables regularization for every type.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for a
/// value outside the range.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_trainer_config_set_lambda(
    config: *mut LinderaTrainerConfig,
    lambda: f64,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { config_mut(config) }?.set_lambda(lambda)
    })
}

/// Sets the maximum number of iterations: 1 or more.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for 0.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_trainer_config_set_max_iter(
    config: *mut LinderaTrainerConfig,
    max_iter: u64,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { config_mut(config) }?.set_max_iter(max_iter)
    })
}

/// Sets the maximum number of threads. 0, the default, is as many as the
/// machine has CPUs.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_trainer_config_set_max_threads(
    config: *mut LinderaTrainerConfig,
    max_threads: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { config_mut(config) }?.set_max_threads((max_threads != 0).then_some(max_threads))
    })
}

/// Sets the regularization type by its name: `l1`, `l2` (the default) or
/// `elasticnet` (also spelled `elastic_net` and `elastic-net`), in any ASCII
/// case. `name` is `name_len` bytes of UTF-8.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for
/// any other name, and with `LINDERA_STATUS_RUNTIME` in a library that was
/// built without the feature `train`.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `name` is null with a
/// `name_len` of 0, or points to `name_len` readable bytes. `error` is null
/// or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_trainer_config_set_regularization(
    config: *mut LinderaTrainerConfig,
    name: *const u8,
    name_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let config = unsafe { config_mut(config) }?;
        // SAFETY: by the contract of this function.
        let name = unsafe { text_arg("name", name, name_len) }?;
        config.set_regularization(name)
    })
}

/// Sets the L1 ratio of Elastic Net regularization: a number between 0 and
/// 1, which is used only with that type. Zero uses only L2; one uses only
/// L1.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for a
/// value outside the range.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_trainer_config_set_elastic_net_l1_ratio(
    config: *mut LinderaTrainerConfig,
    ratio: f64,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { config_mut(config) }?.set_elastic_net_l1_ratio(ratio)
    })
}

/// Sets the tolerance of the convergence test: a finite number, 0 or more.
/// Training stops before the maximum number of iterations once the relative
/// change of the objective stays below it for 3 iterations in a row. Zero
/// disables the test.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for a
/// value outside the range.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_trainer_config_set_eta(
    config: *mut LinderaTrainerConfig,
    eta: f64,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { config_mut(config) }?.set_eta(eta)
    })
}

/// Trains a model from an annotated corpus and writes it to the output file
/// of the settings, as `lindera dictionary train` does. The call returns
/// when the training is over, and writes its progress to the standard
/// output.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when `config` is null or
/// one of its seven files is not set, with `LINDERA_STATUS_IO` when an input
/// file does not exist or the model cannot be written, and with
/// `LINDERA_STATUS_RUNTIME` when the files cannot be loaded or the training
/// fails, and in a library that was built without the feature `train`.
///
/// # Safety
///
/// `config` is null or settings that were not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_trainer_train(
    config: *const LinderaTrainerConfig,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let config = unsafe { config.as_ref() }
            .ok_or_else(|| CoreError::invalid_argument("config is null"))?;
        train(&config.inner)
    })
}

/// Writes the source files of a dictionary from a trained model, as
/// `lindera dictionary export` does: `lex.csv`, `matrix.def`, `unk.def`,
/// `char.def`, `feature.def`, `rewrite.def`, `left-id.def` and
/// `right-id.def`. `lindera_dictionary_build` builds a dictionary from
/// them.
///
/// `model` is the path of the model file `lindera_trainer_train` wrote, and
/// `output_dir` the directory to write the files to. `metadata` is the path
/// of a `metadata.json` to update with the values of the model and write
/// with the files, or the empty text (`NULL, 0`) for none. The paths are
/// UTF-8. The files that were written are listed on the standard output.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when a path is not UTF-8,
/// with `LINDERA_STATUS_IO` when the model or the metadata does not exist,
/// and with `LINDERA_STATUS_RUNTIME` when the model cannot be loaded or the
/// files cannot be written, and in a library that was built without the
/// feature `train`.
///
/// # Safety
///
/// Each path is null with a length of 0, or points to that many readable
/// bytes. `error` is null or a pointer the function may write a pointer
/// through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_trainer_export(
    model: *const u8,
    model_len: usize,
    output_dir: *const u8,
    output_dir_len: usize,
    metadata: *const u8,
    metadata_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let model = unsafe { text_arg("model", model, model_len) }?;
        // SAFETY: by the contract of this function.
        let output_dir = unsafe { text_arg("output_dir", output_dir, output_dir_len) }?;
        // SAFETY: by the contract of this function.
        let metadata = unsafe { text_arg("metadata", metadata, metadata_len) }?;
        let metadata = (!metadata.is_empty()).then(|| Path::new(metadata));
        export(Path::new(model), Path::new(output_dir), metadata)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::{LINDERA_STATUS_INVALID_ARGUMENT, LINDERA_STATUS_OK};
    use crate::test_support::outcome;

    /// A function that sets a file of the settings.
    type FileSetter = unsafe extern "C" fn(
        *mut LinderaTrainerConfig,
        *const u8,
        usize,
        *mut *mut LinderaError,
    ) -> LinderaStatus;

    /// The seven functions that set a file, in the order of the files of
    /// [`files`].
    const FILE_SETTERS: [FileSetter; 7] = [
        lindera_trainer_config_set_seed,
        lindera_trainer_config_set_corpus,
        lindera_trainer_config_set_char_def,
        lindera_trainer_config_set_unk_def,
        lindera_trainer_config_set_feature_def,
        lindera_trainer_config_set_rewrite_def,
        lindera_trainer_config_set_output,
    ];

    /// The seven files of live settings.
    fn files(config: *const LinderaTrainerConfig) -> [Option<PathBuf>; 7] {
        // SAFETY: `config` is live.
        let inner = unsafe { &(*config).inner };
        [
            inner.seed.clone(),
            inner.corpus.clone(),
            inner.char_def.clone(),
            inner.unk_def.clone(),
            inner.feature_def.clone(),
            inner.rewrite_def.clone(),
            inner.output.clone(),
        ]
    }

    /// The five numbers of live settings, in the order of their setters.
    fn numbers(config: *const LinderaTrainerConfig) -> (f64, u64, Option<usize>, f64, f64) {
        // SAFETY: `config` is live.
        let inner = unsafe { &(*config).inner };
        (
            inner.lambda(),
            inner.max_iter(),
            inner.max_threads(),
            inner.elastic_net_l1_ratio(),
            inner.eta(),
        )
    }

    /// Sets a file; the status and the message of the error.
    fn set_file(
        setter: FileSetter,
        config: *mut LinderaTrainerConfig,
        path: &[u8],
    ) -> (LinderaStatus, String) {
        // SAFETY: `config` is null or live, and the pointer and the length
        // are those of `path`.
        outcome(|error| unsafe { setter(config, path.as_ptr(), path.len(), error) })
    }

    #[test]
    fn new_settings_have_the_defaults_and_no_file() {
        let config = lindera_trainer_config_new();
        assert!(!config.is_null());
        assert_eq!(numbers(config), (1.0, 100, None, 0.5, 5e-5));
        assert!(files(config).iter().all(Option::is_none));
        // SAFETY: the settings are live and freed once; null is allowed.
        unsafe {
            lindera_trainer_config_free(config);
            lindera_trainer_config_free(std::ptr::null_mut());
        }
    }

    #[test]
    fn each_file_setter_sets_its_own_file() {
        let config = lindera_trainer_config_new();
        let mut expected: [Option<PathBuf>; 7] = Default::default();
        for (index, setter) in FILE_SETTERS.into_iter().enumerate() {
            // The path is dropped after the call: the settings copy it.
            let path = format!("/training/辞書-{index}");
            assert_eq!(
                set_file(setter, config, path.as_bytes()).0,
                LINDERA_STATUS_OK
            );
            expected[index] = Some(PathBuf::from(&path));
            drop(path);
            assert_eq!(files(config), expected, "setter {index}");
        }

        // The empty text takes a file out, and a path that is not UTF-8
        // changes nothing.
        for (index, setter) in FILE_SETTERS.into_iter().enumerate() {
            let (status, message) = set_file(setter, config, &[0xff, 0xfe]);
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT, "setter {index}");
            assert!(message.starts_with("path is not valid UTF-8"), "{message}");
            assert_eq!(files(config), expected, "setter {index}");

            // SAFETY: the settings are live; a null text of no byte is not
            // read.
            let (status, message) =
                outcome(|error| unsafe { setter(config, std::ptr::null(), 0, error) });
            assert_eq!(status, LINDERA_STATUS_OK, "{message}");
            expected[index] = None;
            assert_eq!(files(config), expected, "setter {index}");

            let (status, message) = set_file(setter, std::ptr::null_mut(), b"seed.csv");
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT, "setter {index}");
            assert_eq!(message, "config is null");
        }
        // SAFETY: the settings are live and freed once.
        unsafe { lindera_trainer_config_free(config) };
    }

    #[test]
    fn each_number_setter_sets_its_own_value() {
        let config = lindera_trainer_config_new();
        let null = std::ptr::null_mut();
        // SAFETY: the settings are live and freed once.
        unsafe {
            assert_eq!(
                lindera_trainer_config_set_lambda(config, 0.25, null),
                LINDERA_STATUS_OK
            );
            assert_eq!(numbers(config), (0.25, 100, None, 0.5, 5e-5));
            assert_eq!(
                lindera_trainer_config_set_max_iter(config, 7, null),
                LINDERA_STATUS_OK
            );
            assert_eq!(numbers(config), (0.25, 7, None, 0.5, 5e-5));
            assert_eq!(
                lindera_trainer_config_set_max_threads(config, 3, null),
                LINDERA_STATUS_OK
            );
            assert_eq!(numbers(config), (0.25, 7, Some(3), 0.5, 5e-5));
            assert_eq!(
                lindera_trainer_config_set_elastic_net_l1_ratio(config, 0.75, null),
                LINDERA_STATUS_OK
            );
            assert_eq!(numbers(config), (0.25, 7, Some(3), 0.75, 5e-5));
            assert_eq!(
                lindera_trainer_config_set_eta(config, 0.125, null),
                LINDERA_STATUS_OK
            );
            assert_eq!(numbers(config), (0.25, 7, Some(3), 0.75, 0.125));
            // 0 threads is as many as the machine has CPUs, again.
            assert_eq!(
                lindera_trainer_config_set_max_threads(config, 0, null),
                LINDERA_STATUS_OK
            );
            assert_eq!(numbers(config), (0.25, 7, None, 0.75, 0.125));
            lindera_trainer_config_free(config);
        }
    }

    #[test]
    fn a_number_outside_its_range_is_refused_and_changes_nothing() {
        let config = lindera_trainer_config_new();
        let before = numbers(config);
        // SAFETY: the settings are live and freed once.
        let refused = unsafe {
            [
                (
                    outcome(|error| lindera_trainer_config_set_lambda(config, f64::NAN, error)),
                    "lambda must be a finite number >= 0, got NaN",
                ),
                (
                    outcome(|error| lindera_trainer_config_set_lambda(config, -0.5, error)),
                    "lambda must be a finite number >= 0, got -0.5",
                ),
                (
                    outcome(|error| lindera_trainer_config_set_max_iter(config, 0, error)),
                    "max_iter must be an integer between 1 and 18446744073709551615, got 0",
                ),
                (
                    outcome(|error| {
                        lindera_trainer_config_set_elastic_net_l1_ratio(config, 1.5, error)
                    }),
                    "elastic_net_l1_ratio must be a number between 0 and 1, got 1.5",
                ),
                (
                    outcome(|error| lindera_trainer_config_set_eta(config, f64::INFINITY, error)),
                    "eta must be a finite number >= 0, got Infinity",
                ),
            ]
        };
        for ((status, message), expected) in refused {
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT, "{expected}");
            assert_eq!(message, expected);
        }
        assert_eq!(numbers(config), before);

        let null: *mut LinderaTrainerConfig = std::ptr::null_mut();
        // SAFETY: null is refused by every setter.
        let on_null = unsafe {
            [
                outcome(|error| lindera_trainer_config_set_lambda(null, 1.0, error)),
                outcome(|error| lindera_trainer_config_set_max_iter(null, 1, error)),
                outcome(|error| lindera_trainer_config_set_max_threads(null, 1, error)),
                outcome(|error| {
                    lindera_trainer_config_set_regularization(null, b"l2".as_ptr(), 2, error)
                }),
                outcome(|error| lindera_trainer_config_set_elastic_net_l1_ratio(null, 0.5, error)),
                outcome(|error| lindera_trainer_config_set_eta(null, 0.0, error)),
            ]
        };
        for (index, (status, message)) in on_null.into_iter().enumerate() {
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT, "setter {index}");
            assert_eq!(message, "config is null", "setter {index}");
        }
        // SAFETY: the settings are live and freed once.
        unsafe { lindera_trainer_config_free(config) };
    }

    #[test]
    fn the_handle_crosses_threads() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<LinderaTrainerConfig>();
    }

    /// In a library without the feature `train`, the functions are there and
    /// what needs the feature fails with its own status.
    #[cfg(not(feature = "train"))]
    #[test]
    fn without_the_feature_the_training_fails_with_a_status() {
        use crate::error::LINDERA_STATUS_RUNTIME;
        use crate::version::lindera_has_feature;

        let config = lindera_trainer_config_new();
        let name = b"l2";
        let path = b"model.dat";
        // SAFETY: the settings and the texts are live; the settings are
        // freed once.
        let results = unsafe {
            assert!(!lindera_has_feature(b"train".as_ptr(), 5));
            let results = [
                outcome(|error| {
                    lindera_trainer_config_set_regularization(
                        config,
                        name.as_ptr(),
                        name.len(),
                        error,
                    )
                }),
                outcome(|error| lindera_trainer_train(config, error)),
                outcome(|error| {
                    lindera_trainer_export(
                        path.as_ptr(),
                        path.len(),
                        path.as_ptr(),
                        path.len(),
                        std::ptr::null(),
                        0,
                        error,
                    )
                }),
            ];
            lindera_trainer_config_free(config);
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
        use std::path::{Path, PathBuf};

        use lindera::dictionary::trainer::RegularizationType;
        use lindera::dictionary::{Metadata, load_dictionary};
        use lindera::mode::Mode;
        use lindera_binding::CoreTokenizer;
        use lindera_binding::dictionary::build_dictionary;

        use super::super::*;
        use super::{FILE_SETTERS, set_file};
        use crate::error::{
            LINDERA_STATUS_INVALID_ARGUMENT, LINDERA_STATUS_IO, LINDERA_STATUS_OK,
            LINDERA_STATUS_RUNTIME,
        };
        use crate::test_support::outcome;
        use crate::version::lindera_has_feature;

        /// The training files of the repository, on which every setting
        /// trains a different model.
        fn resources() -> PathBuf {
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../resources/training")
        }

        /// Settings that read the six input files of the repository and
        /// write `model`, on one thread. The caller frees them.
        fn settings(model: &Path) -> *mut LinderaTrainerConfig {
            let config = lindera_trainer_config_new();
            let dir = resources();
            let files = [
                dir.join("seed.csv"),
                dir.join("corpus.txt"),
                dir.join("char.def"),
                dir.join("unk.def"),
                dir.join("feature.def"),
                dir.join("rewrite.def"),
                model.to_path_buf(),
            ];
            for (setter, file) in FILE_SETTERS.into_iter().zip(&files) {
                let (status, message) = set_file(setter, config, file.to_str().unwrap().as_bytes());
                assert_eq!(status, LINDERA_STATUS_OK, "{message}");
            }
            // SAFETY: the settings are live.
            let status =
                unsafe { lindera_trainer_config_set_max_threads(config, 1, std::ptr::null_mut()) };
            assert_eq!(status, LINDERA_STATUS_OK);
            config
        }

        /// Trains; the status and the message of the error.
        fn train(config: *const LinderaTrainerConfig) -> (LinderaStatus, String) {
            // SAFETY: `config` is null or live.
            outcome(|error| unsafe { lindera_trainer_train(config, error) })
        }

        /// Exports; the status and the message of the error.
        fn export(
            model: &[u8],
            output_dir: &[u8],
            metadata: Option<&[u8]>,
        ) -> (LinderaStatus, String) {
            let (metadata, metadata_len) = match metadata {
                Some(path) => (path.as_ptr(), path.len()),
                None => (std::ptr::null(), 0),
            };
            // SAFETY: the pointers and the lengths are those of live bytes.
            outcome(|error| unsafe {
                lindera_trainer_export(
                    model.as_ptr(),
                    model.len(),
                    output_dir.as_ptr(),
                    output_dir.len(),
                    metadata,
                    metadata_len,
                    error,
                )
            })
        }

        /// Sets the regularization by its name; the status and the message
        /// of the error.
        fn set_regularization(
            config: *mut LinderaTrainerConfig,
            name: &[u8],
        ) -> (LinderaStatus, String) {
            // SAFETY: `config` is live, and the pointer and the length are
            // those of `name`.
            outcome(|error| unsafe {
                lindera_trainer_config_set_regularization(config, name.as_ptr(), name.len(), error)
            })
        }

        /// Trains into `dir/<name>` after `change` changed the settings,
        /// and returns the bytes of the model.
        fn trained(
            dir: &Path,
            name: &str,
            change: impl FnOnce(*mut LinderaTrainerConfig),
        ) -> Vec<u8> {
            let model = dir.join(name);
            let config = settings(&model);
            change(config);
            let (status, message) = train(config);
            assert_eq!(status, LINDERA_STATUS_OK, "{name}: {message}");
            // SAFETY: the settings are live and freed once.
            unsafe { lindera_trainer_config_free(config) };
            std::fs::read(model).unwrap()
        }

        // The tests below that train or export read and write files, which
        // Miri does not do in its isolation.

        /// The names of the files of a directory, sorted.
        fn children(dir: &Path) -> Vec<String> {
            let mut names: Vec<String> = std::fs::read_dir(dir)
                .unwrap()
                .map(|entry| entry.unwrap().file_name().into_string().unwrap())
                .collect();
            names.sort();
            names
        }

        #[test]
        fn the_library_says_it_has_the_feature() {
            // SAFETY: the pointer and the length are those of the name.
            assert!(unsafe { lindera_has_feature(b"train".as_ptr(), 5) });
        }

        #[test]
        fn a_regularization_is_set_by_its_name() {
            let config = lindera_trainer_config_new();
            // SAFETY: the settings are live.
            let regularization = || unsafe { (*config).inner.regularization() };
            assert_eq!(regularization(), RegularizationType::L2);
            for (name, expected) in [
                ("l1", RegularizationType::L1),
                ("ElasticNet", RegularizationType::ElasticNet),
                ("L2", RegularizationType::L2),
                ("elastic-net", RegularizationType::ElasticNet),
            ] {
                let (status, message) = set_regularization(config, name.as_bytes());
                assert_eq!(status, LINDERA_STATUS_OK, "{name}: {message}");
                assert_eq!(regularization(), expected, "{name}");
            }

            let (status, message) = set_regularization(config, b"l3");
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
            assert_eq!(
                message,
                "regularization must be 'l1', 'l2' or 'elasticnet', got 'l3'"
            );
            let (status, message) = set_regularization(config, &[0xff, 0xfe]);
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
            assert!(message.starts_with("name is not valid UTF-8"), "{message}");
            assert_eq!(regularization(), RegularizationType::ElasticNet);
            // SAFETY: the settings are live and freed once.
            unsafe { lindera_trainer_config_free(config) };
        }

        /// The whole way from a corpus to a tokenizer: the text and the
        /// tokens are those of the tests of the command
        /// (`lindera-cli/tests/cli.rs`, `with_trained_dictionary`).
        #[test]
        #[cfg_attr(miri, ignore)]
        fn a_model_is_trained_exported_and_built_into_a_dictionary() {
            let dir = tempfile::tempdir().unwrap();
            // A directory that is not there yet: the training makes it.
            let model = dir.path().join("models").join("model.dat");
            let config = settings(&model);
            let (status, message) = train(config);
            assert_eq!(status, LINDERA_STATUS_OK, "{message}");
            // SAFETY: the settings are live and freed once.
            unsafe { lindera_trainer_config_free(config) };
            assert!(std::fs::metadata(&model).unwrap().len() > 0);
            let model = model.to_str().unwrap().as_bytes();

            // Without a metadata: the eight files of a dictionary source.
            let plain = dir.path().join("plain");
            let (status, message) = export(model, plain.to_str().unwrap().as_bytes(), None);
            assert_eq!(status, LINDERA_STATUS_OK, "{message}");
            assert_eq!(
                children(&plain),
                [
                    "char.def",
                    "feature.def",
                    "left-id.def",
                    "lex.csv",
                    "matrix.def",
                    "rewrite.def",
                    "right-id.def",
                    "unk.def"
                ]
            );

            // With a metadata, `metadata.json` too, with which the files
            // build into a dictionary.
            let source = dir.path().join("source");
            let base = resources().join("metadata.json");
            let (status, message) = export(
                model,
                source.to_str().unwrap().as_bytes(),
                Some(base.to_str().unwrap().as_bytes()),
            );
            assert_eq!(status, LINDERA_STATUS_OK, "{message}");
            assert_eq!(children(&source).len(), 9);
            let json = std::fs::read_to_string(source.join("metadata.json")).unwrap();
            let metadata: Metadata = serde_json::from_str(&json).unwrap();

            let built = dir.path().join("dictionary");
            build_dictionary(&source, &built, metadata, None).unwrap();
            let dictionary = load_dictionary(built.to_str().unwrap()).unwrap();
            let tokenizer = CoreTokenizer::from_segmenter(Mode::Normal, dictionary, None).unwrap();
            let surfaces: Vec<String> = tokenizer
                .tokenize("これは外国人参政権です。")
                .unwrap()
                .into_iter()
                .map(|token| token.surface().to_string())
                .collect();
            assert_eq!(
                surfaces,
                ["これ", "は", "外国", "人", "参政", "権", "です", "。"]
            );
        }

        #[test]
        #[cfg_attr(miri, ignore)]
        fn each_setting_reaches_the_training() {
            let dir = tempfile::tempdir().unwrap();
            let null = std::ptr::null_mut();
            let default = trained(dir.path(), "default.dat", |_| {});
            let elastic_net = trained(dir.path(), "elasticnet.dat", |config| {
                assert_eq!(
                    set_regularization(config, b"elasticnet").0,
                    LINDERA_STATUS_OK
                );
            });
            // SAFETY (each closure): the settings are live.
            let changed = [
                (
                    "lambda",
                    trained(dir.path(), "lambda.dat", |config| unsafe {
                        assert_eq!(lindera_trainer_config_set_lambda(config, 0.25, null), 0);
                    }),
                    &default,
                ),
                (
                    "max_iter",
                    trained(dir.path(), "max_iter.dat", |config| unsafe {
                        assert_eq!(lindera_trainer_config_set_max_iter(config, 2, null), 0);
                    }),
                    &default,
                ),
                (
                    "regularization",
                    trained(dir.path(), "l1.dat", |config| {
                        assert_eq!(set_regularization(config, b"l1").0, LINDERA_STATUS_OK);
                    }),
                    &default,
                ),
                (
                    "elastic_net_l1_ratio",
                    trained(dir.path(), "ratio.dat", |config| unsafe {
                        assert_eq!(
                            set_regularization(config, b"elasticnet").0,
                            LINDERA_STATUS_OK
                        );
                        assert_eq!(
                            lindera_trainer_config_set_elastic_net_l1_ratio(config, 0.9, null),
                            0
                        );
                    }),
                    &elastic_net,
                ),
                (
                    "eta",
                    trained(dir.path(), "eta.dat", |config| unsafe {
                        assert_eq!(lindera_trainer_config_set_eta(config, 0.0, null), 0);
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
            // The same settings train the same model.
            assert!(default == trained(dir.path(), "again.dat", |_| {}));
        }

        #[test]
        #[cfg_attr(miri, ignore)]
        fn a_training_that_cannot_start_says_why() {
            let dir = tempfile::tempdir().unwrap();
            let model = dir.path().join("model.dat");

            let (status, message) = train(std::ptr::null());
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
            assert_eq!(message, "config is null");

            // No file is set.
            let config = lindera_trainer_config_new();
            let (status, message) = train(config);
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
            assert_eq!(message, "seed is not set");
            // SAFETY: the settings are live and freed once.
            unsafe { lindera_trainer_config_free(config) };

            // A corpus that does not exist.
            let config = settings(&model);
            let (status, _) = set_file(
                lindera_trainer_config_set_corpus,
                config,
                b"/no/such/corpus.txt",
            );
            assert_eq!(status, LINDERA_STATUS_OK);
            let (status, message) = train(config);
            assert_eq!(status, LINDERA_STATUS_IO);
            assert_eq!(message, "corpus file does not exist: /no/such/corpus.txt");

            // A seed lexicon that exists and is no file.
            let (status, _) = set_file(
                lindera_trainer_config_set_corpus,
                config,
                resources().join("corpus.txt").to_str().unwrap().as_bytes(),
            );
            assert_eq!(status, LINDERA_STATUS_OK);
            let (status, _) = set_file(
                lindera_trainer_config_set_seed,
                config,
                dir.path().to_str().unwrap().as_bytes(),
            );
            assert_eq!(status, LINDERA_STATUS_OK);
            let (status, message) = train(config);
            assert_eq!(status, LINDERA_STATUS_RUNTIME, "{message}");
            assert!(
                message.starts_with("Failed to load trainer configuration: "),
                "{message}"
            );
            // SAFETY: the settings are live and freed once.
            unsafe { lindera_trainer_config_free(config) };
            assert!(!model.exists());
        }

        #[test]
        #[cfg_attr(miri, ignore)]
        fn an_export_that_fails_says_why() {
            let dir = tempfile::tempdir().unwrap();
            let output = dir.path().join("exported");
            let output_text = output.to_str().unwrap().as_bytes();

            let (status, message) = export(b"/no/such/model.dat", output_text, None);
            assert_eq!(status, LINDERA_STATUS_IO);
            assert_eq!(message, "Model file does not exist: /no/such/model.dat");

            // A file that is no model.
            let seed = resources().join("seed.csv");
            let seed = seed.to_str().unwrap().as_bytes();
            let (status, message) = export(seed, output_text, None);
            assert_eq!(status, LINDERA_STATUS_RUNTIME);
            assert!(message.starts_with("Failed to load model: "), "{message}");

            let (status, message) = export(seed, output_text, Some(b"/no/such/metadata.json"));
            assert_eq!(status, LINDERA_STATUS_IO);
            assert_eq!(
                message,
                "Metadata file does not exist: /no/such/metadata.json"
            );

            let not_utf8: &[u8] = &[0xff, 0xfe];
            for (model, output_dir, metadata, name) in [
                (not_utf8, output_text, None, "model"),
                (seed, not_utf8, None, "output_dir"),
                (seed, output_text, Some(not_utf8), "metadata"),
            ] {
                let (status, message) = export(model, output_dir, metadata);
                assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT, "{name}");
                assert!(
                    message.starts_with(&format!("{name} is not valid UTF-8")),
                    "{name}: {message}"
                );
            }
            assert!(!output.exists());
        }
    }
}
