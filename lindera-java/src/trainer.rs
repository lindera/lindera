//! `dev.lindera.Trainer`: training a dictionary from a corpus, and exporting
//! the model as the source files of a dictionary.
//!
//! Java makes a configuration, sets its values one by one (each setter
//! checks its value, with the messages of `lindera-binding`), trains with it
//! and frees it. A library built without the feature `train` registers the
//! same natives: training and exporting fail, as they do in the C API.

use std::path::{Path, PathBuf};

use jni::Env;
use jni::objects::{JByteArray, JClass};
use jni::sys::{jdouble, jint, jlong};
use lindera_binding::CoreTrainerConfig;
use lindera_binding::trainer::{export, train};

use crate::error::{NativeError, NativeResult, code};
use crate::handle::{borrow, borrow_mut, free, into_handle};
use crate::text::utf8;

/// The files of a training, by their number in Java.
const FILES: [&str; 7] = [
    "seed",
    "corpus",
    "char_def",
    "unk_def",
    "feature_def",
    "rewrite_def",
    "output",
];

/// The configuration at an address, mutably.
///
/// # Safety
///
/// `handle` is the address of a live configuration that no other call
/// holds (Java makes, sets and trains with one in one call).
unsafe fn config<'a>(handle: jlong) -> NativeResult<&'a mut CoreTrainerConfig> {
    // SAFETY: by the contract of this function.
    unsafe { borrow_mut::<CoreTrainerConfig>(handle, "configuration") }
}

/// `Native.trainerConfigNew()`: a configuration with the defaults.
pub(crate) fn trainer_config_new<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
) -> NativeResult<jlong> {
    Ok(into_handle(CoreTrainerConfig::new()))
}

/// `Native.trainerConfigFree(long)`.
pub(crate) fn trainer_config_free<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<()> {
    // SAFETY: the Java library frees a configuration once, after its calls.
    unsafe { free::<CoreTrainerConfig>(handle) };
    Ok(())
}

/// `Native.trainerConfigSetFile(long, int, byte[])`: a file of the training,
/// by its number ([`FILES`]).
pub(crate) fn trainer_config_set_file<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    file: jint,
    path: JByteArray<'local>,
) -> NativeResult<()> {
    let what = usize::try_from(file)
        .ok()
        .and_then(|index| FILES.get(index))
        .ok_or_else(|| {
            NativeError::new(
                code::INVALID_ARGUMENT,
                format!("no file {file} of a training"),
            )
        })?;
    let path = utf8(env, &path, what)?;
    // An empty path is a file that is not set, as in the C API.
    let path = (!path.is_empty()).then(|| PathBuf::from(path));
    // SAFETY: the Java library passes the configuration it made.
    let config = unsafe { config(handle) }?;
    match file {
        0 => config.seed = path,
        1 => config.corpus = path,
        2 => config.char_def = path,
        3 => config.unk_def = path,
        4 => config.feature_def = path,
        5 => config.rewrite_def = path,
        _ => config.output = path,
    }
    Ok(())
}

/// `Native.trainerConfigSetNumber(long, int, double)`: the lambda (0), the
/// L1 ratio of the elastic net (1) or the eta (2).
pub(crate) fn trainer_config_set_number<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    field: jint,
    value: jdouble,
) -> NativeResult<()> {
    // SAFETY: the Java library passes the configuration it made.
    let config = unsafe { config(handle) }?;
    match field {
        0 => config.set_lambda(value)?,
        1 => config.set_elastic_net_l1_ratio(value)?,
        2 => config.set_eta(value)?,
        _ => {
            return Err(NativeError::new(
                code::INVALID_ARGUMENT,
                format!("no number {field} of a training"),
            ));
        }
    }
    Ok(())
}

/// `Native.trainerConfigSetMaxIterations(long, long)`.
pub(crate) fn trainer_config_set_max_iterations<'local>(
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
    unsafe { config(handle) }?.set_max_iter(max_iterations)?;
    Ok(())
}

/// `Native.trainerConfigSetMaxThreads(long, int)`: 0 for the default.
pub(crate) fn trainer_config_set_max_threads<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    max_threads: jint,
) -> NativeResult<()> {
    let max_threads = usize::try_from(max_threads).map_err(|_| {
        NativeError::new(
            code::INVALID_ARGUMENT,
            format!("the number of threads is negative: {max_threads}"),
        )
    })?;
    // SAFETY: the Java library passes the configuration it made.
    unsafe { config(handle) }?.set_max_threads((max_threads != 0).then_some(max_threads))?;
    Ok(())
}

/// `Native.trainerConfigSetRegularization(long, byte[])`: `l1`, `l2` or
/// `elasticnet`.
pub(crate) fn trainer_config_set_regularization<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    name: JByteArray<'local>,
) -> NativeResult<()> {
    let name = utf8(env, &name, "regularization")?;
    // SAFETY: the Java library passes the configuration it made.
    unsafe { config(handle) }?.set_regularization(&name)?;
    Ok(())
}

/// `Native.trainerTrain(long)`: trains with a configuration, and writes the
/// model to its output.
pub(crate) fn trainer_train<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<()> {
    // SAFETY: the Java library passes the configuration it made.
    let config = unsafe { borrow::<CoreTrainerConfig>(handle, "configuration") }?;
    train(config)?;
    Ok(())
}

/// `Native.trainerExport(byte[], byte[], byte[])`: exports a model as the
/// source files of a dictionary, with a metadata file (empty for none).
pub(crate) fn trainer_export<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    model: JByteArray<'local>,
    output_dir: JByteArray<'local>,
    metadata: JByteArray<'local>,
) -> NativeResult<()> {
    let model = utf8(env, &model, "model")?;
    let output_dir = utf8(env, &output_dir, "output directory")?;
    let metadata = utf8(env, &metadata, "metadata")?;
    export(
        Path::new(&model),
        Path::new(&output_dir),
        (!metadata.is_empty()).then(|| Path::new(&metadata)),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_files_follow_their_numbers() {
        assert_eq!(FILES[1], "corpus");
        assert_eq!(FILES[6], "output");
    }
}
