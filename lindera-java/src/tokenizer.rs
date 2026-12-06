//! `dev.lindera.TokenizerBuilder` and `dev.lindera.Tokenizer`.
//!
//! A builder is mutable: the Java library takes a lock around its calls, so
//! no two of them hold it at once. A tokenizer is shared: threads call it at
//! the same time (`CoreTokenizer` is `Sync`), and the Java library keeps
//! copies of it ([`tokenizer_clone`]) so that their calls run in parallel.

use std::path::Path;

use jni::Env;
use jni::objects::{JByteArray, JClass};
use jni::sys::{jboolean, jlong};
use lindera_binding::{CoreError, CoreTokenizer, CoreTokenizerBuilder};
use serde_json::Value;

use crate::error::NativeResult;
use crate::handle::{borrow, borrow_mut, free, into_handle};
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
