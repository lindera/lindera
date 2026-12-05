//! What the tests of the Java library call, with the feature `test-hooks`:
//! a panic, a failure of a given kind, and objects whose frees are counted,
//! with which the tests check the handles of the Java library (a `close`
//! during a call, the `Cleaner`) before there is a tokenizer.
//!
//! The library registers these native methods in every build; without the
//! feature, each throws a `LinderaException` of the kind `RUNTIME`.

use jni::Env;
use jni::objects::{JByteArray, JClass};
use jni::sys::{jint, jlong};

#[cfg(not(feature = "test-hooks"))]
use crate::error::code;
use crate::error::{NativeError, NativeResult};

#[cfg(feature = "test-hooks")]
mod hooks {
    use std::collections::HashSet;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicI64, Ordering};
    use std::time::Duration;

    use crate::error::{NativeError, NativeResult, code};

    /// The objects alive, by their address, and the number freed.
    static LIVE: Mutex<Option<HashSet<i64>>> = Mutex::new(None);
    static FREED: AtomicI64 = AtomicI64::new(0);

    /// The value each object holds.
    const VALUE: i64 = 0x004c_494e_4445_5241;

    fn live() -> std::sync::MutexGuard<'static, Option<HashSet<i64>>> {
        LIVE.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub(super) fn new() -> i64 {
        let address = Box::into_raw(Box::new(VALUE)) as i64;
        live().get_or_insert_with(HashSet::new).insert(address);
        address
    }

    pub(super) fn free(address: i64) -> NativeResult<()> {
        if !live().get_or_insert_with(HashSet::new).remove(&address) {
            return Err(NativeError::new(
                code::RUNTIME,
                "the object is freed twice, or was never made",
            ));
        }
        // SAFETY: the address is that of a Box<i64> of `new`, freed once (the
        // set of live objects had it).
        drop(unsafe { Box::from_raw(address as *mut i64) });
        FREED.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    /// Waits, then reads the object: a free during the wait is a failure.
    pub(super) fn hold(address: i64, millis: i32) -> NativeResult<i64> {
        if !live().get_or_insert_with(HashSet::new).contains(&address) {
            return Err(NativeError::new(
                code::RUNTIME,
                "the object was freed before the call",
            ));
        }
        std::thread::sleep(Duration::from_millis(millis.max(0) as u64));
        if !live().get_or_insert_with(HashSet::new).contains(&address) {
            return Err(NativeError::new(
                code::RUNTIME,
                "the object was freed during the call",
            ));
        }
        // SAFETY: the object is alive: the set has it, and only `free`
        // removes it.
        Ok(unsafe { *(address as *const i64) })
    }

    pub(super) fn freed() -> i64 {
        FREED.load(Ordering::SeqCst)
    }
}

/// The failure of a hook in a library built without `test-hooks`.
#[cfg(not(feature = "test-hooks"))]
fn without_hooks<T>() -> NativeResult<T> {
    Err(NativeError::new(
        code::RUNTIME,
        "the library was built without the feature test-hooks",
    ))
}

/// `Native.testPanic(byte[])`: panics with a formatted message (a `String`
/// payload).
pub(crate) fn test_panic<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    message: JByteArray<'local>,
) -> NativeResult<()> {
    let message = crate::text::utf8(env, &message, "message")?;
    #[cfg(feature = "test-hooks")]
    {
        panic!("{message}");
    }
    #[cfg(not(feature = "test-hooks"))]
    {
        let _ = message;
        without_hooks()
    }
}

/// `Native.testFail(int, byte[])`: fails with a code and a message.
pub(crate) fn test_fail<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    code: jint,
    message: JByteArray<'local>,
) -> NativeResult<()> {
    let message = crate::text::utf8(env, &message, "message")?;
    #[cfg(feature = "test-hooks")]
    {
        Err(NativeError::new(code, message))
    }
    #[cfg(not(feature = "test-hooks"))]
    {
        let _ = (code, message);
        without_hooks()
    }
}

/// `Native.testObjectNew()`.
pub(crate) fn test_object_new<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
) -> NativeResult<jlong> {
    #[cfg(feature = "test-hooks")]
    {
        Ok(hooks::new())
    }
    #[cfg(not(feature = "test-hooks"))]
    {
        without_hooks()
    }
}

/// `Native.testObjectFree(long)`.
pub(crate) fn test_object_free<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<()> {
    #[cfg(feature = "test-hooks")]
    {
        hooks::free(handle)
    }
    #[cfg(not(feature = "test-hooks"))]
    {
        let _ = handle;
        without_hooks()
    }
}

/// `Native.testObjectHold(long, int)`.
pub(crate) fn test_object_hold<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    millis: jint,
) -> NativeResult<jlong> {
    #[cfg(feature = "test-hooks")]
    {
        hooks::hold(handle, millis)
    }
    #[cfg(not(feature = "test-hooks"))]
    {
        let _ = (handle, millis);
        without_hooks()
    }
}

/// `Native.testFreedCount()`.
pub(crate) fn test_freed_count<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
) -> NativeResult<jlong> {
    #[cfg(feature = "test-hooks")]
    {
        Ok(hooks::freed())
    }
    #[cfg(not(feature = "test-hooks"))]
    {
        without_hooks()
    }
}
