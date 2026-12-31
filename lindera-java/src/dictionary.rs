//! `dev.lindera.Dictionary`: a dictionary loaded from a directory or from the
//! contents of its files, or an embedded one.

use jni::Env;
use jni::objects::{JByteArray, JClass, JObjectArray, JString};
use jni::sys::jlong;
use std::path::Path;

use lindera::dictionary::{
    Dictionary, DictionaryBuilder, UserDictionary, load_dictionary, load_dictionary_from_bytes,
    load_user_dictionary, load_user_dictionary_bin_from_bytes, load_user_dictionary_for,
    load_user_dictionary_from_bytes, load_user_dictionary_from_bytes_for,
};
use lindera_binding::CoreError;
use lindera_binding::CoreMetadata;
use lindera_binding::dictionary::{build_dictionary, build_user_dictionary_for};

use crate::error::{NativeError, NativeResult};
use crate::handle::{borrow, free, into_handle};
use crate::metadata::metadata;
use crate::text::{bytes, utf8};

/// A failure to build, with what was built.
fn build_error(what: &str, err: lindera::error::LinderaError) -> NativeError {
    let err = CoreError::from(err);
    NativeError::from(CoreError::new(
        err.kind(),
        format!("Failed to build {what}: {err}"),
    ))
}

/// A failure to load from bytes, with what was loaded.
fn load_from_bytes_error(what: &str, err: lindera::error::LinderaError) -> NativeError {
    let err = CoreError::from(err);
    NativeError::from(CoreError::new(
        err.kind(),
        format!("Failed to load {what} from bytes: {err}"),
    ))
}

/// The files of a dictionary: the name of each, in UTF-8, with a copy of its
/// content, which the dictionary takes without another copy.
fn files_arg<'local>(
    env: &mut Env<'local>,
    names: &JObjectArray<'local, JByteArray<'local>>,
    contents: &JObjectArray<'local, JByteArray<'local>>,
) -> NativeResult<Vec<(String, Vec<u8>)>> {
    let len = names.len(env)?;
    let mut files = Vec::with_capacity(len);
    for index in 0..len {
        let name = names.get_element(env, index)?;
        let content = contents.get_element(env, index)?;
        files.push((
            utf8(env, &name, "the name of a file")?,
            bytes(env, &content, "the content of a file")?,
        ));
        // Java can give many files, which the dictionary ignores: each local
        // reference is let go at once.
        env.delete_local_ref(name);
        env.delete_local_ref(content);
    }
    Ok(files)
}

/// `Native.dictionaryLoad(byte[])`: loads a dictionary, and gives its
/// address.
pub(crate) fn dictionary_load<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    uri: JByteArray<'local>,
) -> NativeResult<jlong> {
    let uri = utf8(env, &uri, "uri")?;
    let dictionary = load_dictionary(&uri).map_err(|err| {
        let err = CoreError::from(err);
        NativeError::from(CoreError::new(
            err.kind(),
            format!("Failed to load dictionary from '{uri}': {err}"),
        ))
    })?;
    Ok(into_handle(dictionary))
}

/// `Native.dictionaryLoadFromBytes(byte[][], byte[][])`: loads a dictionary
/// from the names and the contents of its files, and gives its address.
pub(crate) fn dictionary_load_from_bytes<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    names: JObjectArray<'local, JByteArray<'local>>,
    contents: JObjectArray<'local, JByteArray<'local>>,
) -> NativeResult<jlong> {
    let files = files_arg(env, &names, &contents)?;
    let dictionary = load_dictionary_from_bytes(files)
        .map_err(|err| load_from_bytes_error("dictionary", err))?;
    Ok(into_handle(dictionary))
}

/// `Native.userDictionaryLoadFor(byte[], long)`: loads a user dictionary
/// with the metadata of a dictionary, and gives its address.
pub(crate) fn user_dictionary_load_for<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    uri: JByteArray<'local>,
    dictionary: jlong,
) -> NativeResult<jlong> {
    let uri = utf8(env, &uri, "uri")?;
    // SAFETY: the Java library passes the address of a live dictionary.
    let dictionary = unsafe { borrow::<Dictionary>(dictionary, "dictionary") }?;
    let user_dictionary = load_user_dictionary_for(&uri, dictionary).map_err(|err| {
        let err = CoreError::from(err);
        NativeError::from(CoreError::new(
            err.kind(),
            format!("Failed to load user dictionary from '{uri}': {err}"),
        ))
    })?;
    Ok(into_handle(user_dictionary))
}

/// `Native.userDictionaryLoad(byte[], long)`: loads a user dictionary with a
/// metadata, and gives its address.
pub(crate) fn user_dictionary_load<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    uri: JByteArray<'local>,
    metadata_handle: jlong,
) -> NativeResult<jlong> {
    let uri = utf8(env, &uri, "uri")?;
    // SAFETY: the Java library passes the address of a live metadata.
    let metadata = unsafe { metadata(metadata_handle) }?.clone().into();
    let user_dictionary = load_user_dictionary(&uri, &metadata).map_err(|err| {
        let err = CoreError::from(err);
        NativeError::from(CoreError::new(
            err.kind(),
            format!("Failed to load user dictionary from '{uri}': {err}"),
        ))
    })?;
    Ok(into_handle(user_dictionary))
}

/// `Native.userDictionaryLoadFromBytesFor(byte[], long)`: loads a user
/// dictionary from the content of a CSV file for a dictionary, whose
/// connection matrix its context ids must fit, and gives its address.
pub(crate) fn user_dictionary_load_from_bytes_for<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    csv: JByteArray<'local>,
    dictionary: jlong,
) -> NativeResult<jlong> {
    let csv = bytes(env, &csv, "csv")?;
    // SAFETY: the Java library passes the address of a live dictionary.
    let dictionary = unsafe { borrow::<Dictionary>(dictionary, "dictionary") }?;
    let user_dictionary = load_user_dictionary_from_bytes_for(&csv, dictionary)
        .map_err(|err| load_from_bytes_error("user dictionary", err))?;
    Ok(into_handle(user_dictionary))
}

/// `Native.userDictionaryLoadFromBytes(byte[], long)`: loads a user
/// dictionary from the content of a CSV file with a metadata, and gives its
/// address.
pub(crate) fn user_dictionary_load_from_bytes<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    csv: JByteArray<'local>,
    metadata_handle: jlong,
) -> NativeResult<jlong> {
    let csv = bytes(env, &csv, "csv")?;
    // SAFETY: the Java library passes the address of a live metadata.
    let metadata = unsafe { metadata(metadata_handle) }?.clone().into();
    let user_dictionary = load_user_dictionary_from_bytes(&csv, &metadata)
        .map_err(|err| load_from_bytes_error("user dictionary", err))?;
    Ok(into_handle(user_dictionary))
}

/// `Native.userDictionaryLoadBinFromBytes(byte[])`: loads a user dictionary
/// from the content of a `.bin` file, and gives its address.
pub(crate) fn user_dictionary_load_bin_from_bytes<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    bin: JByteArray<'local>,
) -> NativeResult<jlong> {
    let bin = bytes(env, &bin, "bin")?;
    let user_dictionary = load_user_dictionary_bin_from_bytes(&bin)
        .map_err(|err| load_from_bytes_error("user dictionary", err))?;
    Ok(into_handle(user_dictionary))
}

/// `Native.dictionaryMetadata(long)`: a copy of the metadata of a
/// dictionary.
pub(crate) fn dictionary_metadata<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<jlong> {
    // SAFETY: the Java library passes the address of a live dictionary.
    let dictionary = unsafe { borrow::<Dictionary>(handle, "dictionary") }?;
    Ok(into_handle(CoreMetadata::from(
        (*dictionary.metadata).clone(),
    )))
}

/// `Native.dictionaryBuild(byte[], byte[], long, byte[])`: builds a
/// dictionary from its source files, with a metadata and a file of the
/// frequencies of the context ids (empty for none).
pub(crate) fn dictionary_build<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    input_dir: JByteArray<'local>,
    output_dir: JByteArray<'local>,
    metadata_handle: jlong,
    context_id_freq: JByteArray<'local>,
) -> NativeResult<()> {
    let input_dir = utf8(env, &input_dir, "input directory")?;
    let output_dir = utf8(env, &output_dir, "output directory")?;
    let context_id_freq = utf8(env, &context_id_freq, "context id frequencies")?;
    // SAFETY: the Java library passes the address of a live metadata.
    let metadata = unsafe { metadata(metadata_handle) }?.clone().into();
    build_dictionary(
        Path::new(&input_dir),
        Path::new(&output_dir),
        metadata,
        (!context_id_freq.is_empty()).then(|| Path::new(&context_id_freq)),
    )
    .map_err(|err| build_error("dictionary", err))
}

/// `Native.userDictionaryBuild(byte[], byte[], long)`: builds a user
/// dictionary from a CSV file, with a metadata.
pub(crate) fn user_dictionary_build<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    input_file: JByteArray<'local>,
    output_file: JByteArray<'local>,
    metadata_handle: jlong,
) -> NativeResult<()> {
    let input_file = utf8(env, &input_file, "input file")?;
    let output_file = utf8(env, &output_file, "output file")?;
    // SAFETY: the Java library passes the address of a live metadata.
    let metadata = unsafe { metadata(metadata_handle) }?.clone().into();
    DictionaryBuilder::new(metadata)
        .build_user_dictionary(Path::new(&input_file), Path::new(&output_file))
        .map_err(|err| build_error("user dictionary", err))
}

/// `Native.userDictionaryBuildFor(byte[], byte[], long)`: builds a user
/// dictionary from a CSV file, for a dictionary, whose connection matrix
/// its context ids must fit.
pub(crate) fn user_dictionary_build_for<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    input_file: JByteArray<'local>,
    output_file: JByteArray<'local>,
    dictionary: jlong,
) -> NativeResult<()> {
    let input_file = utf8(env, &input_file, "input file")?;
    let output_file = utf8(env, &output_file, "output file")?;
    // SAFETY: the Java library passes the address of a live dictionary.
    let dictionary = unsafe { borrow::<Dictionary>(dictionary, "dictionary") }?;
    build_user_dictionary_for(Path::new(&input_file), Path::new(&output_file), dictionary)
        .map_err(|err| build_error("user dictionary", err))
}

/// `Native.userDictionaryFree(long)`.
pub(crate) fn user_dictionary_free<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<()> {
    // SAFETY: the Java library frees a user dictionary once, after its calls.
    unsafe { free::<UserDictionary>(handle) };
    Ok(())
}

/// `Native.dictionaryFree(long)`.
pub(crate) fn dictionary_free<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<()> {
    // SAFETY: the Java library frees a dictionary once, after its calls.
    unsafe { free::<Dictionary>(handle) };
    Ok(())
}

/// `Native.dictionaryName(long)`: the name of the metadata.
pub(crate) fn dictionary_name<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<JString<'local>> {
    // SAFETY: the Java library passes the address of a live dictionary.
    let dictionary = unsafe { borrow::<Dictionary>(handle, "dictionary") }?;
    Ok(env.new_string(&dictionary.metadata.name)?)
}

/// `Native.dictionaryEncoding(long)`: the encoding of the metadata.
pub(crate) fn dictionary_encoding<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<JString<'local>> {
    // SAFETY: the Java library passes the address of a live dictionary.
    let dictionary = unsafe { borrow::<Dictionary>(handle, "dictionary") }?;
    Ok(env.new_string(&dictionary.metadata.encoding)?)
}
