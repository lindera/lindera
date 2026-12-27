//! `dev.lindera.CharacterFilter` and `dev.lindera.TokenFilter`: the filters
//! as objects of their own.
//!
//! A filter does not change after it is made: threads apply one at the same
//! time, and the builders take copies of it.

use jni::Env;
use jni::objects::{JByteArray, JClass};
use jni::sys::jlong;
use lindera::dictionary::Dictionary;
use lindera_binding::{CoreCharacterFilter, CoreTokenFilter, OffsetUnit};

use crate::error::NativeResult;
use crate::handle::{borrow, free, into_handle};
use crate::pack::{GivenTokens, Packer};
use crate::text::utf8;
use crate::tokenizer::filter_args;

/// `Native.characterFilterNew(byte[], byte[])`: a character filter, by its
/// name, with its arguments as a JSON object (empty for none).
pub(crate) fn character_filter_new<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    kind: JByteArray<'local>,
    args: JByteArray<'local>,
) -> NativeResult<jlong> {
    let kind = utf8(env, &kind, "kind")?;
    let args = filter_args(&utf8(env, &args, "args")?)?;
    Ok(into_handle(CoreCharacterFilter::new(&kind, &args)?))
}

/// `Native.characterFilterFree(long)`.
pub(crate) fn character_filter_free<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<()> {
    // SAFETY: the Java library frees a filter once, after its calls.
    unsafe { free::<CoreCharacterFilter>(handle) };
    Ok(())
}

/// `Native.characterFilterApply(long, byte[])`: what a character filter
/// makes of a text, packed ([`Packer::filtered_text`]).
pub(crate) fn character_filter_apply<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    text: JByteArray<'local>,
) -> NativeResult<JByteArray<'local>> {
    let text = utf8(env, &text, "text")?;
    // SAFETY: the Java library passes the address of a live filter.
    let filter = unsafe { borrow::<CoreCharacterFilter>(handle, "character filter") }?;
    let filtered = filter.apply(&text)?;
    let corrections = filtered.corrections(&text, OffsetUnit::Utf16);
    let bytes = Packer::filtered_text(filtered.text(), &corrections)?;
    Ok(env.byte_array_from_slice(&bytes)?)
}

/// `Native.tokenFilterNew(byte[], byte[])`: a token filter, by its name,
/// with its arguments as a JSON object (empty for none).
pub(crate) fn token_filter_new<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    kind: JByteArray<'local>,
    args: JByteArray<'local>,
) -> NativeResult<jlong> {
    let kind = utf8(env, &kind, "kind")?;
    let args = filter_args(&utf8(env, &args, "args")?)?;
    Ok(into_handle(CoreTokenFilter::new(&kind, &args)?))
}

/// `Native.tokenFilterFree(long)`.
pub(crate) fn token_filter_free<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<()> {
    // SAFETY: the Java library frees a filter once, after its calls.
    unsafe { free::<CoreTokenFilter>(handle) };
    Ok(())
}

/// `Native.tokenFilterApply(long, byte[], long)`: the tokens a token filter
/// makes of tokens and their dictionary, both packed ([`crate::pack`]).
pub(crate) fn token_filter_apply<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    tokens: JByteArray<'local>,
    dictionary: jlong,
) -> NativeResult<JByteArray<'local>> {
    let given = GivenTokens::read(&env.convert_byte_array(&tokens)?)?;
    // SAFETY: the Java library passes the address of a live filter.
    let filter = unsafe { borrow::<CoreTokenFilter>(handle, "token filter") }?;
    // SAFETY: the Java library passes the address of a live dictionary.
    let dictionary = unsafe { borrow::<Dictionary>(dictionary, "dictionary") }?;
    let bytes =
        filter.apply_utf16(&given.tokens, &given.ranges, dictionary, Packer::filtered)??;
    Ok(env.byte_array_from_slice(&bytes)?)
}
