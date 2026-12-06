//! Objects of the library that Java holds by their address, a `long`.
//!
//! The Java library keeps each address in a `NativeHandle`, which passes it
//! only while the object is alive (between its `acquire` and its `release`)
//! and frees it once. The native methods that take an address are
//! package-private in Java, so the address of an object is passed only to
//! the methods of its type.

use jni::sys::jlong;

use crate::error::{NativeError, NativeResult, code};

/// Moves an object to the heap and gives its address.
pub(crate) fn into_handle<T>(value: T) -> jlong {
    Box::into_raw(Box::new(value)) as jlong
}

/// The object at an address.
///
/// # Safety
///
/// `handle` is 0 or the address [`into_handle`] gave for a `T`, not freed,
/// and no call holds the object mutably meanwhile.
pub(crate) unsafe fn borrow<'a, T>(handle: jlong, what: &str) -> NativeResult<&'a T> {
    if handle == 0 {
        return Err(NativeError::new(
            code::INVALID_ARGUMENT,
            format!("{what} is null"),
        ));
    }
    // SAFETY: by the contract of this function.
    Ok(unsafe { &*(handle as *const T) })
}

/// The object at an address, mutably.
///
/// # Safety
///
/// As [`borrow`], and no other call holds the object meanwhile (the Java
/// library takes a lock around the calls on a mutable object).
pub(crate) unsafe fn borrow_mut<'a, T>(handle: jlong, what: &str) -> NativeResult<&'a mut T> {
    if handle == 0 {
        return Err(NativeError::new(
            code::INVALID_ARGUMENT,
            format!("{what} is null"),
        ));
    }
    // SAFETY: by the contract of this function.
    Ok(unsafe { &mut *(handle as *mut T) })
}

/// Frees the object at an address; 0 does nothing.
///
/// # Safety
///
/// `handle` is 0 or the address [`into_handle`] gave for a `T`, which is
/// freed once, after the last call that uses it.
pub(crate) unsafe fn free<T>(handle: jlong) {
    if handle != 0 {
        // SAFETY: by the contract of this function.
        drop(unsafe { Box::from_raw(handle as *mut T) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_object_is_borrowed_by_its_address_and_freed() {
        let handle = into_handle(String::from("東京"));
        // SAFETY: the handle is of a String, alive until the free below.
        unsafe {
            assert_eq!(borrow::<String>(handle, "text").unwrap(), "東京");
            borrow_mut::<String>(handle, "text").unwrap().push('都');
            assert_eq!(borrow::<String>(handle, "text").unwrap(), "東京都");
            free::<String>(handle);
        }
    }

    #[test]
    fn the_address_0_is_an_invalid_argument() {
        // SAFETY: 0 is never dereferenced.
        let error = unsafe { borrow::<String>(0, "tokenizer") }.unwrap_err();
        assert_eq!(error.to_string(), "tokenizer is null");
        // SAFETY: as above.
        unsafe { free::<String>(0) };
    }
}
