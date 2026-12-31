//! # Lindera C API
//!
//! A C API for [Lindera](https://github.com/lindera/lindera), a morphological
//! analysis library for CJK text: a header (`lindera.h`) and a library
//! (`liblindera.so`, `liblindera.dylib`, `lindera.dll`, and their static
//! forms) over `lindera-binding`, for C and C++ and for the languages that
//! call C (Go through cgo, C# through P/Invoke).
//!
//! The header is made from these sources by cbindgen and kept in the
//! repository (`include/lindera.h`); the files a user installs are built and
//! named by cargo-c (`package.metadata.capi` in `Cargo.toml`).
//!
//! ## The rules of the boundary
//!
//! - **Names.** Types are `LinderaXxx`, functions `lindera_<type>_<verb>`,
//!   constants `LINDERA_*`.
//! - **Handles.** An object is an opaque struct behind a pointer. A function
//!   that returns such a pointer, or stores one through its `out` argument,
//!   makes an object, which the caller frees with `lindera_<type>_free`;
//!   freeing null does nothing. No other function takes the ownership of an
//!   argument.
//! - **Errors.** A function that can fail returns a `LinderaStatus`
//!   (`LINDERA_STATUS_OK` is 0) and takes `LinderaError **error` as its last
//!   argument. When it fails and `error` is not null, it stores an error
//!   object there, which the caller frees with `lindera_error_free`. No state
//!   is kept per thread.
//! - **Strings in.** Text is `const uint8_t *ptr, size_t len`: UTF-8, with no
//!   NUL needed at the end, and a NUL allowed inside. Text that is not UTF-8
//!   is `LINDERA_STATUS_INVALID_ARGUMENT`.
//! - **Files in.** The content of a file, for a function that takes it in
//!   place of a path, is a pointer and a length too, of any bytes. The
//!   library copies what it keeps, so the caller can free the content when
//!   the function returns.
//! - **Strings out.** A `LinderaStr` borrows from the object it was read
//!   from, and is valid until that object is freed or the value is set
//!   again. It does not end with a NUL. Only static text (a version, a name
//!   of a status) is a `const char *`.
//! - **Threads.** Any thread may use or free any handle. Functions that take
//!   a `const` handle may run at the same time on the same handle; the others
//!   need the caller to exclude each other.
//!
//! ## Panics
//!
//! A panic that leaves an `extern "C"` function aborts the process. The body
//! of every exported function is therefore one call of `guard_status!` or
//! `guard_or!`, which catch it: the function returns `LINDERA_STATUS_PANIC`
//! (or, when it returns a value, the value the function documents for it),
//! and the process goes on. A unit test reads the sources and fails when a
//! function lacks its guard. The crate does not build with `panic = "abort"`.

#[cfg(panic = "abort")]
compile_error!(
    "lindera-c catches a panic at every exported function, which needs `panic = \"unwind\"`"
);

#[macro_use]
mod guard;

pub mod character_filter;
pub mod dependency_trainer;
pub mod dictionary;
pub mod error;
mod file;
pub mod metadata;
pub mod mode;
mod part;
pub mod result;
pub mod schema;
mod string;
/// cbindgen:ignore
#[cfg(feature = "test-hooks")]
pub mod test_hooks;
pub mod token_filter;
pub mod tokenizer;
pub mod trainer;
pub mod version;

pub use file::LinderaFile;
pub use string::{LinderaStr, LinderaStrs};

#[cfg(test)]
mod test_support;
#[cfg(test)]
mod tests;
