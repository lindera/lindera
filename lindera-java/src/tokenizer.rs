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
use lindera_binding::{
    CoreCharacterFilter, CoreError, CoreTokenFilter, CoreTokenizer, CoreTokenizerBuilder,
};
use serde_json::Value;

use crate::error::{NativeError, NativeResult, code};
use crate::handle::{borrow, borrow_mut, free, into_handle};
use crate::mode::mode_arg;
use crate::pack::Packer;
use crate::text::utf8;

/// The arguments of a filter: a JSON object, or nothing for none.
pub(crate) fn filter_args(text: &str) -> Result<Value, CoreError> {
    json_object_arg("args", text)
}

/// An argument that is a JSON object, or nothing for an empty one. `name` is
/// that of the argument, for the errors.
fn json_object_arg(name: &str, text: &str) -> Result<Value, CoreError> {
    if text.is_empty() {
        return Ok(Value::Object(serde_json::Map::new()));
    }
    let value: Value = serde_json::from_str(text)
        .map_err(|err| CoreError::invalid_argument(format!("{name} is not valid JSON: {err}")))?;
    if !value.is_object() {
        return Err(CoreError::invalid_argument(format!(
            "{name} must be a JSON object"
        )));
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

/// `Native.builderNew()`: a builder with the default settings, or those of the
/// file that the environment names.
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

/// `Native.builderFromConfig(byte[])`: a builder from a configuration, as JSON.
pub(crate) fn builder_from_config<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    config: JByteArray<'local>,
) -> NativeResult<jlong> {
    let config = json_object_arg("config", &utf8(env, &config, "config")?)?;
    Ok(into_handle(CoreTokenizerBuilder::from_config(config)?))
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

/// `Native.builderSetDictionaryInstance(long, long)`: a dictionary that is
/// loaded, which the builder shares.
pub(crate) fn builder_set_dictionary_instance<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    dictionary: jlong,
) -> NativeResult<()> {
    // SAFETY: the Java library passes the address of a live dictionary.
    let dictionary = unsafe { borrow::<Dictionary>(dictionary, "dictionary") }?;
    // SAFETY: the Java library holds the lock of the builder.
    unsafe { builder(handle) }?.set_dictionary_instance(dictionary.clone());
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

/// `Native.builderSetUserDictionaryInstance(long, long)`: a user dictionary
/// that is loaded, which the builder copies.
pub(crate) fn builder_set_user_dictionary_instance<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    user_dictionary: jlong,
) -> NativeResult<()> {
    // SAFETY: the Java library passes the address of a live user dictionary.
    let user_dictionary = unsafe { borrow::<UserDictionary>(user_dictionary, "user dictionary") }?;
    // SAFETY: the Java library holds the lock of the builder.
    unsafe { builder(handle) }?.set_user_dictionary_instance(user_dictionary.clone());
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

/// `Native.builderAppendCharacterFilterInstance(long, long)`: a character
/// filter that is an object, of which the builder takes a copy.
pub(crate) fn builder_append_character_filter_instance<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    filter: jlong,
) -> NativeResult<()> {
    // SAFETY: the Java library passes the address of a live filter.
    let filter = unsafe { borrow::<CoreCharacterFilter>(filter, "character filter") }?;
    // SAFETY: the Java library holds the lock of the builder.
    unsafe { builder(handle) }?.append_character_filter_instance(filter.instance());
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

/// `Native.builderAppendTokenFilterInstance(long, long)`: a token filter
/// that is an object, of which the builder takes a copy.
pub(crate) fn builder_append_token_filter_instance<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    filter: jlong,
) -> NativeResult<()> {
    // SAFETY: the Java library passes the address of a live filter.
    let filter = unsafe { borrow::<CoreTokenFilter>(filter, "token filter") }?;
    // SAFETY: the Java library holds the lock of the builder.
    unsafe { builder(handle) }?.append_token_filter_instance(filter.instance());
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
    Ok(env.byte_array_from_slice(&tokens_of(tokenizer, &text)?)?)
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

/// The tokens of a text, packed ([`Packer::tokens`]) while the worker of
/// the tokenizer has them.
///
/// # Arguments
///
/// * `tokenizer` - The tokenizer.
/// * `text` - The text.
///
/// # Returns
///
/// The bytes Java reads.
pub(crate) fn tokens_of(tokenizer: &CoreTokenizer, text: &str) -> NativeResult<Vec<u8>> {
    tokenizer.tokenize_with(text, |tokens| Packer::tokens(text, tokens))?
}

/// The surfaces of the tokens of a text, packed ([`Packer::surfaces`]).
///
/// # Arguments
///
/// * `tokenizer` - The tokenizer.
/// * `text` - The text.
///
/// # Returns
///
/// The bytes Java reads.
pub(crate) fn surfaces_of(tokenizer: &CoreTokenizer, text: &str) -> NativeResult<Vec<u8>> {
    tokenizer.tokenize_with(text, |tokens| Packer::surfaces(text, tokens))?
}

/// The N best tokenizations of a text, packed into one array
/// ([`Packer::nbest`]).
///
/// # Arguments
///
/// * `tokenizer` - The tokenizer.
/// * `text` - The text.
/// * `n`, `unique`, `threshold` - As `CoreTokenizer::tokenize_nbest_with`
///   takes them.
///
/// # Returns
///
/// The bytes Java reads.
pub(crate) fn nbest_of(
    tokenizer: &CoreTokenizer,
    text: &str,
    n: usize,
    unique: bool,
    threshold: Option<i64>,
) -> NativeResult<Vec<u8>> {
    tokenizer.tokenize_nbest_with(text, n, unique, threshold, |results| {
        Packer::nbest(text, results)
    })?
}

/// The tokens of each text of a batch, packed on the thread that tokenized
/// the text ([`Packer::tokens`]): the threads of the batch share the
/// packing too. The arrays of Java are made on the calling thread.
///
/// # Arguments
///
/// * `tokenizer` - The tokenizer.
/// * `texts` - The texts.
/// * `threads` - The most threads, or `None` for as many as the system has.
///
/// # Returns
///
/// The bytes of each text, in the order of the texts, or the failure of
/// the first text that fails.
pub(crate) fn tokens_batch(
    tokenizer: &CoreTokenizer,
    texts: &[&str],
    threads: Option<NonZeroUsize>,
) -> NativeResult<Vec<Vec<u8>>> {
    tokenizer
        .tokenize_batch_with(texts, threads, Packer::tokens)?
        .into_iter()
        .collect()
}

/// The surfaces of each text of a batch, packed on the threads, as
/// [`tokens_batch`] packs the tokens.
///
/// # Arguments
///
/// * `tokenizer` - The tokenizer.
/// * `texts` - The texts.
/// * `threads` - The most threads, or `None` for as many as the system has.
///
/// # Returns
///
/// The bytes of each text, in the order of the texts.
pub(crate) fn surfaces_batch(
    tokenizer: &CoreTokenizer,
    texts: &[&str],
    threads: Option<NonZeroUsize>,
) -> NativeResult<Vec<Vec<u8>>> {
    tokenizer
        .tokenize_batch_with(texts, threads, Packer::surfaces)?
        .into_iter()
        .collect()
}

/// The N best tokenizations of each text of a batch, packed on the
/// threads, as [`tokens_batch`] packs the tokens.
///
/// # Arguments
///
/// * `tokenizer` - The tokenizer.
/// * `texts` - The texts.
/// * `n`, `unique`, `threshold` - As `CoreTokenizer::tokenize_nbest_batch_with`
///   takes them.
/// * `threads` - The most threads, or `None` for as many as the system has.
///
/// # Returns
///
/// The bytes of each text, in the order of the texts.
pub(crate) fn nbest_batch(
    tokenizer: &CoreTokenizer,
    texts: &[&str],
    n: usize,
    unique: bool,
    threshold: Option<i64>,
    threads: Option<NonZeroUsize>,
) -> NativeResult<Vec<Vec<u8>>> {
    tokenizer
        .tokenize_nbest_batch_with(texts, n, unique, threshold, threads, Packer::nbest)?
        .into_iter()
        .collect()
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
    Ok(env.byte_array_from_slice(&surfaces_of(tokenizer, &text)?)?)
}

/// `Native.tokenizerTokenizeNBest(long, byte[], int, boolean, boolean,
/// long)`: the N best tokenizations of a text ([`Packer::nbest`]).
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
    Ok(env.byte_array_from_slice(&nbest_of(tokenizer, &text, n, unique, threshold)?)?)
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
    byte_arrays(env, &tokens_batch(tokenizer, &texts, threads)?)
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
    byte_arrays(env, &surfaces_batch(tokenizer, &texts, threads)?)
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
    byte_arrays(
        env,
        &nbest_batch(tokenizer, &texts, n, unique, threshold, threads)?,
    )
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
            assert_eq!(
                json_object_arg("config", not_an_object)
                    .unwrap_err()
                    .message(),
                "config must be a JSON object"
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

/// The packing of the tokens of lindera against the packing of the views it
/// replaced, and the batches on threads against the calls for one text.
#[cfg(all(test, feature = "embed-ipadic", feature = "dependency"))]
mod with_ipadic {
    use std::num::NonZeroUsize;

    use lindera_binding::{CoreTokenizer, CoreTokenizerBuilder};
    use serde_json::json;

    use super::{nbest_batch, nbest_of, surfaces_batch, surfaces_of, tokens_batch, tokens_of};
    use crate::pack::tests::reference;

    /// The bytes of text a batch needs before it starts a second thread.
    const TWO_THREADS: usize = 2 * 16 * 1024;

    /// IPADIC, with nothing else.
    fn plain() -> CoreTokenizer {
        let mut builder = CoreTokenizerBuilder::new().unwrap();
        builder.set_dictionary("embedded://ipadic");
        builder.build().unwrap()
    }

    /// IPADIC with filters that move the offsets (NFKC, a mapping), join
    /// tokens (positions of more than one), and write dependencies.
    fn pipeline() -> CoreTokenizer {
        let model = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../resources/dependency/test_model_ipadic.bin"
        );
        let mut builder = CoreTokenizerBuilder::new().unwrap();
        builder
            .set_dictionary("embedded://ipadic")
            .append_character_filter("unicode_normalize", &json!({"kind": "nfkc"}))
            .append_character_filter("mapping", &json!({"mapping": {"リンデラ": "Lindera"}}))
            // The dependency filter goes first: it refuses tokens joined.
            .append_token_filter("japanese_dependency", &json!({"model": model}))
            // After the analysis the filter joins tokens of one bunsetsu only.
            // The test model makes a bunsetsu of every noun, so a number and
            // its counter are not joined here; a verb and its auxiliary
            // (歩い / た, 読ん / だ) are of one bunsetsu, and are.
            .append_token_filter(
                "japanese_compound_word",
                &json!({
                    "tags": ["名詞,数", "名詞,接尾,助数詞", "動詞,自立", "助動詞"],
                    "new_tag": "複合語"
                }),
            );
        builder.build().unwrap()
    }

    /// The lines of 坊っちゃん (314 KB), empty ones among them.
    fn bocchan() -> Vec<String> {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../resources/bocchan.txt");
        let lines: Vec<String> = std::fs::read_to_string(path)
            .unwrap()
            .lines()
            .map(str::to_string)
            .collect();
        assert!(lines.concat().len() > 8 * TWO_THREADS);
        assert!(lines.iter().any(String::is_empty));
        lines
    }

    /// Texts whose offsets move inside characters, outside the BMP, with
    /// tokens joined and dependencies, and an empty one.
    const EDGES: [&str; 5] = [
        "😀関西国際空港と𠮷野家",
        "㌔メートルの道を10個の荷物と歩いた。",
        "リンデラは形態素解析器です。",
        "",
        "彼は本を読んだ。本を読んだ。",
    ];

    /// The first texts that make more than `TWO_THREADS` bytes.
    fn enough<'a>(texts: &[&'a str]) -> Vec<&'a str> {
        let mut size = 0;
        let part: Vec<&str> = texts
            .iter()
            .copied()
            .take_while(|text| {
                let before = size;
                size += text.len();
                before <= TWO_THREADS
            })
            .collect();
        assert!(part.concat().len() > TWO_THREADS, "too few texts");
        part
    }

    #[test]
    fn the_tokens_are_packed_as_their_views_were() {
        let lines = bocchan();
        let pipeline = pipeline();
        let views: Vec<_> = EDGES
            .iter()
            .flat_map(|text| pipeline.tokenize(text).unwrap())
            .collect();
        assert!(
            views.iter().any(|view| view.position_length > 1),
            "no token is joined"
        );
        assert!(
            views.iter().any(|view| view.dependency.is_some()),
            "no dependency"
        );
        assert!(views.iter().any(|view| view.is_unknown), "no unknown word");

        let edges_and_lines = EDGES
            .iter()
            .copied()
            .chain(lines.iter().take(200).map(String::as_str));
        let cases: Vec<(CoreTokenizer, Vec<&str>)> = vec![
            (plain(), lines.iter().map(String::as_str).collect()),
            (pipeline, edges_and_lines.collect()),
        ];
        for (tokenizer, texts) in &cases {
            for text in texts {
                assert_eq!(
                    tokens_of(tokenizer, text).unwrap(),
                    reference::tokens(text, &tokenizer.tokenize(text).unwrap()),
                    "{text}"
                );
                assert_eq!(
                    surfaces_of(tokenizer, text).unwrap(),
                    reference::surfaces(text, &tokenizer.tokenize_surfaces(text).unwrap()),
                    "{text}"
                );
            }
            for text in texts.iter().take(300) {
                assert_eq!(
                    nbest_of(tokenizer, text, 3, true, Some(5000)).unwrap(),
                    reference::nbest(
                        text,
                        &tokenizer.tokenize_nbest(text, 3, true, Some(5000)).unwrap()
                    ),
                    "{text}"
                );
            }
        }
    }

    #[test]
    fn a_batch_packs_each_text_as_a_call_for_it() {
        let lines = bocchan();
        let edges: Vec<&str> = EDGES.iter().copied().cycle().take(1200).collect();
        let cases: Vec<(CoreTokenizer, Vec<&str>)> = vec![
            (plain(), lines.iter().map(String::as_str).collect()),
            (pipeline(), enough(&edges)),
        ];
        for (tokenizer, texts) in &cases {
            let tokens: Vec<Vec<u8>> = texts
                .iter()
                .map(|text| tokens_of(tokenizer, text).unwrap())
                .collect();
            let surfaces: Vec<Vec<u8>> = texts
                .iter()
                .map(|text| surfaces_of(tokenizer, text).unwrap())
                .collect();
            let some = enough(texts);
            let nbest: Vec<Vec<u8>> = some
                .iter()
                .map(|text| nbest_of(tokenizer, text, 3, true, Some(5000)).unwrap())
                .collect();
            for threads in [
                None,
                NonZeroUsize::new(1),
                NonZeroUsize::new(2),
                NonZeroUsize::new(8),
            ] {
                assert!(
                    tokens_batch(tokenizer, texts, threads).unwrap() == tokens,
                    "the tokens on {threads:?}"
                );
                assert!(
                    surfaces_batch(tokenizer, texts, threads).unwrap() == surfaces,
                    "the surfaces on {threads:?}"
                );
                assert!(
                    nbest_batch(tokenizer, &some, 3, true, Some(5000), threads).unwrap() == nbest,
                    "the N best on {threads:?}"
                );
            }
        }
    }
}
