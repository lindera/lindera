//! The mode of a tokenizer, and the penalty of decompose mode.

use std::ffi::c_char;

use lindera::mode::{Mode, Penalty};
use lindera_binding::{CoreError, CoreResult, parse_mode};

use crate::error::{LinderaError, LinderaStatus};
use crate::string::text_arg;

/// The penalty of decompose mode: what a long word costs, which makes the
/// tokenizer prefer the shorter words it is made of. `lindera_penalty_new`
/// makes one with the default values and `lindera_penalty_free` frees it.
///
/// A word of more characters than a threshold costs the penalty for each
/// character over it. Words of kanji alone have their own threshold and
/// penalty.
pub struct LinderaPenalty {
    /// The penalty of lindera.
    inner: Penalty,
}

/// The mode of a tokenizer: normal, or decompose with its penalty.
/// `lindera_mode_normal`, `lindera_mode_decompose` and
/// `lindera_mode_from_str` make one and `lindera_mode_free` frees it.
pub struct LinderaMode {
    /// The mode of lindera.
    inner: Mode,
}

impl LinderaMode {
    /// The mode of lindera this handle holds.
    pub(crate) fn inner(&self) -> &Mode {
        &self.inner
    }
}

/// Borrows the penalty behind a pointer, to change it.
///
/// # Arguments
///
/// * `penalty` - The pointer a caller passed.
///
/// # Returns
///
/// The penalty, or an invalid-argument error for null.
///
/// # Safety
///
/// `penalty` is null or a penalty that was not freed, which no other call
/// uses while the result is.
unsafe fn penalty_mut<'a>(penalty: *mut LinderaPenalty) -> CoreResult<&'a mut LinderaPenalty> {
    // SAFETY: by the contract of this function.
    unsafe { penalty.as_mut() }.ok_or_else(|| CoreError::invalid_argument("penalty is null"))
}

/// The name of a mode, as text that ends with a NUL.
///
/// # Arguments
///
/// * `mode` - The mode.
///
/// # Returns
///
/// `"normal\0"` or `"decompose\0"`.
fn mode_name(mode: &Mode) -> &'static str {
    match mode {
        Mode::Normal => "normal\0",
        Mode::Decompose(_) => "decompose\0",
    }
}

/// Makes a penalty with the default values: a threshold of 2 characters and
/// a penalty of 3000 for words of kanji alone, a threshold of 7 characters
/// and a penalty of 1700 for the other words. Null when the library panics.
#[unsafe(no_mangle)]
pub extern "C" fn lindera_penalty_new() -> *mut LinderaPenalty {
    guard_or!(std::ptr::null_mut(), {
        Box::into_raw(Box::new(LinderaPenalty {
            inner: Penalty::default(),
        }))
    })
}

/// Frees a penalty. Null does nothing. A mode that was made from the penalty
/// has a copy of it.
///
/// # Safety
///
/// `penalty` is null or a penalty a function of this library gave, which was
/// not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_penalty_free(penalty: *mut LinderaPenalty) {
    guard_or!((), {
        if !penalty.is_null() {
            // SAFETY: by the contract of this function, `penalty` came from
            // `Box::into_raw` and was not freed.
            drop(unsafe { Box::from_raw(penalty) });
        }
    })
}

/// The number of characters over which a word of kanji alone is penalized.
/// 0 for null.
///
/// # Safety
///
/// `penalty` is null or a penalty that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_penalty_kanji_penalty_length_threshold(
    penalty: *const LinderaPenalty,
) -> usize {
    guard_or!(0, {
        // SAFETY: by the contract of this function.
        unsafe { penalty.as_ref() }
            .map_or(0, |penalty| penalty.inner.kanji_penalty_length_threshold)
    })
}

/// The cost of each character of a word of kanji alone over its threshold.
/// 0 for null.
///
/// # Safety
///
/// `penalty` is null or a penalty that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_penalty_kanji_penalty_length_penalty(
    penalty: *const LinderaPenalty,
) -> i32 {
    guard_or!(0, {
        // SAFETY: by the contract of this function.
        unsafe { penalty.as_ref() }.map_or(0, |penalty| penalty.inner.kanji_penalty_length_penalty)
    })
}

/// The number of characters over which a word that is not of kanji alone is
/// penalized. 0 for null.
///
/// # Safety
///
/// `penalty` is null or a penalty that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_penalty_other_penalty_length_threshold(
    penalty: *const LinderaPenalty,
) -> usize {
    guard_or!(0, {
        // SAFETY: by the contract of this function.
        unsafe { penalty.as_ref() }
            .map_or(0, |penalty| penalty.inner.other_penalty_length_threshold)
    })
}

/// The cost of each character of a word that is not of kanji alone over its
/// threshold. 0 for null.
///
/// # Safety
///
/// `penalty` is null or a penalty that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_penalty_other_penalty_length_penalty(
    penalty: *const LinderaPenalty,
) -> i32 {
    guard_or!(0, {
        // SAFETY: by the contract of this function.
        unsafe { penalty.as_ref() }.map_or(0, |penalty| penalty.inner.other_penalty_length_penalty)
    })
}

/// Sets the number of characters over which a word of kanji alone is
/// penalized.
///
/// # Safety
///
/// `penalty` is null or a penalty that was not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_penalty_set_kanji_penalty_length_threshold(
    penalty: *mut LinderaPenalty,
    threshold: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { penalty_mut(penalty) }?
            .inner
            .kanji_penalty_length_threshold = threshold;
        Ok(())
    })
}

/// Sets the cost of each character of a word of kanji alone over its
/// threshold.
///
/// # Safety
///
/// `penalty` is null or a penalty that was not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_penalty_set_kanji_penalty_length_penalty(
    penalty: *mut LinderaPenalty,
    cost: i32,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { penalty_mut(penalty) }?
            .inner
            .kanji_penalty_length_penalty = cost;
        Ok(())
    })
}

/// Sets the number of characters over which a word that is not of kanji
/// alone is penalized.
///
/// # Safety
///
/// `penalty` is null or a penalty that was not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_penalty_set_other_penalty_length_threshold(
    penalty: *mut LinderaPenalty,
    threshold: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { penalty_mut(penalty) }?
            .inner
            .other_penalty_length_threshold = threshold;
        Ok(())
    })
}

/// Sets the cost of each character of a word that is not of kanji alone
/// over its threshold.
///
/// # Safety
///
/// `penalty` is null or a penalty that was not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_penalty_set_other_penalty_length_penalty(
    penalty: *mut LinderaPenalty,
    cost: i32,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { penalty_mut(penalty) }?
            .inner
            .other_penalty_length_penalty = cost;
        Ok(())
    })
}

/// Makes the normal mode. Null when the library panics.
#[unsafe(no_mangle)]
pub extern "C" fn lindera_mode_normal() -> *mut LinderaMode {
    guard_or!(std::ptr::null_mut(), {
        Box::into_raw(Box::new(LinderaMode {
            inner: Mode::Normal,
        }))
    })
}

/// Makes the decompose mode with a penalty, of which it takes a copy; null
/// is the default penalty. Null when the library panics.
///
/// # Safety
///
/// `penalty` is null or a penalty that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_mode_decompose(
    penalty: *const LinderaPenalty,
) -> *mut LinderaMode {
    guard_or!(std::ptr::null_mut(), {
        // SAFETY: by the contract of this function.
        let penalty = unsafe { penalty.as_ref() }
            .map_or_else(Penalty::default, |penalty| penalty.inner.clone());
        Box::into_raw(Box::new(LinderaMode {
            inner: Mode::Decompose(penalty),
        }))
    })
}

/// Makes the mode a name stands for, and stores it in `out`: `"normal"`, or
/// `"decompose"` with the default penalty. `name` is `name_len` bytes of
/// UTF-8. Another name is `LINDERA_STATUS_INVALID_ARGUMENT`.
///
/// # Safety
///
/// `name` is null with a `name_len` of 0, or points to `name_len` readable
/// bytes. `out` and `error` are null or pointers the function may write a
/// pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_mode_from_str(
    name: *const u8,
    name_len: usize,
    out: *mut *mut LinderaMode,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        if out.is_null() {
            return Err(CoreError::invalid_argument("out is null"));
        }
        // SAFETY: by the contract of this function.
        let name = unsafe { text_arg("name", name, name_len) }?;
        let mode = LinderaMode {
            inner: parse_mode(name)?,
        };
        // SAFETY: `out` is not null and, by the contract of this function,
        // may be written through.
        unsafe { *out = Box::into_raw(Box::new(mode)) };
        Ok(())
    })
}

/// Frees a mode. Null does nothing. A builder or a tokenizer that was given
/// the mode has a copy of it.
///
/// # Safety
///
/// `mode` is null or a mode a function of this library gave, which was not
/// freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_mode_free(mode: *mut LinderaMode) {
    guard_or!((), {
        if !mode.is_null() {
            // SAFETY: by the contract of this function, `mode` came from
            // `Box::into_raw` and was not freed.
            drop(unsafe { Box::from_raw(mode) });
        }
    })
}

/// The name of a mode: `"normal"` or `"decompose"`. The text ends with a NUL
/// and is static. Null for null.
///
/// # Safety
///
/// `mode` is null or a mode that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_mode_name(mode: *const LinderaMode) -> *const c_char {
    guard_or!(std::ptr::null(), {
        // SAFETY: by the contract of this function.
        match unsafe { mode.as_ref() } {
            Some(mode) => mode_name(&mode.inner).as_ptr().cast(),
            None => std::ptr::null(),
        }
    })
}

/// A copy of the penalty of a decompose mode, which the caller frees with
/// `lindera_penalty_free`. Null for the normal mode and for null.
///
/// # Safety
///
/// `mode` is null or a mode that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_mode_penalty(mode: *const LinderaMode) -> *mut LinderaPenalty {
    guard_or!(std::ptr::null_mut(), {
        // SAFETY: by the contract of this function.
        match unsafe { mode.as_ref() }.map(|mode| &mode.inner) {
            Some(Mode::Decompose(penalty)) => Box::into_raw(Box::new(LinderaPenalty {
                inner: penalty.clone(),
            })),
            Some(Mode::Normal) | None => std::ptr::null_mut(),
        }
    })
}

/// Tells whether a mode is the normal mode. `false` for null.
///
/// # Safety
///
/// `mode` is null or a mode that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_mode_is_normal(mode: *const LinderaMode) -> bool {
    guard_or!(false, {
        // SAFETY: by the contract of this function.
        matches!(
            unsafe { mode.as_ref() }.map(|mode| &mode.inner),
            Some(Mode::Normal)
        )
    })
}

/// Tells whether a mode is the decompose mode. `false` for null.
///
/// # Safety
///
/// `mode` is null or a mode that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_mode_is_decompose(mode: *const LinderaMode) -> bool {
    guard_or!(false, {
        // SAFETY: by the contract of this function.
        matches!(
            unsafe { mode.as_ref() }.map(|mode| &mode.inner),
            Some(Mode::Decompose(_))
        )
    })
}

/// Tells whether two modes are the same: both normal, or both decompose
/// with the same penalty. `false` when either is null.
///
/// # Safety
///
/// `a` and `b` are null or modes that were not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_mode_equals(a: *const LinderaMode, b: *const LinderaMode) -> bool {
    guard_or!(false, {
        // SAFETY: by the contract of this function.
        match unsafe { (a.as_ref(), b.as_ref()) } {
            (Some(a), Some(b)) => a.inner == b.inner,
            _ => false,
        }
    })
}

#[cfg(test)]
mod tests {
    use std::ffi::CStr;

    use super::*;
    use crate::error::{
        LINDERA_STATUS_INVALID_ARGUMENT, LINDERA_STATUS_OK, lindera_error_free,
        lindera_error_message,
    };

    /// The four values of a penalty, in the order of its fields.
    fn values(penalty: *const LinderaPenalty) -> (usize, i32, usize, i32) {
        // SAFETY: `penalty` is null or a live penalty.
        unsafe {
            (
                lindera_penalty_kanji_penalty_length_threshold(penalty),
                lindera_penalty_kanji_penalty_length_penalty(penalty),
                lindera_penalty_other_penalty_length_threshold(penalty),
                lindera_penalty_other_penalty_length_penalty(penalty),
            )
        }
    }

    /// The name of a mode.
    fn name(mode: *const LinderaMode) -> &'static str {
        // SAFETY: `mode` is a live mode, and the text is static.
        unsafe { CStr::from_ptr(lindera_mode_name(mode)) }
            .to_str()
            .unwrap()
    }

    /// Makes the mode of a name; the status and the mode (null on a
    /// failure).
    fn from_str(text: &[u8]) -> (LinderaStatus, *mut LinderaMode) {
        let mut mode = std::ptr::null_mut();
        // SAFETY: the pointer and the length are those of `text`.
        let status = unsafe {
            lindera_mode_from_str(text.as_ptr(), text.len(), &mut mode, std::ptr::null_mut())
        };
        (status, mode)
    }

    #[test]
    fn a_new_penalty_has_the_default_values() {
        let penalty = lindera_penalty_new();
        assert!(!penalty.is_null());
        assert_eq!(values(penalty), (2, 3000, 7, 1700));
        // The values of lindera, so that a change of its defaults shows.
        let default = Penalty::default();
        assert_eq!(
            values(penalty),
            (
                default.kanji_penalty_length_threshold,
                default.kanji_penalty_length_penalty,
                default.other_penalty_length_threshold,
                default.other_penalty_length_penalty,
            )
        );
        // SAFETY: the penalty is live and freed once; null is allowed.
        unsafe {
            lindera_penalty_free(penalty);
            lindera_penalty_free(std::ptr::null_mut());
        }
    }

    #[test]
    fn each_setter_sets_its_own_value() {
        let penalty = lindera_penalty_new();
        let null = std::ptr::null_mut();
        // SAFETY: the penalty is live and freed once.
        unsafe {
            assert_eq!(
                lindera_penalty_set_kanji_penalty_length_threshold(penalty, 11, null),
                LINDERA_STATUS_OK
            );
            assert_eq!(values(penalty), (11, 3000, 7, 1700));
            assert_eq!(
                lindera_penalty_set_kanji_penalty_length_penalty(penalty, -22, null),
                LINDERA_STATUS_OK
            );
            assert_eq!(values(penalty), (11, -22, 7, 1700));
            assert_eq!(
                lindera_penalty_set_other_penalty_length_threshold(penalty, 33, null),
                LINDERA_STATUS_OK
            );
            assert_eq!(values(penalty), (11, -22, 33, 1700));
            assert_eq!(
                lindera_penalty_set_other_penalty_length_penalty(penalty, i32::MAX, null),
                LINDERA_STATUS_OK
            );
            assert_eq!(values(penalty), (11, -22, 33, i32::MAX));
            lindera_penalty_free(penalty);
        }
    }

    #[test]
    fn null_is_no_penalty() {
        assert_eq!(values(std::ptr::null()), (0, 0, 0, 0));
        let null = std::ptr::null_mut::<LinderaPenalty>();
        let mut errors = [std::ptr::null_mut::<LinderaError>(); 4];
        // SAFETY: the penalty is null, which every setter refuses.
        let statuses = unsafe {
            [
                lindera_penalty_set_kanji_penalty_length_threshold(null, 1, &mut errors[0]),
                lindera_penalty_set_kanji_penalty_length_penalty(null, 1, &mut errors[1]),
                lindera_penalty_set_other_penalty_length_threshold(null, 1, &mut errors[2]),
                lindera_penalty_set_other_penalty_length_penalty(null, 1, &mut errors[3]),
            ]
        };
        assert_eq!(statuses, [LINDERA_STATUS_INVALID_ARGUMENT; 4]);
        for error in errors {
            // SAFETY: each error is live and freed once.
            unsafe {
                let message = lindera_error_message(error);
                assert_eq!(
                    std::slice::from_raw_parts(message.ptr, message.len),
                    b"penalty is null"
                );
                lindera_error_free(error);
            }
        }
    }

    #[test]
    fn the_modes_are_made_and_told_apart() {
        let normal = lindera_mode_normal();
        // SAFETY: null is the default penalty.
        let decompose = unsafe { lindera_mode_decompose(std::ptr::null()) };
        assert!(!normal.is_null() && !decompose.is_null());
        assert_eq!(name(normal), "normal");
        assert_eq!(name(decompose), "decompose");
        // The names are those lindera gives.
        assert_eq!(Mode::Normal.as_str(), "normal");
        assert_eq!(Mode::Decompose(Penalty::default()).as_str(), "decompose");

        // SAFETY: the modes are live, and each object is freed once.
        unsafe {
            assert!(lindera_mode_is_normal(normal));
            assert!(!lindera_mode_is_decompose(normal));
            assert!(!lindera_mode_is_normal(decompose));
            assert!(lindera_mode_is_decompose(decompose));

            // The normal mode has no penalty, and the decompose mode a copy
            // of the default one.
            assert!(lindera_mode_penalty(normal).is_null());
            let penalty = lindera_mode_penalty(decompose);
            assert_eq!(values(penalty), (2, 3000, 7, 1700));
            lindera_penalty_free(penalty);

            lindera_mode_free(normal);
            lindera_mode_free(decompose);
            lindera_mode_free(std::ptr::null_mut());
        }
    }

    #[test]
    fn a_decompose_mode_copies_its_penalty() {
        let penalty = lindera_penalty_new();
        // SAFETY: the objects are live, and each is freed once.
        unsafe {
            lindera_penalty_set_kanji_penalty_length_penalty(penalty, 5000, std::ptr::null_mut());
            let mode = lindera_mode_decompose(penalty);
            // The mode keeps its values when the penalty changes, and when
            // it is freed.
            lindera_penalty_set_kanji_penalty_length_penalty(penalty, 1, std::ptr::null_mut());
            lindera_penalty_free(penalty);
            let copy = lindera_mode_penalty(mode);
            assert_eq!(values(copy), (2, 5000, 7, 1700));

            // A change of the copy does not reach the mode either.
            lindera_penalty_set_other_penalty_length_threshold(copy, 99, std::ptr::null_mut());
            lindera_penalty_free(copy);
            let again = lindera_mode_penalty(mode);
            assert_eq!(values(again), (2, 5000, 7, 1700));
            lindera_penalty_free(again);
            lindera_mode_free(mode);
        }
    }

    #[test]
    fn modes_are_compared_with_their_penalties() {
        let penalty = lindera_penalty_new();
        // SAFETY: the objects are live, and each is freed once.
        unsafe {
            let normal = lindera_mode_normal();
            let other_normal = lindera_mode_normal();
            let default = lindera_mode_decompose(std::ptr::null());
            let same = lindera_mode_decompose(penalty);
            lindera_penalty_set_other_penalty_length_penalty(penalty, 1, std::ptr::null_mut());
            let different = lindera_mode_decompose(penalty);

            assert!(lindera_mode_equals(normal, other_normal));
            assert!(lindera_mode_equals(default, same));
            assert!(!lindera_mode_equals(default, different));
            assert!(!lindera_mode_equals(normal, default));
            assert!(!lindera_mode_equals(normal, std::ptr::null()));
            assert!(!lindera_mode_equals(std::ptr::null(), std::ptr::null()));

            for mode in [normal, other_normal, default, same, different] {
                lindera_mode_free(mode);
            }
            lindera_penalty_free(penalty);
        }
    }

    #[test]
    fn a_mode_is_made_from_its_name() {
        let (status, normal) = from_str(b"normal");
        assert_eq!(status, LINDERA_STATUS_OK);
        assert_eq!(name(normal), "normal");
        let (status, decompose) = from_str(b"decompose");
        assert_eq!(status, LINDERA_STATUS_OK);
        assert_eq!(name(decompose), "decompose");
        // SAFETY: the modes are live, and each object is freed once.
        unsafe {
            let penalty = lindera_mode_penalty(decompose);
            assert_eq!(values(penalty), (2, 3000, 7, 1700));
            lindera_penalty_free(penalty);
            lindera_mode_free(normal);
            lindera_mode_free(decompose);
        }

        for not_a_mode in [&b"Normal"[..], b"search", b"", &[0xff]] {
            let (status, mode) = from_str(not_a_mode);
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT, "{not_a_mode:?}");
            assert!(mode.is_null());
        }

        let mut error = std::ptr::null_mut();
        let text = b"search";
        // SAFETY: the pointers are valid; `out` is null, which is refused,
        // and then valid; the error is freed once.
        unsafe {
            assert_eq!(
                lindera_mode_from_str(
                    text.as_ptr(),
                    text.len(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut()
                ),
                LINDERA_STATUS_INVALID_ARGUMENT
            );
            let mut mode = std::ptr::null_mut();
            lindera_mode_from_str(text.as_ptr(), text.len(), &mut mode, &mut error);
            let message = lindera_error_message(error);
            let message =
                std::str::from_utf8(std::slice::from_raw_parts(message.ptr, message.len)).unwrap();
            assert!(message.contains("search"), "{message}");
            lindera_error_free(error);
        }
    }

    #[test]
    fn null_is_no_mode() {
        // SAFETY: null is allowed by each of these functions.
        unsafe {
            assert!(lindera_mode_name(std::ptr::null()).is_null());
            assert!(lindera_mode_penalty(std::ptr::null()).is_null());
            assert!(!lindera_mode_is_normal(std::ptr::null()));
            assert!(!lindera_mode_is_decompose(std::ptr::null()));
        }
    }

    #[test]
    fn the_handles_can_cross_threads() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<LinderaPenalty>();
        assert_send_sync::<LinderaMode>();
    }
}
