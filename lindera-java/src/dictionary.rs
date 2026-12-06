//! `dev.lindera.Dictionary`: a dictionary loaded from a directory or an
//! embedded one.

use jni::Env;
use jni::objects::{JByteArray, JClass, JString};
use jni::sys::jlong;
use lindera::dictionary::{Dictionary, UserDictionary, load_dictionary, load_user_dictionary_for};
use lindera_binding::CoreError;

use crate::error::{NativeError, NativeResult};
use crate::handle::{borrow, free, into_handle};
use crate::text::utf8;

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
