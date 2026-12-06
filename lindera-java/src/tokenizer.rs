//! `dev.lindera.TokenizerBuilder` and `dev.lindera.Tokenizer`.
//!
//! A builder is mutable: the Java library takes a lock around its calls, so
//! no two of them hold it at once. A tokenizer is shared: threads call it at
//! the same time (`CoreTokenizer` is `Sync`), and the Java library keeps
//! copies of it ([`tokenizer_clone`]) so that their calls run in parallel.

use std::num::NonZeroUsize;
use std::path::Path;

use jni::Env;
use jni::objects::{JByteArray, JClass, JIntArray, JObjectArray};
use jni::sys::{jboolean, jint, jlong};
use lindera::dictionary::{Dictionary, UserDictionary};
use lindera_binding::{CoreError, CoreTokenizer, CoreTokenizerBuilder};
use serde_json::Value;

use crate::error::{NativeError, NativeResult, code};
use crate::handle::{borrow, borrow_mut, free, into_handle};
use crate::mode::mode_arg;
use crate::pack::Packer;
use crate::text::utf8;

/// The arguments of a filter: a JSON object, or nothing for none.
fn filter_args(text: &str) -> Result<Value, CoreError> {
    if text.is_empty() {
        return Ok(Value::Object(serde_json::Map::new()));
    }
    let value: Value = serde_json::from_str(text)
        .map_err(|err| CoreError::invalid_argument(format!("args is not valid JSON: {err}")))?;
    if !value.is_object() {
        return Err(CoreError::invalid_argument("args must be a JSON object"));
    }
    Ok(value)
}

/// The space penalty: JSON, or nothing for the default.
fn space_penalty_arg(text: &str) -> Result<Value, CoreError> {
    if text.is_empty() {
        return Ok(Value::Null);
    }
    serde_json::from_str(text).map_err(|err| {
        CoreError::invalid_argument(format!("the space penalty is not valid JSON: {err}"))
    })
}

/// The builder at an address.
///
/// # Safety
///
/// `handle` is the address of a live builder that no other call holds.
unsafe fn builder<'a>(handle: jlong) -> NativeResult<&'a mut CoreTokenizerBuilder> {
    // SAFETY: by the contract of this function.
    unsafe { borrow_mut::<CoreTokenizerBuilder>(handle, "builder") }
}

/// `Native.builderNew()`: a builder with the default settings.
pub(crate) fn builder_new<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
) -> NativeResult<jlong> {
    Ok(into_handle(CoreTokenizerBuilder::new()?))
}

/// `Native.builderFromFile(byte[])`: a builder from a YAML file.
pub(crate) fn builder_from_file<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    path: JByteArray<'local>,
) -> NativeResult<jlong> {
    let path = utf8(env, &path, "path")?;
    Ok(into_handle(CoreTokenizerBuilder::from_file(Path::new(
        &path,
    ))?))
}

/// `Native.builderFree(long)`.
pub(crate) fn builder_free<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<()> {
    // SAFETY: the Java library frees a builder once, after its calls.
    unsafe { free::<CoreTokenizerBuilder>(handle) };
    Ok(())
}

/// `Native.builderSetDictionary(long, byte[])`.
pub(crate) fn builder_set_dictionary<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    uri: JByteArray<'local>,
) -> NativeResult<()> {
    let uri = utf8(env, &uri, "uri")?;
    // SAFETY: the Java library holds the lock of the builder.
    unsafe { builder(handle) }?.set_dictionary(&uri);
    Ok(())
}

/// `Native.builderSetMode(long, int[])`: the mode, as five `int`s
/// ([`crate::mode`]).
pub(crate) fn builder_set_mode<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    mode: JIntArray<'local>,
) -> NativeResult<()> {
    let mode = mode_arg(env, &mode)?;
    // SAFETY: the Java library holds the lock of the builder.
    unsafe { builder(handle) }?.set_mode(&mode);
    Ok(())
}

/// `Native.builderSetUserDictionary(long, byte[])`: a user dictionary, which
/// the tokenizer loads with the metadata of its dictionary.
pub(crate) fn builder_set_user_dictionary<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    uri: JByteArray<'local>,
) -> NativeResult<()> {
    let uri = utf8(env, &uri, "uri")?;
    // SAFETY: the Java library holds the lock of the builder.
    unsafe { builder(handle) }?.set_user_dictionary(&uri);
    Ok(())
}

/// `Native.builderSetKeepWhitespace(long, boolean)`.
pub(crate) fn builder_set_keep_whitespace<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    keep: jboolean,
) -> NativeResult<()> {
    // SAFETY: the Java library holds the lock of the builder.
    unsafe { builder(handle) }?.set_keep_whitespace(keep);
    Ok(())
}

/// `Native.builderSetSkipWhitespace(long, boolean)`.
pub(crate) fn builder_set_skip_whitespace<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    skip: jboolean,
) -> NativeResult<()> {
    // SAFETY: the Java library holds the lock of the builder.
    unsafe { builder(handle) }?.set_skip_whitespace(Some(skip));
    Ok(())
}

/// `Native.builderResetSkipWhitespace(long)`: the default of the dictionary.
pub(crate) fn builder_reset_skip_whitespace<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<()> {
    // SAFETY: the Java library holds the lock of the builder.
    unsafe { builder(handle) }?.set_skip_whitespace(None);
    Ok(())
}

/// `Native.builderSetBreakCharacters(long, byte[])`.
pub(crate) fn builder_set_break_characters<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    characters: JByteArray<'local>,
) -> NativeResult<()> {
    let characters = utf8(env, &characters, "characters")?;
    // SAFETY: the Java library holds the lock of the builder.
    unsafe { builder(handle) }?.set_break_characters(Some(&characters));
    Ok(())
}

/// `Native.builderResetBreakCharacters(long)`: the default of the dictionary.
pub(crate) fn builder_reset_break_characters<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<()> {
    // SAFETY: the Java library holds the lock of the builder.
    unsafe { builder(handle) }?.set_break_characters(None);
    Ok(())
}

/// `Native.builderSetSpacePenalty(long, byte[])`: the space penalty as JSON
/// (`true`, `false`, `null` or the object of its rules).
pub(crate) fn builder_set_space_penalty<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    json: JByteArray<'local>,
) -> NativeResult<()> {
    let value = space_penalty_arg(&utf8(env, &json, "json")?)?;
    // SAFETY: the Java library holds the lock of the builder.
    unsafe { builder(handle) }?.set_space_penalty(&value)?;
    Ok(())
}

/// `Native.builderAppendCharacterFilter(long, byte[], byte[])`.
pub(crate) fn builder_append_character_filter<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    kind: JByteArray<'local>,
    args: JByteArray<'local>,
) -> NativeResult<()> {
    let kind = utf8(env, &kind, "kind")?;
    let args = filter_args(&utf8(env, &args, "args")?)?;
    // SAFETY: the Java library holds the lock of the builder.
    unsafe { builder(handle) }?.append_character_filter(&kind, &args);
    Ok(())
}

/// `Native.builderAppendTokenFilter(long, byte[], byte[])`.
pub(crate) fn builder_append_token_filter<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    kind: JByteArray<'local>,
    args: JByteArray<'local>,
) -> NativeResult<()> {
    let kind = utf8(env, &kind, "kind")?;
    let args = filter_args(&utf8(env, &args, "args")?)?;
    // SAFETY: the Java library holds the lock of the builder.
    unsafe { builder(handle) }?.append_token_filter(&kind, &args);
    Ok(())
}

/// `Native.builderBuild(long)`: a tokenizer, and its address.
pub(crate) fn builder_build<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<jlong> {
    // SAFETY: the Java library holds the lock of the builder.
    let tokenizer = unsafe { builder(handle) }?.build()?;
    Ok(into_handle(tokenizer))
}

/// `Native.tokenizerNew(long, int[], long, byte[])`: a tokenizer of a
/// dictionary, with a mode, a user dictionary (0 for none) and a space
/// penalty as JSON (empty for the default).
pub(crate) fn tokenizer_new<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    dictionary: jlong,
    mode: JIntArray<'local>,
    user_dictionary: jlong,
    space_penalty: JByteArray<'local>,
) -> NativeResult<jlong> {
    let mode = mode_arg(env, &mode)?;
    let space_penalty = space_penalty_arg(&utf8(env, &space_penalty, "space penalty")?)?;
    // SAFETY: the Java library passes the address of a live dictionary.
    let dictionary = unsafe { borrow::<Dictionary>(dictionary, "dictionary") }?;
    let user_dictionary = if user_dictionary == 0 {
        None
    } else {
        // SAFETY: the Java library passes the address of a live user
        // dictionary, or 0.
        Some(unsafe { borrow::<UserDictionary>(user_dictionary, "user dictionary") }?.clone())
    };
    let tokenizer = CoreTokenizer::from_segmenter_with_space_penalty(
        mode,
        dictionary.clone(),
        user_dictionary,
        &space_penalty,
    )?;
    Ok(into_handle(tokenizer))
}

/// `Native.tokenizerClone(long)`: a copy of a tokenizer, which tokenizes
/// as it does, at the same time as it.
pub(crate) fn tokenizer_clone<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<jlong> {
    // SAFETY: the Java library passes the address of a live tokenizer.
    let tokenizer = unsafe { borrow::<CoreTokenizer>(handle, "tokenizer") }?;
    Ok(into_handle(tokenizer.clone()))
}

/// `Native.tokenizerFree(long)`.
pub(crate) fn tokenizer_free<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<()> {
    // SAFETY: the Java library frees a tokenizer once, after its calls.
    unsafe { free::<CoreTokenizer>(handle) };
    Ok(())
}

/// `Native.tokenizerTokenize(long, byte[])`: the tokens of a text, packed
/// ([`Packer`]).
pub(crate) fn tokenizer_tokenize<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    text: JByteArray<'local>,
) -> NativeResult<JByteArray<'local>> {
    let text = utf8(env, &text, "text")?;
    // SAFETY: the Java library passes the address of a live tokenizer.
    let tokenizer = unsafe { borrow::<CoreTokenizer>(handle, "tokenizer") }?;
    let bytes = Packer::tokens(&text, &tokenizer.tokenize(&text)?)?;
    Ok(env.byte_array_from_slice(&bytes)?)
}

/// A `byte[][]` of arrays of bytes.
fn byte_arrays<'local>(
    env: &mut Env<'local>,
    arrays: &[Vec<u8>],
) -> NativeResult<JObjectArray<'local, JByteArray<'local>>> {
    let outer = JObjectArray::<JByteArray>::new(env, arrays.len(), JByteArray::default())?;
    for (index, bytes) in arrays.iter().enumerate() {
        let inner = env.byte_array_from_slice(bytes)?;
        outer.set_element(env, index, &inner)?;
        // A batch makes many arrays: each local reference is let go at once.
        env.delete_local_ref(inner);
    }
    Ok(outer)
}

/// The N best results of a text as one array: the number of results, then
/// each as its length and its bytes ([`Packer::nbest`]), which Java copies
/// into an array each.
fn nbest_array(
    text: &str,
    results: &[(Vec<lindera_binding::TokenView>, i64)],
) -> NativeResult<Vec<u8>> {
    let arrays = Packer::nbest(text, results)?;
    let mut bytes = Vec::with_capacity(4 + arrays.iter().map(|a| 4 + a.len()).sum::<usize>());
    let count = i32::try_from(arrays.len())
        .map_err(|_| NativeError::new(code::RUNTIME, "too many results for Java"))?;
    bytes.extend_from_slice(&count.to_le_bytes());
    for array in &arrays {
        let length = i32::try_from(array.len())
            .map_err(|_| NativeError::new(code::RUNTIME, "a result is too large for Java"))?;
        bytes.extend_from_slice(&length.to_le_bytes());
        bytes.extend_from_slice(array);
    }
    if bytes.len() > i32::MAX as usize {
        return Err(NativeError::new(
            code::RUNTIME,
            "the results are too large for Java",
        ));
    }
    Ok(bytes)
}

/// The texts of a batch: Java passes their UTF-8 in one array, and where
/// each ends.
pub(crate) fn texts_arg(
    env: &Env<'_>,
    texts: &JByteArray<'_>,
    ends: &JIntArray<'_>,
) -> NativeResult<(String, Vec<usize>)> {
    let all = utf8(env, texts, "texts")?;
    if ends.is_null() {
        return Err(NativeError::new(code::INVALID_ARGUMENT, "ends is null"));
    }
    let mut buffer = vec![0i32; ends.len(env)?];
    ends.get_region(env, 0, &mut buffer)?;
    let mut previous = 0;
    let mut bounds = Vec::with_capacity(buffer.len());
    for end in buffer {
        let end = usize::try_from(end).unwrap_or(usize::MAX);
        if end < previous || end > all.len() || !all.is_char_boundary(end) {
            return Err(NativeError::new(
                code::INVALID_ARGUMENT,
                format!("the end {end} of a text is not in the texts"),
            ));
        }
        bounds.push(end);
        previous = end;
    }
    Ok((all, bounds))
}

/// The texts of a batch, as slices of all of them.
pub(crate) fn split<'a>(all: &'a str, ends: &[usize]) -> Vec<&'a str> {
    let mut start = 0;
    ends.iter()
        .map(|&end| {
            let text = &all[start..end];
            start = end;
            text
        })
        .collect()
}

/// The number of threads of a batch: 0 for the default.
fn threads_arg(max_threads: jint) -> NativeResult<Option<NonZeroUsize>> {
    let threads = usize::try_from(max_threads).map_err(|_| {
        NativeError::new(
            code::INVALID_ARGUMENT,
            format!("the number of threads is negative: {max_threads}"),
        )
    })?;
    Ok(NonZeroUsize::new(threads))
}

/// The settings of the N best: the number of results, and the cost
/// threshold if Java gave one.
fn nbest_args(
    n: jint,
    has_threshold: jboolean,
    threshold: jlong,
) -> NativeResult<(usize, Option<i64>)> {
    let n = usize::try_from(n).ok().filter(|&n| n > 0).ok_or_else(|| {
        NativeError::new(
            code::INVALID_ARGUMENT,
            format!("the number of results must be positive: {n}"),
        )
    })?;
    Ok((n, has_threshold.then_some(threshold)))
}

/// `Native.tokenizerTokenizeSurfaces(long, byte[])`: the surfaces of the
/// tokens of a text, packed ([`Packer::surfaces`]).
pub(crate) fn tokenizer_tokenize_surfaces<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    text: JByteArray<'local>,
) -> NativeResult<JByteArray<'local>> {
    let text = utf8(env, &text, "text")?;
    // SAFETY: the Java library passes the address of a live tokenizer.
    let tokenizer = unsafe { borrow::<CoreTokenizer>(handle, "tokenizer") }?;
    let bytes = Packer::surfaces(&text, &tokenizer.tokenize_surfaces(&text)?)?;
    Ok(env.byte_array_from_slice(&bytes)?)
}

/// `Native.tokenizerTokenizeNBest(long, byte[], int, boolean, boolean,
/// long)`: the N best tokenizations of a text ([`nbest_array`]).
#[allow(clippy::too_many_arguments)]
pub(crate) fn tokenizer_tokenize_nbest<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    text: JByteArray<'local>,
    n: jint,
    unique: jboolean,
    has_threshold: jboolean,
    threshold: jlong,
) -> NativeResult<JByteArray<'local>> {
    let text = utf8(env, &text, "text")?;
    let (n, threshold) = nbest_args(n, has_threshold, threshold)?;
    // SAFETY: the Java library passes the address of a live tokenizer.
    let tokenizer = unsafe { borrow::<CoreTokenizer>(handle, "tokenizer") }?;
    let results = tokenizer.tokenize_nbest(&text, n, unique, threshold)?;
    Ok(env.byte_array_from_slice(&nbest_array(&text, &results)?)?)
}

/// `Native.tokenizerTokenizeBatch(long, byte[], int[], int)`: the tokens of
/// each text, an array each.
pub(crate) fn tokenizer_tokenize_batch<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    texts: JByteArray<'local>,
    ends: JIntArray<'local>,
    max_threads: jint,
) -> NativeResult<JObjectArray<'local, JByteArray<'local>>> {
    let (all, ends) = texts_arg(env, &texts, &ends)?;
    let texts = split(&all, &ends);
    let threads = threads_arg(max_threads)?;
    // SAFETY: the Java library passes the address of a live tokenizer.
    let tokenizer = unsafe { borrow::<CoreTokenizer>(handle, "tokenizer") }?;
    let results = tokenizer.tokenize_batch(&texts, threads)?;
    let arrays = texts
        .iter()
        .zip(&results)
        .map(|(text, views)| Packer::tokens(text, views))
        .collect::<NativeResult<Vec<_>>>()?;
    byte_arrays(env, &arrays)
}

/// `Native.tokenizerTokenizeSurfacesBatch(long, byte[], int[], int)`.
pub(crate) fn tokenizer_tokenize_surfaces_batch<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    texts: JByteArray<'local>,
    ends: JIntArray<'local>,
    max_threads: jint,
) -> NativeResult<JObjectArray<'local, JByteArray<'local>>> {
    let (all, ends) = texts_arg(env, &texts, &ends)?;
    let texts = split(&all, &ends);
    let threads = threads_arg(max_threads)?;
    // SAFETY: the Java library passes the address of a live tokenizer.
    let tokenizer = unsafe { borrow::<CoreTokenizer>(handle, "tokenizer") }?;
    let results = tokenizer.tokenize_surfaces_batch(&texts, threads)?;
    let arrays = texts
        .iter()
        .zip(&results)
        .map(|(text, views)| Packer::surfaces(text, views))
        .collect::<NativeResult<Vec<_>>>()?;
    byte_arrays(env, &arrays)
}

/// `Native.tokenizerTokenizeNBestBatch(long, byte[], int[], int, boolean,
/// boolean, long, int)`: the N best of each text, an array each.
#[allow(clippy::too_many_arguments)]
pub(crate) fn tokenizer_tokenize_nbest_batch<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    texts: JByteArray<'local>,
    ends: JIntArray<'local>,
    n: jint,
    unique: jboolean,
    has_threshold: jboolean,
    threshold: jlong,
    max_threads: jint,
) -> NativeResult<JObjectArray<'local, JByteArray<'local>>> {
    let (all, ends) = texts_arg(env, &texts, &ends)?;
    let texts = split(&all, &ends);
    let (n, threshold) = nbest_args(n, has_threshold, threshold)?;
    let threads = threads_arg(max_threads)?;
    // SAFETY: the Java library passes the address of a live tokenizer.
    let tokenizer = unsafe { borrow::<CoreTokenizer>(handle, "tokenizer") }?;
    let results = tokenizer.tokenize_nbest_batch(&texts, n, unique, threshold, threads)?;
    let arrays = texts
        .iter()
        .zip(&results)
        .map(|(text, views)| nbest_array(text, views))
        .collect::<NativeResult<Vec<_>>>()?;
    byte_arrays(env, &arrays)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arguments_of_a_filter_are_an_object_or_nothing() {
        assert_eq!(filter_args("").unwrap(), serde_json::json!({}));
        assert_eq!(
            filter_args(r#"{"kind":"nfkc"}"#).unwrap(),
            serde_json::json!({"kind": "nfkc"})
        );
        assert!(
            filter_args("{")
                .unwrap_err()
                .message()
                .starts_with("args is not valid JSON: ")
        );
        for not_an_object in ["[]", "null", "1", r#""text""#, "true"] {
            assert_eq!(
                filter_args(not_an_object).unwrap_err().message(),
                "args must be a JSON object"
            );
        }
    }

    #[test]
    fn the_space_penalty_is_json_or_nothing() {
        assert_eq!(space_penalty_arg("").unwrap(), Value::Null);
        assert_eq!(space_penalty_arg("true").unwrap(), Value::Bool(true));
        assert!(
            space_penalty_arg("{")
                .unwrap_err()
                .message()
                .starts_with("the space penalty is not valid JSON: ")
        );
    }
}
