//! The JNI layer of the Java binding of Lindera (`dev.lindera:lindera`).
//!
//! The Java library (`src/main/java/dev/lindera/`) loads this library with
//! `System.load`, and `JNI_OnLoad` registers the native methods of the class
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

mod error;
mod library;
mod test_hooks;
mod text;

use std::ffi::c_void;
use std::panic::{AssertUnwindSafe, catch_unwind};

use jni::objects::JClass;
use jni::sys::{JNI_OK, JNI_VERSION_1_8, JavaVM, jint};
use jni::{Env, EnvUnowned, NativeMethod, jni_sig, jni_str, native_method};

use crate::error::ThrowLinderaException;
use crate::library::{has_feature, registered_count, version};
use crate::test_hooks::{
    test_fail, test_freed_count, test_object_free, test_object_hold, test_object_new, test_panic,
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
];

/// Called by the JVM when `System.load` loads the library: checks the
/// version of the Java library, keeps the class of the exception and
/// registers the native methods.
///
/// A failure leaves an `UnsatisfiedLinkError` pending, which `System.load`
/// throws, and returns the version of JNI all the same: a version the JVM
/// does not take would hide the message behind its own. Nothing unwinds out
/// of this function: a panic here would abort the JVM.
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
        let status = unsafe { ((*(*vm)).v1_2.GetEnv)(vm, &mut env_ptr, JNI_VERSION_1_8) };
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
    JNI_VERSION_1_8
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
