//! Small wrappers of Node-API calls for the conversions that make or read
//! JavaScript values directly (`crate::token_objects`, `crate::batch_parts`,
//! `crate::token_arg`, `crate::bytes_arg`).
//!
//! Each turns a failed status into an error. They are `unsafe`: every handle
//! must belong to the environment and the handle scope of the current call.

use std::ptr;

use napi::{check_status, sys};

/// The element of `array` at `index`.
///
/// # Safety
///
/// `env` must be the environment of the current call, and `array` an array
/// handle of it.
pub(crate) unsafe fn element(
    env: sys::napi_env,
    array: sys::napi_value,
    index: u32,
) -> napi::Result<sys::napi_value> {
    let mut value = ptr::null_mut();
    // SAFETY: the caller guarantees both handles; `value` outlives the call.
    check_status!(
        unsafe { sys::napi_get_element(env, array, index, &mut value) },
        "Failed to get an element of an array"
    )?;
    Ok(value)
}

/// Sets the element of `array` at `index`.
///
/// # Safety
///
/// As [`element`], and `value` must be a handle of the current call.
pub(crate) unsafe fn set_element(
    env: sys::napi_env,
    array: sys::napi_value,
    index: u32,
    value: sys::napi_value,
) -> napi::Result<()> {
    // SAFETY: the caller guarantees the three handles.
    check_status!(
        unsafe { sys::napi_set_element(env, array, index, value) },
        "Failed to set an element of an array"
    )
}

/// The length of `array`.
///
/// # Safety
///
/// As [`element`].
pub(crate) unsafe fn length(env: sys::napi_env, array: sys::napi_value) -> napi::Result<u32> {
    let mut len = 0;
    // SAFETY: the caller guarantees both handles; `len` outlives the call.
    check_status!(
        unsafe { sys::napi_get_array_length(env, array, &mut len) },
        "Failed to get the length of an array"
    )?;
    Ok(len)
}

/// The length of `value`, or `None` when it is not an array.
///
/// # Safety
///
/// `env` must be the environment of the current call, and `value` a handle
/// of it.
pub(crate) unsafe fn array_length(
    env: sys::napi_env,
    value: sys::napi_value,
) -> napi::Result<Option<u32>> {
    let mut len = 0;
    // SAFETY: the caller guarantees both handles; `len` outlives the call.
    let status = unsafe { sys::napi_get_array_length(env, value, &mut len) };
    if status == sys::Status::napi_array_expected {
        return Ok(None);
    }
    check_status!(status, "Failed to get the length of an array")?;
    Ok(Some(len))
}

/// The number `value`, or `None` when it is not a number.
///
/// # Safety
///
/// As [`array_length`].
pub(crate) unsafe fn number(
    env: sys::napi_env,
    value: sys::napi_value,
) -> napi::Result<Option<f64>> {
    let mut number = 0.0;
    // SAFETY: the caller guarantees both handles; `number` outlives the call.
    let status = unsafe { sys::napi_get_value_double(env, value, &mut number) };
    if status == sys::Status::napi_number_expected {
        return Ok(None);
    }
    check_status!(status, "Failed to read a number")?;
    Ok(Some(number))
}

/// The property `key` of `object`.
///
/// # Safety
///
/// `env` must be the environment of the current call, and `object` and
/// `key` handles of it.
pub(crate) unsafe fn property(
    env: sys::napi_env,
    object: sys::napi_value,
    key: sys::napi_value,
) -> napi::Result<sys::napi_value> {
    let mut value = ptr::null_mut();
    // SAFETY: the caller guarantees the handles; `value` outlives the call.
    check_status!(
        unsafe { sys::napi_get_property(env, object, key, &mut value) },
        "Failed to get a property of an object"
    )?;
    Ok(value)
}

/// An array with the names of the own enumerable properties of `object`, as
/// strings. Those whose name is a symbol are left out.
///
/// # Safety
///
/// As [`array_length`], and `object` must be an object.
pub(crate) unsafe fn own_names(
    env: sys::napi_env,
    object: sys::napi_value,
) -> napi::Result<sys::napi_value> {
    let mut names = ptr::null_mut();
    // SAFETY: the caller guarantees both handles; `names` outlives the call.
    check_status!(
        unsafe {
            sys::napi_get_all_property_names(
                env,
                object,
                sys::KeyCollectionMode::own_only,
                sys::KeyFilter::enumerable | sys::KeyFilter::skip_symbols,
                sys::KeyConversion::numbers_to_strings,
                &mut names,
            )
        },
        "Failed to get the names of the properties of an object"
    )?;
    Ok(names)
}

/// The buffer that the typed array `array` is a view of.
///
/// # Safety
///
/// As [`array_length`], and `array` must be a typed array.
pub(crate) unsafe fn typed_array_buffer(
    env: sys::napi_env,
    array: sys::napi_value,
) -> napi::Result<sys::napi_value> {
    let mut buffer = ptr::null_mut();
    // SAFETY: the caller guarantees both handles; `buffer` outlives the
    // call, and Node-API leaves out what it is given a null pointer for.
    check_status!(
        unsafe {
            sys::napi_get_typedarray_info(
                env,
                array,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                &mut buffer,
                ptr::null_mut(),
            )
        },
        "Failed to get the buffer of a typed array"
    )?;
    Ok(buffer)
}

/// Whether the bytes of the `ArrayBuffer` `buffer` were transferred away. A
/// `SharedArrayBuffer` never is detached.
///
/// # Safety
///
/// As [`array_length`].
pub(crate) unsafe fn is_detached(
    env: sys::napi_env,
    buffer: sys::napi_value,
) -> napi::Result<bool> {
    let mut detached = false;
    // SAFETY: the caller guarantees both handles; `detached` outlives the
    // call.
    check_status!(
        unsafe { sys::napi_is_detached_arraybuffer(env, buffer, &mut detached) },
        "Failed to check whether an ArrayBuffer is detached"
    )?;
    Ok(detached)
}

/// A new array of `len` empty elements.
///
/// # Safety
///
/// `env` must be the environment of the current call.
pub(crate) unsafe fn array(env: sys::napi_env, len: usize) -> napi::Result<sys::napi_value> {
    let mut value = ptr::null_mut();
    // SAFETY: the caller guarantees `env`; `value` outlives the call.
    check_status!(
        unsafe { sys::napi_create_array_with_length(env, len, &mut value) },
        "Failed to create an array"
    )?;
    Ok(value)
}

/// A new string with the characters of `s`.
///
/// # Safety
///
/// `env` must be the environment of the current call.
pub(crate) unsafe fn string(env: sys::napi_env, s: &str) -> napi::Result<sys::napi_value> {
    let mut value = ptr::null_mut();
    // SAFETY: the caller guarantees `env`; `s` and `value` outlive the call,
    // and the length is that of `s` in bytes.
    check_status!(
        unsafe {
            sys::napi_create_string_utf8(env, s.as_ptr().cast(), s.len() as isize, &mut value)
        },
        "Failed to create a string"
    )?;
    Ok(value)
}

/// Appends the characters of the string `value` to `buffer`, in UTF-8.
///
/// napi-rs asks for the type and the length of a string before it copies
/// one, which is two more calls for each of the many short strings of a
/// token.
///
/// # Arguments
///
/// * `env` - The environment of the current call.
/// * `value` - The value.
/// * `buffer` - Receives the string.
///
/// # Returns
///
/// Whether `value` is a string: `buffer` is as it was when it is not.
///
/// # Safety
///
/// `env` must be the environment of the current call, and `value` a handle
/// of it.
pub(crate) unsafe fn push_string(
    env: sys::napi_env,
    value: sys::napi_value,
    buffer: &mut Vec<u8>,
) -> napi::Result<bool> {
    // The room to try with, and the bytes that a character may leave unused
    // at its end, with the NUL that Node-API writes after a string.
    const ROOM: usize = 128;
    const REST: usize = 4;
    let start = buffer.len();
    let mut room = ROOM;
    loop {
        buffer.reserve(room);
        let mut written = 0;
        // SAFETY: the caller guarantees the handles; `room` bytes after
        // `start` are reserved, and at most as many are written.
        let status = unsafe {
            let end = buffer.as_mut_ptr().add(start);
            sys::napi_get_value_string_utf8(env, value, end.cast(), room, &mut written)
        };
        if status == sys::Status::napi_string_expected {
            return Ok(false);
        }
        check_status!(status, "Failed to read a string")?;
        if written + REST < room {
            // SAFETY: Node-API wrote `written` bytes after `start`.
            unsafe { buffer.set_len(start + written) };
            return Ok(true);
        }
        // The string may go on: ask for its length.
        let mut length = 0;
        check_status!(
            // SAFETY: as above; without a buffer the length is returned.
            unsafe { sys::napi_get_value_string_utf8(env, value, ptr::null_mut(), 0, &mut length) },
            "Failed to get the length of a string"
        )?;
        room = length + REST + 1;
    }
}

/// The number `n`, as napi-rs makes a `u32`.
///
/// # Safety
///
/// `env` must be the environment of the current call.
pub(crate) unsafe fn uint32(env: sys::napi_env, n: u32) -> napi::Result<sys::napi_value> {
    let mut value = ptr::null_mut();
    // SAFETY: the caller guarantees `env`; `value` outlives the call.
    check_status!(
        unsafe { sys::napi_create_uint32(env, n, &mut value) },
        "Failed to create a number"
    )?;
    Ok(value)
}

/// The number `n`, as napi-rs makes an `f64`.
///
/// # Safety
///
/// `env` must be the environment of the current call.
pub(crate) unsafe fn double(env: sys::napi_env, n: f64) -> napi::Result<sys::napi_value> {
    let mut value = ptr::null_mut();
    // SAFETY: the caller guarantees `env`; `value` outlives the call.
    check_status!(
        unsafe { sys::napi_create_double(env, n, &mut value) },
        "Failed to create a number"
    )?;
    Ok(value)
}

/// `null`.
///
/// # Safety
///
/// `env` must be the environment of the current call.
pub(crate) unsafe fn null(env: sys::napi_env) -> napi::Result<sys::napi_value> {
    let mut value = ptr::null_mut();
    // SAFETY: the caller guarantees `env`; `value` outlives the call.
    check_status!(
        unsafe { sys::napi_get_null(env, &mut value) },
        "Failed to get null"
    )?;
    Ok(value)
}

/// The number `n`, as napi-rs makes an `i64`.
///
/// # Safety
///
/// `env` must be the environment of the current call.
pub(crate) unsafe fn int64(env: sys::napi_env, n: i64) -> napi::Result<sys::napi_value> {
    let mut value = ptr::null_mut();
    // SAFETY: the caller guarantees `env`; `value` outlives the call.
    check_status!(
        unsafe { sys::napi_create_int64(env, n, &mut value) },
        "Failed to create a number"
    )?;
    Ok(value)
}

/// The boolean `b`.
///
/// # Safety
///
/// `env` must be the environment of the current call.
pub(crate) unsafe fn boolean(env: sys::napi_env, b: bool) -> napi::Result<sys::napi_value> {
    let mut value = ptr::null_mut();
    // SAFETY: the caller guarantees `env`; `value` outlives the call.
    check_status!(
        unsafe { sys::napi_get_boolean(env, b, &mut value) },
        "Failed to get a boolean"
    )?;
    Ok(value)
}

/// A new plain object with the properties of `names` and `values`, in that
/// order, each writable, enumerable and configurable: the object that
/// napi-rs makes of a `#[napi(object)]` struct.
///
/// # Safety
///
/// `env` must be the environment of the current call, and every name (a
/// string) and value a handle of it.
pub(crate) unsafe fn object<const N: usize>(
    env: sys::napi_env,
    names: &[sys::napi_value; N],
    values: [sys::napi_value; N],
) -> napi::Result<sys::napi_value> {
    let descriptors = std::array::from_fn::<_, N, _>(|i| sys::napi_property_descriptor {
        utf8name: ptr::null(),
        name: names[i],
        method: None,
        getter: None,
        setter: None,
        value: values[i],
        attributes: sys::PropertyAttributes::writable
            | sys::PropertyAttributes::enumerable
            | sys::PropertyAttributes::configurable,
        data: ptr::null_mut(),
    });
    let mut object = ptr::null_mut();
    // SAFETY: the caller guarantees the handles; `object` and the
    // descriptors outlive the calls.
    unsafe {
        check_status!(
            sys::napi_create_object(env, &mut object),
            "Failed to create an object"
        )?;
        check_status!(
            sys::napi_define_properties(env, object, N, descriptors.as_ptr()),
            "Failed to define the properties of an object"
        )?;
    }
    Ok(object)
}

/// A handle scope that closes when it is dropped, also on an error or a
/// panic: Node.js stops when a native call returns with a scope left open.
pub(crate) struct Scope {
    /// The environment of the call.
    env: sys::napi_env,
    /// The scope.
    scope: sys::napi_handle_scope,
}

impl Scope {
    /// Opens a handle scope.
    ///
    /// # Safety
    ///
    /// `env` must be the environment of the current call; the scopes of a
    /// call must be dropped in the reverse order of opening, and no handle
    /// made in one is valid after it is dropped.
    pub(crate) unsafe fn open(env: sys::napi_env) -> napi::Result<Self> {
        // SAFETY: the caller guarantees `env`; `drop` closes the scope.
        let scope = unsafe { open_scope(env)? };
        Ok(Self { env, scope })
    }
}

impl Drop for Scope {
    fn drop(&mut self) {
        // SAFETY: the caller of `open` guarantees that the scope is the
        // innermost one. A failure leaves nothing more to do.
        let _ = unsafe { close_scope(self.env, self.scope) };
    }
}

/// Opens a handle scope.
///
/// # Safety
///
/// `env` must be the environment of the current call; the scope must be
/// closed with [`close_scope`], in the reverse order of opening.
pub(crate) unsafe fn open_scope(env: sys::napi_env) -> napi::Result<sys::napi_handle_scope> {
    let mut scope = ptr::null_mut();
    // SAFETY: the caller guarantees `env`; `scope` outlives the call.
    check_status!(
        unsafe { sys::napi_open_handle_scope(env, &mut scope) },
        "Failed to open a handle scope"
    )?;
    Ok(scope)
}

/// Closes a handle scope that [`open_scope`] opened.
///
/// # Safety
///
/// `scope` must be the innermost open scope of `env`; its handles are not
/// valid after this call.
pub(crate) unsafe fn close_scope(
    env: sys::napi_env,
    scope: sys::napi_handle_scope,
) -> napi::Result<()> {
    // SAFETY: the caller guarantees that `scope` is the innermost scope.
    check_status!(
        unsafe { sys::napi_close_handle_scope(env, scope) },
        "Failed to close a handle scope"
    )
}
