//! The JNI layer of the Java binding of Lindera (`dev.lindera:lindera`).
//!
//! The Java library is `src/main/java/dev/lindera/`, with
//! `src/desktop/java/dev/lindera/` on the desktop and
//! `lindera-android/src/main/java/dev/lindera/` on Android. It loads this
//! library with `System.load` (`System.loadLibrary` on Android), and
//! `JNI_OnLoad` registers the native methods of the class
//! `dev.lindera.Native` from the table of this crate: a method that Java
//! declares and this library does not have fails the load, with its name,
//! rather than its first call. The table is the same in every build: a
//! native method whose feature the library was built without throws a
//! `LinderaException`, as a function of the C API does.
//!
//! Before it registers anything, `JNI_OnLoad` compares the version of this
//! library with the version of the Java library (`dev.lindera.Version`), so
//! that a library of another version fails as such, not as a missing method.
//!
//! The native methods take texts as UTF-8 (`byte[]`), which Java encodes,
//! and give their failures and panics to Java as `LinderaException`.

mod dependency_trainer;
mod dictionary;
mod error;
mod filter;
mod handle;
mod library;
#[cfg(target_os = "android")]
mod logcat;
mod metadata;
mod mode;
mod pack;
mod schema;
mod test_hooks;
mod text;
mod tokenizer;
mod trainer;
#[cfg(test)]
mod unused;

use std::ffi::c_void;
use std::panic::{AssertUnwindSafe, catch_unwind};

use jni::objects::JClass;
use jni::sys::{JNI_OK, JNI_VERSION_1_6, JavaVM, jint};
use jni::{Env, EnvUnowned, NativeMethod, jni_sig, jni_str, native_method};

use crate::dependency_trainer::{
    chunker_config_free, chunker_config_new, chunker_config_set_max_iterations,
    chunker_config_set_number, chunker_config_set_sentences_only, chunker_config_set_text,
    chunker_config_set_threads, chunker_train, parser_config_free, parser_config_new,
    parser_config_set_averaged, parser_config_set_count, parser_config_set_number,
    parser_config_set_seed, parser_config_set_text, parser_train,
};
use crate::dictionary::{
    dictionary_build, dictionary_encoding, dictionary_free, dictionary_load,
    dictionary_load_from_bytes, dictionary_metadata, dictionary_name, user_dictionary_build,
    user_dictionary_build_for, user_dictionary_free, user_dictionary_load,
    user_dictionary_load_bin_from_bytes, user_dictionary_load_for, user_dictionary_load_from_bytes,
    user_dictionary_load_from_bytes_for,
};
use crate::error::ThrowLinderaException;
use crate::filter::{
    character_filter_apply, character_filter_free, character_filter_new, token_filter_apply,
    token_filter_free, token_filter_new,
};
use crate::library::{has_feature, registered_count, version};
use crate::metadata::{
    metadata_free, metadata_int, metadata_load, metadata_new, metadata_schema, metadata_set_int,
    metadata_set_schema, metadata_set_string, metadata_space_penalty_json, metadata_string,
};
use crate::mode::{mode_parse, penalty_default};
use crate::schema::{
    schema_default, schema_field, schema_field_index, schema_field_name, schema_fields,
    schema_free, schema_new, schema_validate_record,
};
use crate::test_hooks::{
    test_fail, test_freed_count, test_object_free, test_object_hold, test_object_new, test_panic,
};
use crate::tokenizer::{
    builder_append_character_filter, builder_append_character_filter_instance,
    builder_append_token_filter, builder_append_token_filter_instance, builder_build, builder_free,
    builder_from_config, builder_from_file, builder_new, builder_reset_break_characters,
    builder_reset_skip_whitespace, builder_set_break_characters, builder_set_dictionary,
    builder_set_dictionary_instance, builder_set_keep_whitespace, builder_set_mode,
    builder_set_skip_whitespace, builder_set_space_penalty, builder_set_user_dictionary,
    builder_set_user_dictionary_instance, tokenizer_clone, tokenizer_free, tokenizer_new,
    tokenizer_tokenize, tokenizer_tokenize_batch, tokenizer_tokenize_nbest,
    tokenizer_tokenize_nbest_batch, tokenizer_tokenize_surfaces, tokenizer_tokenize_surfaces_batch,
};
use crate::trainer::{
    trainer_config_free, trainer_config_new, trainer_config_set_file,
    trainer_config_set_max_iterations, trainer_config_set_max_threads, trainer_config_set_number,
    trainer_config_set_regularization, trainer_export, trainer_train,
};

/// The class whose native methods the table registers.
const NATIVE_CLASS: &str = "dev/lindera/Native";

/// The native methods of `dev.lindera.Native`, in every build.
///
/// `native_method!` of jni 0.22.4 checks once at run time that a static
/// method is registered as static, with `AtomicBool::fetch_update`, which
/// Rust deprecated after that release: the warning is of the expansion of
/// the macro, not of this crate.
#[allow(deprecated)]
pub(crate) const NATIVES: &[NativeMethod] = &[
    native_method! {
        static fn version() -> JString,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn has_feature(name: jbyte[]) -> jboolean,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn registered_count() -> jint,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn test_panic(message: jbyte[]),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn test_fail(code: jint, message: jbyte[]),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn test_object_new() -> jlong,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn test_object_free(handle: jlong),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn test_object_hold(handle: jlong, millis: jint) -> jlong,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn test_freed_count() -> jlong,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn dictionary_load(uri: jbyte[]) -> jlong,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn dictionary_load_from_bytes(names: jbyte[][], contents: jbyte[][]) -> jlong,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn dictionary_free(handle: jlong),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn dictionary_name(handle: jlong) -> JString,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn dictionary_encoding(handle: jlong) -> JString,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn character_filter_new(kind: jbyte[], args: jbyte[]) -> jlong,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn character_filter_free(handle: jlong),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn character_filter_apply(handle: jlong, text: jbyte[]) -> jbyte[],
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn token_filter_new(kind: jbyte[], args: jbyte[]) -> jlong,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn token_filter_free(handle: jlong),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn token_filter_apply(handle: jlong, tokens: jbyte[], dictionary: jlong) -> jbyte[],
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn builder_new() -> jlong,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn builder_from_file(path: jbyte[]) -> jlong,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn builder_from_config(config: jbyte[]) -> jlong,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn builder_free(handle: jlong),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn builder_set_dictionary(handle: jlong, uri: jbyte[]),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn builder_set_dictionary_instance(handle: jlong, dictionary: jlong),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn builder_set_keep_whitespace(handle: jlong, keep: jboolean),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn builder_set_skip_whitespace(handle: jlong, skip: jboolean),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn builder_reset_skip_whitespace(handle: jlong),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn builder_set_break_characters(handle: jlong, characters: jbyte[]),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn builder_reset_break_characters(handle: jlong),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn builder_set_space_penalty(handle: jlong, json: jbyte[]),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn builder_append_character_filter(handle: jlong, kind: jbyte[], args: jbyte[]),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn builder_append_character_filter_instance(handle: jlong, filter: jlong),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn builder_append_token_filter(handle: jlong, kind: jbyte[], args: jbyte[]),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn builder_append_token_filter_instance(handle: jlong, filter: jlong),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn builder_build(handle: jlong) -> jlong,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn tokenizer_clone(handle: jlong) -> jlong,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn tokenizer_free(handle: jlong),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn tokenizer_tokenize(handle: jlong, text: jbyte[]) -> jbyte[],
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn user_dictionary_load_for(uri: jbyte[], dictionary: jlong) -> jlong,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn user_dictionary_free(handle: jlong),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn mode_parse(name: jbyte[]) -> jint[],
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn penalty_default() -> jint[],
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn builder_set_mode(handle: jlong, mode: jint[]),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn builder_set_user_dictionary(handle: jlong, uri: jbyte[]),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn builder_set_user_dictionary_instance(handle: jlong, user_dictionary: jlong),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn tokenizer_new(dictionary: jlong, mode: jint[], user_dictionary: jlong, space_penalty: jbyte[]) -> jlong,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn tokenizer_tokenize_surfaces(handle: jlong, text: jbyte[]) -> jbyte[],
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn tokenizer_tokenize_nbest(handle: jlong, text: jbyte[], n: jint, unique: jboolean, has_threshold: jboolean, threshold: jlong) -> jbyte[],
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn tokenizer_tokenize_batch(handle: jlong, texts: jbyte[], ends: jint[], max_threads: jint) -> jbyte[][],
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn tokenizer_tokenize_surfaces_batch(handle: jlong, texts: jbyte[], ends: jint[], max_threads: jint) -> jbyte[][],
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn tokenizer_tokenize_nbest_batch(handle: jlong, texts: jbyte[], ends: jint[], n: jint, unique: jboolean, has_threshold: jboolean, threshold: jlong, max_threads: jint) -> jbyte[][],
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn user_dictionary_load(uri: jbyte[], metadata: jlong) -> jlong,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn user_dictionary_load_from_bytes_for(csv: jbyte[], dictionary: jlong) -> jlong,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn user_dictionary_load_from_bytes(csv: jbyte[], metadata: jlong) -> jlong,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn user_dictionary_load_bin_from_bytes(bin: jbyte[]) -> jlong,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn dictionary_metadata(handle: jlong) -> jlong,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn dictionary_build(input_dir: jbyte[], output_dir: jbyte[], metadata: jlong, context_id_freq: jbyte[]),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn user_dictionary_build(input_file: jbyte[], output_file: jbyte[], metadata: jlong),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn user_dictionary_build_for(input_file: jbyte[], output_file: jbyte[], dictionary: jlong),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn metadata_new() -> jlong,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn metadata_load(path: jbyte[]) -> jlong,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn metadata_free(handle: jlong),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn metadata_string(handle: jlong, field: jint) -> JString,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn metadata_set_string(handle: jlong, field: jint, value: jbyte[]),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn metadata_int(handle: jlong, field: jint) -> jint,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn metadata_set_int(handle: jlong, field: jint, value: jint),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn metadata_space_penalty_json(handle: jlong) -> JString,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn metadata_schema(handle: jlong, user: jboolean) -> jlong,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn metadata_set_schema(handle: jlong, user: jboolean, schema: jlong),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn schema_new(fields: jbyte[], ends: jint[]) -> jlong,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn schema_default() -> jlong,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn schema_free(handle: jlong),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn schema_fields(handle: jlong, custom: jboolean) -> jbyte[],
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn schema_field_index(handle: jlong, name: jbyte[]) -> jint,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn schema_field_name(handle: jlong, index: jint) -> JString,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn schema_field(handle: jlong, name: jbyte[]) -> jbyte[],
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn schema_validate_record(handle: jlong, record: jbyte[], ends: jint[]),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn trainer_config_new() -> jlong,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn trainer_config_free(handle: jlong),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn trainer_config_set_file(handle: jlong, file: jint, path: jbyte[]),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn trainer_config_set_number(handle: jlong, field: jint, value: jdouble),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn trainer_config_set_max_iterations(handle: jlong, max_iterations: jlong),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn trainer_config_set_max_threads(handle: jlong, max_threads: jint),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn trainer_config_set_regularization(handle: jlong, name: jbyte[]),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn trainer_train(handle: jlong),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn trainer_export(model: jbyte[], output_dir: jbyte[], metadata: jbyte[]),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn chunker_config_new() -> jlong,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn chunker_config_free(handle: jlong),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn chunker_config_set_text(handle: jlong, field: jint, text: jbyte[]),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn chunker_config_set_number(handle: jlong, field: jint, value: jdouble),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn chunker_config_set_max_iterations(handle: jlong, max_iterations: jlong),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn chunker_config_set_threads(handle: jlong, threads: jint),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn chunker_config_set_sentences_only(handle: jlong, sentences_only: jboolean),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn chunker_train(handle: jlong),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn parser_config_new() -> jlong,
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn parser_config_free(handle: jlong),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn parser_config_set_text(handle: jlong, field: jint, text: jbyte[]),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn parser_config_set_number(handle: jlong, field: jint, value: jdouble),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn parser_config_set_count(handle: jlong, field: jint, value: jlong),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn parser_config_set_seed(handle: jlong, seed: jlong),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn parser_config_set_averaged(handle: jlong, averaged: jboolean),
        error_policy = ThrowLinderaException,
    },
    native_method! {
        static fn parser_train(handle: jlong),
        error_policy = ThrowLinderaException,
    },
];

/// Called by the JVM when `System.load` loads the library: checks the
/// version of the Java library, keeps the class of the exception and
/// registers the native methods. On Android it also sends the warnings to
/// logcat.
///
/// A failure leaves an `UnsatisfiedLinkError` pending, which `System.load`
/// throws, and returns the version of JNI all the same: a version the JVM
/// does not take would hide the message behind its own. Nothing unwinds out
/// of this function: a panic here would abort the JVM.
///
/// The version is 1.6, the newest that Android takes; a JVM takes it too.
///
/// # Safety
///
/// Called by the JVM alone, with its `JavaVM`.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn JNI_OnLoad(vm: *mut JavaVM, _reserved: *mut c_void) -> jint {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let mut env_ptr: *mut c_void = std::ptr::null_mut();
        // SAFETY: the JVM passes its JavaVM, whose function table has GetEnv
        // (JNI 1.2 and later); the thread that runs JNI_OnLoad is attached.
        let status = unsafe { ((*(*vm)).v1_2.GetEnv)(vm, &mut env_ptr, JNI_VERSION_1_6) };
        if status != JNI_OK || env_ptr.is_null() {
            return;
        }
        // SAFETY: GetEnv gave the JNIEnv of this thread, valid for the call.
        let mut unowned = unsafe { EnvUnowned::from_raw(env_ptr.cast()) };
        let _ = unowned.with_env(|env| -> jni::errors::Result<()> {
            if let Err(message) = load(env)
                && !env.exception_check()
            {
                env.throw_new(
                    jni_str!("java/lang/UnsatisfiedLinkError"),
                    jni::strings::JNIString::from(message),
                )?;
            }
            Ok(())
        });
    }));
    JNI_VERSION_1_6
}

/// The work of `JNI_OnLoad`, with its failure as a message.
fn load(env: &mut Env<'_>) -> Result<(), String> {
    let expected = java_version(env).map_err(|e| {
        format!("the Java library of Lindera has no dev.lindera.Version, or it cannot be read: {e}")
    })?;
    let actual = env!("CARGO_PKG_VERSION");
    if expected != actual {
        return Err(format!(
            "the native library of Lindera is version {actual}, and the Java library {expected}: \
             they must be the same version"
        ));
    }
    let exception = env
        .find_class(jni_str!("dev/lindera/LinderaException"))
        .and_then(|class| env.new_global_ref(class))
        .map_err(|e| format!("dev.lindera.LinderaException cannot be found: {e}"))?;
    error::set_exception_class(exception);
    #[cfg(target_os = "android")]
    logcat::send_warnings();
    let class = env
        .find_class(jni_str!("dev/lindera/Native"))
        .map_err(|e| format!("{NATIVE_CLASS} cannot be found: {e}"))?;
    register(env, &class)
}

/// Reads `dev.lindera.Version.VERSION`.
fn java_version(env: &mut Env<'_>) -> jni::errors::Result<String> {
    let class = env.find_class(jni_str!("dev/lindera/Version"))?;
    let value = env.get_static_field(&class, jni_str!("VERSION"), jni_sig!(java.lang.String))?;
    let string = env.cast_local::<jni::objects::JString>(value.l()?)?;
    string.try_to_string(env)
}

/// Registers the native methods. The error of JNI for a method Java does not
/// declare has the message of the JVM, which names the method.
fn register(env: &mut Env<'_>, class: &JClass<'_>) -> Result<(), String> {
    // SAFETY: each method of the table was made by native_method!, which
    // checked the function against its signature.
    let result = unsafe { env.register_native_methods(class, NATIVES) };
    result.map_err(|e| {
        // The pending NoSuchMethodError gives way to the message below.
        env.exception_clear();
        format!(
            "{NATIVE_CLASS} lacks a native method this library registers ({e}): \
             the Java library and the native library are not of the same build"
        )
    })
}
