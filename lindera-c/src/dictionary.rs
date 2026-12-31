//! Loading and building a dictionary and a user dictionary.

use std::path::Path;

use lindera::dictionary::{
    Dictionary, DictionaryBuilder, Metadata, UserDictionary, load_dictionary,
    load_dictionary_from_bytes, load_user_dictionary, load_user_dictionary_bin_from_bytes,
    load_user_dictionary_for, load_user_dictionary_from_bytes, load_user_dictionary_from_bytes_for,
};
use lindera_binding::dictionary::{build_dictionary, build_user_dictionary_for};
use lindera_binding::{CoreError, CoreMetadata};

use crate::error::{LinderaError, LinderaStatus};
use crate::file::{LinderaFile, files_arg};
use crate::metadata::{LinderaMetadata, metadata_ref};
use crate::string::{LinderaStr, slice_arg, text_arg};

/// A dictionary that is loaded. `lindera_dictionary_load` and
/// `lindera_dictionary_load_from_bytes` give one and
/// `lindera_dictionary_free` frees it.
pub struct LinderaDictionary {
    /// The dictionary of lindera.
    inner: Dictionary,
}

impl LinderaDictionary {
    /// The dictionary of lindera this handle holds.
    pub(crate) fn inner(&self) -> &Dictionary {
        &self.inner
    }
}

/// A user dictionary that is loaded: words a program adds to those of a
/// dictionary. `lindera_user_dictionary_load`,
/// `lindera_user_dictionary_load_for` and the functions that load one from
/// bytes give one and `lindera_user_dictionary_free` frees it.
pub struct LinderaUserDictionary {
    /// The user dictionary of lindera.
    inner: UserDictionary,
}

impl LinderaUserDictionary {
    /// The user dictionary of lindera this handle holds.
    pub(crate) fn inner(&self) -> &UserDictionary {
        &self.inner
    }
}

/// Loads a dictionary, and stores it in `out`.
///
/// `uri` is `uri_len` bytes of UTF-8: the path of a directory that holds a
/// built dictionary, or `embedded://<name>` (for example
/// `embedded://ipadic`) for a dictionary the library was built with.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when `out` is null or `uri`
/// is not UTF-8, with `LINDERA_STATUS_IO` when the path does not exist, and
/// with `LINDERA_STATUS_DICTIONARY` when the library was not built with the
/// embedded dictionary that is named.
///
/// # Safety
///
/// `uri` is null with a `uri_len` of 0, or points to `uri_len` readable
/// bytes. `out` and `error` are null or pointers the function may write a
/// pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_dictionary_load(
    uri: *const u8,
    uri_len: usize,
    out: *mut *mut LinderaDictionary,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        if out.is_null() {
            return Err(CoreError::invalid_argument("out is null"));
        }
        // SAFETY: by the contract of this function.
        let uri = unsafe { text_arg("uri", uri, uri_len) }?;
        let inner = load_dictionary(uri).map_err(|err| {
            let err = CoreError::from(err);
            CoreError::new(
                err.kind(),
                format!("Failed to load dictionary from '{uri}': {err}"),
            )
        })?;
        // SAFETY: `out` is not null and, by the contract of this function,
        // may be written through.
        unsafe { *out = Box::into_raw(Box::new(LinderaDictionary { inner })) };
        Ok(())
    })
}

/// The error of a load from bytes, with what was loaded before the message
/// of lindera.
///
/// # Arguments
///
/// * `what` - What was loaded: `"dictionary"` or `"user dictionary"`.
/// * `err` - The error of lindera.
///
/// # Returns
///
/// An error of the kind of `err`, whose message starts with
/// `Failed to load <what> from bytes: `.
fn load_from_bytes_error(what: &str, err: lindera::error::LinderaError) -> CoreError {
    let err = CoreError::from(err);
    CoreError::new(
        err.kind(),
        format!("Failed to load {what} from bytes: {err}"),
    )
}

/// Loads a dictionary from the contents of its files, and stores it in
/// `out`. For a program that has the files in memory and no directory with
/// them.
///
/// `files` is `files_len` files, in any order. Their names are those in the
/// directory of a built dictionary, without the directory: `metadata.json`,
/// `char_def.bin`, `matrix.mtx`, `dict.trie`, `dict.valsidx`, `dict.vals`,
/// `dict.wordsidx`, `dict.words` and `unk.bin`. Other files, such as
/// `NOTICE.txt`, are ignored, so all the files of the directory can be
/// given. The library copies the contents, which can be freed when the
/// function returns.
///
/// Where there is a directory, prefer `lindera_dictionary_load`: it maps the
/// large files into memory, while a dictionary loaded from bytes stays in
/// memory as a whole.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when `out` is null or a name
/// is not UTF-8, with `LINDERA_STATUS_DICTIONARY` when a file is missing,
/// which the message names, and with `LINDERA_STATUS_PARSE` when the
/// dictionary has another format version than the library reads or a content
/// cannot be read. The message of the last two starts with
/// `Failed to load dictionary from bytes: `.
///
/// # Safety
///
/// `files` is null with a `files_len` of 0, or points to `files_len`
/// readable files. The name and the content of each are null with a length
/// of 0, or point to that many readable bytes. `out` and `error` are null or
/// pointers the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_dictionary_load_from_bytes(
    files: *const LinderaFile,
    files_len: usize,
    out: *mut *mut LinderaDictionary,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        if out.is_null() {
            return Err(CoreError::invalid_argument("out is null"));
        }
        // SAFETY: by the contract of this function.
        let files = unsafe { files_arg("files", files, files_len) }?;
        let inner = load_dictionary_from_bytes(files)
            .map_err(|err| load_from_bytes_error("dictionary", err))?;
        // SAFETY: `out` is not null and, by the contract of this function,
        // may be written through.
        unsafe { *out = Box::into_raw(Box::new(LinderaDictionary { inner })) };
        Ok(())
    })
}

/// Frees a dictionary. Null does nothing. A tokenizer that was built from
/// the dictionary keeps what it needs of it.
///
/// # Safety
///
/// `dictionary` is null or a dictionary a function of this library gave,
/// which was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_dictionary_free(dictionary: *mut LinderaDictionary) {
    guard_or!((), {
        if !dictionary.is_null() {
            // SAFETY: by the contract of this function, `dictionary` came
            // from `Box::into_raw` and was not freed.
            drop(unsafe { Box::from_raw(dictionary) });
        }
    })
}

/// The name of a dictionary, from its metadata (for example `"ipadic"`). It
/// is valid until the dictionary is freed. No string for null.
///
/// # Safety
///
/// `dictionary` is null or a dictionary that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_dictionary_metadata_name(
    dictionary: *const LinderaDictionary,
) -> LinderaStr {
    guard_or!(LinderaStr::NONE, {
        // SAFETY: by the contract of this function.
        match unsafe { dictionary.as_ref() } {
            Some(dictionary) => LinderaStr::borrow(&dictionary.inner.metadata.name),
            None => LinderaStr::NONE,
        }
    })
}

/// The character encoding the metadata of a dictionary records (for example
/// `"UTF-8"`). It is valid until the dictionary is freed. No string for
/// null.
///
/// # Safety
///
/// `dictionary` is null or a dictionary that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_dictionary_metadata_encoding(
    dictionary: *const LinderaDictionary,
) -> LinderaStr {
    guard_or!(LinderaStr::NONE, {
        // SAFETY: by the contract of this function.
        match unsafe { dictionary.as_ref() } {
            Some(dictionary) => LinderaStr::borrow(&dictionary.inner.metadata.encoding),
            None => LinderaStr::NONE,
        }
    })
}

/// A copy of the metadata of a dictionary: what its `metadata.json` holds.
/// The caller frees it with `lindera_metadata_free`. Null for null.
///
/// # Safety
///
/// `dictionary` is null or a dictionary that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_dictionary_metadata(
    dictionary: *const LinderaDictionary,
) -> *mut LinderaMetadata {
    guard_or!(std::ptr::null_mut(), {
        // SAFETY: by the contract of this function.
        unsafe { dictionary.as_ref() }.map_or(std::ptr::null_mut(), |dictionary| {
            let metadata = CoreMetadata::from((*dictionary.inner.metadata).clone());
            Box::into_raw(Box::new(LinderaMetadata::new(metadata)))
        })
    })
}

/// Loads a user dictionary with a metadata, and stores it in `out`.
///
/// `uri` is `uri_len` bytes of UTF-8: the path of a `.csv` file, which is
/// built with `metadata` (normally that of the dictionary the user
/// dictionary is used with), or of a `.bin` file, a user dictionary that was
/// built before. The context IDs of a CSV are not checked here: a tokenizer
/// checks them when it is made with the user dictionary, and names an entry
/// outside the connection matrix by its word ID.
/// `lindera_user_dictionary_load_for` checks them as it builds the CSV, and
/// names the line.
///
/// # Safety
///
/// `uri` is null with a `uri_len` of 0, or points to `uri_len` readable
/// bytes. `metadata` is null or a metadata that was not freed. `out` and
/// `error` are null or pointers the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_user_dictionary_load(
    uri: *const u8,
    uri_len: usize,
    metadata: *const LinderaMetadata,
    out: *mut *mut LinderaUserDictionary,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        if out.is_null() {
            return Err(CoreError::invalid_argument("out is null"));
        }
        // SAFETY: by the contract of this function.
        let uri = unsafe { text_arg("uri", uri, uri_len) }?;
        // SAFETY: by the contract of this function.
        let metadata = unsafe { metadata_ref(metadata) }?;
        let inner = load_user_dictionary(uri, &metadata.to_lindera()).map_err(|err| {
            let err = CoreError::from(err);
            CoreError::new(
                err.kind(),
                format!("Failed to load user dictionary from '{uri}': {err}"),
            )
        })?;
        // SAFETY: `out` is not null and, by the contract of this function,
        // may be written through.
        unsafe { *out = Box::into_raw(Box::new(LinderaUserDictionary { inner })) };
        Ok(())
    })
}

/// Loads a user dictionary for a dictionary, and stores it in `out`.
///
/// `uri` is `uri_len` bytes of UTF-8: the path of a `.csv` file, which is
/// built with the metadata of `dictionary` and checked against its
/// connection matrix, or of a `.bin` file, a user dictionary that was built
/// before. A line of a CSV that the dictionary cannot hold (a context ID
/// outside its matrix, for one) fails the call, with the line and the
/// surface in the message.
///
/// # Safety
///
/// `uri` is null with a `uri_len` of 0, or points to `uri_len` readable
/// bytes. `dictionary` is null or a dictionary that was not freed. `out` and
/// `error` are null or pointers the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_user_dictionary_load_for(
    uri: *const u8,
    uri_len: usize,
    dictionary: *const LinderaDictionary,
    out: *mut *mut LinderaUserDictionary,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        if out.is_null() {
            return Err(CoreError::invalid_argument("out is null"));
        }
        // SAFETY: by the contract of this function.
        let uri = unsafe { text_arg("uri", uri, uri_len) }?;
        // SAFETY: by the contract of this function.
        let dictionary = unsafe { dictionary.as_ref() }
            .ok_or_else(|| CoreError::invalid_argument("dictionary is null"))?;
        let inner = load_user_dictionary_for(uri, &dictionary.inner).map_err(|err| {
            let err = CoreError::from(err);
            CoreError::new(
                err.kind(),
                format!("Failed to load user dictionary from '{uri}': {err}"),
            )
        })?;
        // SAFETY: `out` is not null and, by the contract of this function,
        // may be written through.
        unsafe { *out = Box::into_raw(Box::new(LinderaUserDictionary { inner })) };
        Ok(())
    })
}

/// Loads a user dictionary from the content of a CSV file with a metadata,
/// and stores it in `out`, as `lindera_user_dictionary_load` loads one from
/// the path of the file.
///
/// `csv` is `csv_len` bytes, the content of the file. The CSV is built with
/// `metadata`, normally that of the dictionary the user dictionary is used
/// with. The context IDs are not checked here: a tokenizer checks them when
/// it is made with the user dictionary, and names an entry outside the
/// connection matrix by its word ID.
/// `lindera_user_dictionary_load_from_bytes_for` checks them as it builds the
/// CSV, and names the line. The library copies what it keeps of the content,
/// which can be freed when the function returns.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when `out` or `metadata` is
/// null, with `LINDERA_STATUS_PARSE` when the content is not a CSV of a user
/// dictionary, in UTF-8, and with `LINDERA_STATUS_BUILD` when more than 255
/// rows have the same surface. The message of the last two starts with
/// `Failed to load user dictionary from bytes: `.
///
/// # Safety
///
/// `csv` is null with a `csv_len` of 0, or points to `csv_len` readable
/// bytes. `metadata` is null or a metadata that was not freed. `out` and
/// `error` are null or pointers the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_user_dictionary_load_from_bytes(
    csv: *const u8,
    csv_len: usize,
    metadata: *const LinderaMetadata,
    out: *mut *mut LinderaUserDictionary,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        if out.is_null() {
            return Err(CoreError::invalid_argument("out is null"));
        }
        // SAFETY: by the contract of this function.
        let csv = unsafe { slice_arg("csv", csv, csv_len) }?;
        // SAFETY: by the contract of this function.
        let metadata = unsafe { metadata_ref(metadata) }?;
        let inner = load_user_dictionary_from_bytes(csv, &metadata.to_lindera())
            .map_err(|err| load_from_bytes_error("user dictionary", err))?;
        // SAFETY: `out` is not null and, by the contract of this function,
        // may be written through.
        unsafe { *out = Box::into_raw(Box::new(LinderaUserDictionary { inner })) };
        Ok(())
    })
}

/// Loads a user dictionary from the content of a CSV file for a dictionary,
/// and stores it in `out`, as `lindera_user_dictionary_load_for` loads one
/// from the path of the file.
///
/// `csv` is `csv_len` bytes, the content of the file. The CSV is built with
/// the metadata of `dictionary` and checked against its connection matrix. A
/// line the dictionary cannot hold (a context ID outside its matrix, for one)
/// fails the call, with the line and the surface in the message. The library
/// copies what it keeps of the content, which can be freed when the function
/// returns.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when `out` or `dictionary` is
/// null, with `LINDERA_STATUS_PARSE` when the content is not a CSV of a user
/// dictionary for `dictionary`, in UTF-8, and with `LINDERA_STATUS_BUILD`
/// when more than 255 rows have the same surface. The message of the last two
/// starts with `Failed to load user dictionary from bytes: `.
///
/// # Safety
///
/// `csv` is null with a `csv_len` of 0, or points to `csv_len` readable
/// bytes. `dictionary` is null or a dictionary that was not freed. `out` and
/// `error` are null or pointers the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_user_dictionary_load_from_bytes_for(
    csv: *const u8,
    csv_len: usize,
    dictionary: *const LinderaDictionary,
    out: *mut *mut LinderaUserDictionary,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        if out.is_null() {
            return Err(CoreError::invalid_argument("out is null"));
        }
        // SAFETY: by the contract of this function.
        let csv = unsafe { slice_arg("csv", csv, csv_len) }?;
        // SAFETY: by the contract of this function.
        let dictionary = unsafe { dictionary.as_ref() }
            .ok_or_else(|| CoreError::invalid_argument("dictionary is null"))?;
        let inner = load_user_dictionary_from_bytes_for(csv, &dictionary.inner)
            .map_err(|err| load_from_bytes_error("user dictionary", err))?;
        // SAFETY: `out` is not null and, by the contract of this function,
        // may be written through.
        unsafe { *out = Box::into_raw(Box::new(LinderaUserDictionary { inner })) };
        Ok(())
    })
}

/// Loads a user dictionary from the content of a `.bin` file, a user
/// dictionary that was built before (`lindera_user_dictionary_build`,
/// `lindera_user_dictionary_build_for`), and stores it in `out`.
///
/// `bytes` is `bytes_len` bytes, the content of the file. The library copies
/// what it keeps of the content, which can be freed when the function
/// returns.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when `out` is null, and with
/// `LINDERA_STATUS_PARSE` when the content is not a user dictionary that the
/// library reads. The message of the latter starts with
/// `Failed to load user dictionary from bytes: `.
///
/// # Safety
///
/// `bytes` is null with a `bytes_len` of 0, or points to `bytes_len` readable
/// bytes. `out` and `error` are null or pointers the function may write a
/// pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_user_dictionary_load_bin_from_bytes(
    bytes: *const u8,
    bytes_len: usize,
    out: *mut *mut LinderaUserDictionary,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        if out.is_null() {
            return Err(CoreError::invalid_argument("out is null"));
        }
        // SAFETY: by the contract of this function.
        let bytes = unsafe { slice_arg("bytes", bytes, bytes_len) }?;
        let inner = load_user_dictionary_bin_from_bytes(bytes)
            .map_err(|err| load_from_bytes_error("user dictionary", err))?;
        // SAFETY: `out` is not null and, by the contract of this function,
        // may be written through.
        unsafe { *out = Box::into_raw(Box::new(LinderaUserDictionary { inner })) };
        Ok(())
    })
}

/// Frees a user dictionary. Null does nothing. A tokenizer that was made
/// with the user dictionary has a copy of it.
///
/// # Safety
///
/// `user_dictionary` is null or a user dictionary a function of this library
/// gave, which was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_user_dictionary_free(user_dictionary: *mut LinderaUserDictionary) {
    guard_or!((), {
        if !user_dictionary.is_null() {
            // SAFETY: by the contract of this function, `user_dictionary`
            // came from `Box::into_raw` and was not freed.
            drop(unsafe { Box::from_raw(user_dictionary) });
        }
    })
}

/// The error of a build, with what was built before the message of
/// lindera.
///
/// # Arguments
///
/// * `what` - What was built: `"dictionary"` or `"user dictionary"`.
/// * `err` - The error of lindera.
///
/// # Returns
///
/// An error of the kind of `err`, whose message starts with
/// `Failed to build <what>: `.
fn build_error(what: &str, err: lindera::error::LinderaError) -> CoreError {
    let err = CoreError::from(err);
    CoreError::new(err.kind(), format!("Failed to build {what}: {err}"))
}

/// Builds a dictionary from its source files, as `lindera dictionary build`
/// does.
///
/// `input_dir` is the directory of the source files (the lexicons as CSV,
/// `matrix.def`, `char.def`, `unk.def`), `output_dir` the directory the
/// built dictionary is written to, which is made if it is not there, and
/// `metadata` the metadata of the dictionary, such as that of its
/// `metadata.json`. `context_id_freq` is the path of a histogram of the
/// context IDs, such as the `context_id_freq.txt` of a dictionary, or the
/// empty text (`NULL, 0`) for none: when the metadata turns
/// `connection_id_mapping` on, as that of ko-dic and UniDic does, the build
/// relabels the context IDs by how often they are read, by the counts of the
/// histogram or, without one, by the count of the entries. The relabelling
/// changes the speed of tokenizing, never its result. The paths are UTF-8.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when `metadata` is null or
/// a path is not UTF-8, with `LINDERA_STATUS_IO` when the source directory
/// or the histogram cannot be read, and with the status of what went wrong
/// when the source does not build. The message starts with
/// `Failed to build dictionary: `.
///
/// # Safety
///
/// Each path is null with a length of 0, or points to that many readable
/// bytes. `metadata` is null or a metadata that was not freed. `error` is
/// null or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_dictionary_build(
    input_dir: *const u8,
    input_dir_len: usize,
    output_dir: *const u8,
    output_dir_len: usize,
    metadata: *const LinderaMetadata,
    context_id_freq: *const u8,
    context_id_freq_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let input_dir = unsafe { text_arg("input_dir", input_dir, input_dir_len) }?;
        // SAFETY: by the contract of this function.
        let output_dir = unsafe { text_arg("output_dir", output_dir, output_dir_len) }?;
        // SAFETY: by the contract of this function.
        let metadata = unsafe { metadata_ref(metadata) }?;
        // SAFETY: by the contract of this function.
        let context_id_freq =
            unsafe { text_arg("context_id_freq", context_id_freq, context_id_freq_len) }?;
        let context_id_freq = (!context_id_freq.is_empty()).then(|| Path::new(context_id_freq));
        build_dictionary(
            Path::new(input_dir),
            Path::new(output_dir),
            metadata.to_lindera(),
            context_id_freq,
        )
        .map_err(|err| build_error("dictionary", err))
    })
}

/// Builds a user dictionary from a CSV file with a metadata, and writes it
/// to a file.
///
/// `input_file` is the path of the CSV, and `output_file` the path of the
/// file to write: the loaders choose how to load a user dictionary by its
/// extension, so end it with `.bin`. `metadata` is the metadata to build
/// with, normally that of the dictionary the user dictionary is used with;
/// null is the default metadata (`lindera_metadata_new`). The paths are
/// UTF-8.
///
/// The context IDs of the rows are not checked here: a tokenizer checks
/// them when it is made with the user dictionary.
/// `lindera_user_dictionary_build_for` checks them as it builds.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when a path is not UTF-8,
/// and with `LINDERA_STATUS_IO` when the CSV cannot be read. The message
/// starts with `Failed to build user dictionary: `.
///
/// # Safety
///
/// Each path is null with a length of 0, or points to that many readable
/// bytes. `metadata` is null or a metadata that was not freed. `error` is
/// null or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_user_dictionary_build(
    input_file: *const u8,
    input_file_len: usize,
    output_file: *const u8,
    output_file_len: usize,
    metadata: *const LinderaMetadata,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let input_file = unsafe { text_arg("input_file", input_file, input_file_len) }?;
        // SAFETY: by the contract of this function.
        let output_file = unsafe { text_arg("output_file", output_file, output_file_len) }?;
        // SAFETY: by the contract of this function.
        let metadata = match unsafe { metadata.as_ref() } {
            Some(metadata) => metadata.to_lindera(),
            None => Metadata::default(),
        };
        DictionaryBuilder::new(metadata)
            .build_user_dictionary(Path::new(input_file), Path::new(output_file))
            .map_err(|err| build_error("user dictionary", err))
    })
}

/// Builds a user dictionary from a CSV file for a dictionary, and writes it
/// to a file.
///
/// `input_file` is the path of the CSV, and `output_file` the path of the
/// file to write, which should end with `.bin`. The CSV is built with the
/// metadata of `dictionary`, and the context IDs of every row are checked
/// against its connection matrix: a row outside the matrix fails the build
/// with `LINDERA_STATUS_PARSE`, with the line and the surface in the
/// message, and no file is written. The paths are UTF-8.
///
/// # Safety
///
/// Each path is null with a length of 0, or points to that many readable
/// bytes. `dictionary` is null or a dictionary that was not freed. `error`
/// is null or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_user_dictionary_build_for(
    input_file: *const u8,
    input_file_len: usize,
    output_file: *const u8,
    output_file_len: usize,
    dictionary: *const LinderaDictionary,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let input_file = unsafe { text_arg("input_file", input_file, input_file_len) }?;
        // SAFETY: by the contract of this function.
        let output_file = unsafe { text_arg("output_file", output_file, output_file_len) }?;
        // SAFETY: by the contract of this function.
        let dictionary = unsafe { dictionary.as_ref() }
            .ok_or_else(|| CoreError::invalid_argument("dictionary is null"))?;
        build_user_dictionary_for(
            Path::new(input_file),
            Path::new(output_file),
            &dictionary.inner,
        )
        .map_err(|err| build_error("user dictionary", err))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::{
        LINDERA_STATUS_DICTIONARY, LINDERA_STATUS_INVALID_ARGUMENT, LINDERA_STATUS_IO,
        lindera_error_free, lindera_error_message, lindera_error_status,
    };
    // For the tests that load IPADIC.
    #[cfg(feature = "embed-ipadic")]
    use crate::error::{LINDERA_STATUS_OK, LINDERA_STATUS_PARSE};

    /// Loads a dictionary and returns the status, the handle and the
    /// message of the error, which is freed.
    fn load(uri: &[u8]) -> (LinderaStatus, *mut LinderaDictionary, Option<String>) {
        let mut dictionary = std::ptr::null_mut();
        let mut error = std::ptr::null_mut();
        // SAFETY: the pointer and the length are those of `uri`, and the
        // two others point to local variables.
        let status = unsafe {
            lindera_dictionary_load(uri.as_ptr(), uri.len(), &mut dictionary, &mut error)
        };
        let message = if error.is_null() {
            None
        } else {
            // SAFETY: `error` is a live error, freed once here.
            unsafe {
                assert_eq!(lindera_error_status(error), status);
                let message = lindera_error_message(error);
                let text =
                    std::str::from_utf8(std::slice::from_raw_parts(message.ptr, message.len))
                        .unwrap()
                        .to_string();
                lindera_error_free(error);
                Some(text)
            }
        };
        (status, dictionary, message)
    }

    #[test]
    fn a_dictionary_that_does_not_exist_is_an_error_with_its_uri() {
        let (status, dictionary, message) = load(b"/no/such/dictionary");
        assert_eq!(status, LINDERA_STATUS_IO);
        assert!(dictionary.is_null());
        let message = message.unwrap();
        assert!(
            message.starts_with("Failed to load dictionary from '/no/such/dictionary': "),
            "{message}"
        );

        let (status, dictionary, message) = load(b"embedded://no-such-dictionary");
        assert_eq!(status, LINDERA_STATUS_DICTIONARY, "{message:?}");
        assert!(dictionary.is_null());
    }

    #[test]
    fn a_uri_that_is_not_utf8_is_an_invalid_argument() {
        let (status, dictionary, message) = load(&[0xff, 0xfe]);
        assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
        assert!(dictionary.is_null());
        assert!(message.unwrap().starts_with("uri is not valid UTF-8"));
    }

    #[test]
    fn a_null_out_is_an_invalid_argument() {
        let uri = b"embedded://ipadic";
        // SAFETY: `out` is null, which the function refuses before it loads.
        let status = unsafe {
            lindera_dictionary_load(
                uri.as_ptr(),
                uri.len(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
    }

    #[test]
    fn null_is_no_dictionary() {
        // SAFETY: null is allowed by each of the three functions.
        unsafe {
            assert!(
                lindera_dictionary_metadata_name(std::ptr::null())
                    .ptr
                    .is_null()
            );
            assert!(
                lindera_dictionary_metadata_encoding(std::ptr::null())
                    .ptr
                    .is_null()
            );
            lindera_dictionary_free(std::ptr::null_mut());
        }
    }

    #[cfg(feature = "embed-ipadic")]
    #[test]
    fn an_embedded_dictionary_is_loaded_with_its_metadata() {
        let (status, dictionary, message) = load(b"embedded://ipadic");
        assert_eq!(status, LINDERA_STATUS_OK, "{message:?}");
        assert!(!dictionary.is_null());
        // SAFETY: `dictionary` is a live dictionary, freed once at the end.
        unsafe {
            let name = lindera_dictionary_metadata_name(dictionary);
            assert_eq!(std::slice::from_raw_parts(name.ptr, name.len), b"ipadic");
            let encoding = lindera_dictionary_metadata_encoding(dictionary);
            assert_eq!(
                std::slice::from_raw_parts(encoding.ptr, encoding.len),
                b"UTF-8"
            );
            lindera_dictionary_free(dictionary);
        }
    }

    #[test]
    fn a_user_dictionary_needs_a_dictionary_and_an_out() {
        let uri = b"userdic.csv";
        let mut user_dictionary = std::ptr::null_mut();
        let mut error = std::ptr::null_mut();
        // SAFETY: the dictionary is null, which the function refuses, and
        // each error is freed once.
        unsafe {
            let status = lindera_user_dictionary_load_for(
                uri.as_ptr(),
                uri.len(),
                std::ptr::null(),
                &mut user_dictionary,
                &mut error,
            );
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
            assert!(user_dictionary.is_null());
            let message = lindera_error_message(error);
            assert_eq!(
                std::slice::from_raw_parts(message.ptr, message.len),
                b"dictionary is null"
            );
            lindera_error_free(error);

            let status = lindera_user_dictionary_load_for(
                uri.as_ptr(),
                uri.len(),
                std::ptr::null(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
            lindera_user_dictionary_free(std::ptr::null_mut());
        }
    }

    #[cfg(feature = "embed-ipadic")]
    #[test]
    fn a_user_dictionary_is_loaded_for_a_dictionary_and_its_errors_name_the_file() {
        /// Loads a user dictionary for `dictionary`; the status, the handle
        /// and the message of the error, which is freed.
        fn load_for(
            uri: &str,
            dictionary: *const LinderaDictionary,
        ) -> (LinderaStatus, *mut LinderaUserDictionary, Option<String>) {
            let mut user_dictionary = std::ptr::null_mut();
            let mut error = std::ptr::null_mut();
            // SAFETY: the dictionary is live and the pointers are valid; the
            // error is freed once.
            unsafe {
                let status = lindera_user_dictionary_load_for(
                    uri.as_ptr(),
                    uri.len(),
                    dictionary,
                    &mut user_dictionary,
                    &mut error,
                );
                let message = (!error.is_null()).then(|| {
                    let message = lindera_error_message(error);
                    let text =
                        std::str::from_utf8(std::slice::from_raw_parts(message.ptr, message.len))
                            .unwrap()
                            .to_string();
                    lindera_error_free(error);
                    text
                });
                (status, user_dictionary, message)
            }
        }

        let (status, dictionary, _) = load(b"embedded://ipadic");
        assert_eq!(status, LINDERA_STATUS_OK);

        let csv = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../resources/user_dict/ipadic_simple_userdic.csv"
        );
        let (status, user_dictionary, message) = load_for(csv, dictionary);
        assert_eq!(status, LINDERA_STATUS_OK, "{message:?}");
        assert!(!user_dictionary.is_null());
        // SAFETY: the user dictionary is live and freed once.
        unsafe { lindera_user_dictionary_free(user_dictionary) };

        // A file that does not exist: the message has the path.
        let (status, user_dictionary, message) = load_for("/no/such/userdic.csv", dictionary);
        assert_eq!(status, LINDERA_STATUS_IO);
        assert!(user_dictionary.is_null());
        let message = message.unwrap();
        assert!(
            message.starts_with("Failed to load user dictionary from '/no/such/userdic.csv': "),
            "{message}"
        );

        // A line the dictionary cannot hold: line 2 has the context IDs
        // 60000, far outside the 1316 x 1316 connection matrix of IPADIC.
        // The message names the line and the surface.
        let path = std::env::temp_dir().join(format!(
            "lindera-c-userdic-{}-out-of-range.csv",
            std::process::id()
        ));
        std::fs::write(
            &path,
            "東京タワー,1288,1288,-1000,名詞,固有名詞,一般,*,*,*,東京タワー,トウキョウタワー,トウキョウタワー\n\
             東京スカイツリー,60000,60000,-1000,名詞,固有名詞,一般,*,*,*,東京スカイツリー,トウキョウスカイツリー,トウキョウスカイツリー\n",
        )
        .unwrap();
        let (status, user_dictionary, message) = load_for(path.to_str().unwrap(), dictionary);
        std::fs::remove_file(&path).unwrap();
        assert_eq!(status, LINDERA_STATUS_PARSE);
        assert!(user_dictionary.is_null());
        let message = message.unwrap();
        assert!(
            message.contains("line 2 (surface: '東京スカイツリー')"),
            "{message}"
        );
        assert!(
            message.contains("left context id 60000 is out of range"),
            "{message}"
        );

        // SAFETY: the dictionary is live and freed once.
        unsafe { lindera_dictionary_free(dictionary) };
    }

    /// Building a dictionary and a user dictionary, with
    /// `resources/connection_id_mapping`: the source of a dictionary with a
    /// 4 x 4 connection matrix, one entry and `connection_id_mapping`.
    mod builds {
        use std::path::{Path, PathBuf};

        use lindera::mode::Mode;
        use lindera_binding::CoreTokenizer;

        use super::super::*;
        use super::load;
        use crate::error::{
            LINDERA_STATUS_BUILD, LINDERA_STATUS_DICTIONARY, LINDERA_STATUS_INVALID_ARGUMENT,
            LINDERA_STATUS_IO, LINDERA_STATUS_OK, LINDERA_STATUS_PARSE,
        };
        use crate::metadata::{
            lindera_metadata_dictionary_schema, lindera_metadata_free,
            lindera_metadata_from_json_file, lindera_metadata_name, lindera_metadata_new,
            lindera_metadata_set_default_field_value, lindera_metadata_set_default_word_cost,
        };
        use crate::schema::{lindera_schema_field_name, lindera_schema_free};
        use crate::test_support::{lend, outcome, text};

        /// The directory of the fixture.
        fn fixture() -> PathBuf {
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../resources/connection_id_mapping")
        }

        /// A CSV of simple entries (a surface, a part of speech, a reading).
        fn simple_csv() -> PathBuf {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../resources/user_dict/ipadic_simple_userdic.csv")
        }

        /// A path as the text the functions take.
        fn utf8(path: &Path) -> &str {
            path.to_str().unwrap()
        }

        /// The metadata of the fixture, which the caller frees.
        fn fixture_metadata() -> *mut LinderaMetadata {
            let path = fixture().join("metadata.json");
            let path = utf8(&path);
            let mut metadata = std::ptr::null_mut();
            // SAFETY: the pointer and the length are those of `path`.
            let (status, message) = outcome(|error| unsafe {
                lindera_metadata_from_json_file(path.as_ptr(), path.len(), &mut metadata, error)
            });
            assert_eq!(status, LINDERA_STATUS_OK, "{message}");
            metadata
        }

        /// Builds a dictionary; the status and the message of the error.
        /// Without a histogram the function gets a null pointer.
        fn build(
            input_dir: &[u8],
            output_dir: &[u8],
            metadata: *const LinderaMetadata,
            context_id_freq: Option<&[u8]>,
        ) -> (LinderaStatus, String) {
            let (freq, freq_len) = match context_id_freq {
                Some(path) => (path.as_ptr(), path.len()),
                None => (std::ptr::null(), 0),
            };
            // SAFETY: the pointers and the lengths are those of live bytes,
            // and `metadata` is null or live.
            outcome(|error| unsafe {
                lindera_dictionary_build(
                    input_dir.as_ptr(),
                    input_dir.len(),
                    output_dir.as_ptr(),
                    output_dir.len(),
                    metadata,
                    freq,
                    freq_len,
                    error,
                )
            })
        }

        /// Builds a user dictionary with a metadata; the status and the
        /// message of the error.
        fn build_user(
            input_file: &[u8],
            output_file: &[u8],
            metadata: *const LinderaMetadata,
        ) -> (LinderaStatus, String) {
            // SAFETY: the pointers and the lengths are those of live bytes,
            // and `metadata` is null or live.
            outcome(|error| unsafe {
                lindera_user_dictionary_build(
                    input_file.as_ptr(),
                    input_file.len(),
                    output_file.as_ptr(),
                    output_file.len(),
                    metadata,
                    error,
                )
            })
        }

        /// Loads a user dictionary with a metadata; the status, the message
        /// of the error and the user dictionary (null on a failure).
        fn load_user(
            uri: &[u8],
            metadata: *const LinderaMetadata,
        ) -> (LinderaStatus, String, *mut LinderaUserDictionary) {
            let mut user_dictionary = std::ptr::null_mut();
            // SAFETY: the pointer and the length are those of `uri`, and
            // `metadata` is null or live.
            let (status, message) = outcome(|error| unsafe {
                lindera_user_dictionary_load(
                    uri.as_ptr(),
                    uri.len(),
                    metadata,
                    &mut user_dictionary,
                    error,
                )
            });
            (status, message, user_dictionary)
        }

        /// The `context_id_map` of the `metadata.json` of a built
        /// dictionary: how the build relabelled the context IDs.
        fn context_id_map(output: &Path) -> serde_json::Value {
            let json = std::fs::read_to_string(output.join("metadata.json")).unwrap();
            let metadata: serde_json::Value = serde_json::from_str(&json).unwrap();
            metadata["context_id_map"].clone()
        }

        #[test]
        fn a_dictionary_is_built_from_its_source_and_loaded_with_its_metadata() {
            let dir = tempfile::tempdir().unwrap();
            // A directory that is not there yet: the build makes it.
            let output = dir.path().join("built").join("dictionary");
            let source = fixture().join("source");
            let metadata = fixture_metadata();

            let (status, message) = build(
                utf8(&source).as_bytes(),
                utf8(&output).as_bytes(),
                metadata,
                None,
            );
            assert_eq!(status, LINDERA_STATUS_OK, "{message}");
            // Without a histogram the context IDs other than 0 are ranked
            // by the count of the entries: 2 (that of the entry), then 1
            // and 3.
            assert_eq!(
                context_id_map(&output),
                serde_json::json!({ "left": [0, 2, 1, 3], "right": [0, 2, 1, 3] })
            );

            let (status, dictionary, message) = load(utf8(&output).as_bytes());
            assert_eq!(status, LINDERA_STATUS_OK, "{message:?}");
            // SAFETY: the dictionary, its metadata and the schema are live,
            // and each is freed once.
            unsafe {
                assert_eq!(
                    text(lindera_dictionary_metadata_name(dictionary)),
                    "connection_id_mapping"
                );
                let loaded = lindera_dictionary_metadata(dictionary);
                assert!(!loaded.is_null());
                // The copy does not need the dictionary.
                lindera_dictionary_free(dictionary);
                assert_eq!(text(lindera_metadata_name(loaded)), "connection_id_mapping");
                let schema = lindera_metadata_dictionary_schema(loaded);
                assert_eq!(text(lindera_schema_field_name(schema, 4)), "part_of_speech");
                lindera_schema_free(schema);
                lindera_metadata_free(loaded);
                lindera_metadata_free(metadata);
            }
        }

        #[test]
        fn the_histogram_of_a_build_ranks_the_context_ids() {
            let dir = tempfile::tempdir().unwrap();
            let output = dir.path().join("dictionary");
            let source = fixture().join("source");
            let histogram = fixture().join("context_id_freq.txt");
            let metadata = fixture_metadata();

            let (status, message) = build(
                utf8(&source).as_bytes(),
                utf8(&output).as_bytes(),
                metadata,
                Some(utf8(&histogram).as_bytes()),
            );
            assert_eq!(status, LINDERA_STATUS_OK, "{message}");
            // The histogram counts 1, 3 and 2 for the IDs 1, 2 and 3, so
            // they are ranked 2, 3, 1, unlike the counts of the entries.
            assert_eq!(
                context_id_map(&output),
                serde_json::json!({ "left": [0, 3, 1, 2], "right": [0, 3, 1, 2] })
            );
            // SAFETY: the metadata is live and freed once.
            unsafe { lindera_metadata_free(metadata) };
        }

        #[test]
        fn a_build_that_fails_says_what_was_built_and_why() {
            let dir = tempfile::tempdir().unwrap();
            let output = dir.path().join("dictionary");
            let output = utf8(&output).as_bytes();
            let source = fixture().join("source");
            let source = utf8(&source).as_bytes();
            let metadata = fixture_metadata();

            let (status, message) = build(source, output, std::ptr::null(), None);
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
            assert_eq!(message, "metadata is null");

            let missing = dir.path().join("missing.txt");
            let (status, message) =
                build(source, output, metadata, Some(utf8(&missing).as_bytes()));
            assert_eq!(status, LINDERA_STATUS_IO, "{message}");
            assert!(
                message.starts_with("Failed to build dictionary: "),
                "{message}"
            );
            assert!(
                message.contains("Failed to read context-id frequency file"),
                "{message}"
            );

            let missing = dir.path().join("missing");
            let (status, message) = build(utf8(&missing).as_bytes(), output, metadata, None);
            assert_eq!(status, LINDERA_STATUS_IO);
            assert!(
                message.starts_with("Failed to build dictionary: "),
                "{status}: {message}"
            );

            let not_utf8: &[u8] = &[0xff, 0xfe];
            for (input, output_dir, histogram, name) in [
                (not_utf8, output, None, "input_dir"),
                (source, not_utf8, None, "output_dir"),
                (source, output, Some(not_utf8), "context_id_freq"),
            ] {
                let (status, message) = build(input, output_dir, metadata, histogram);
                assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT, "{name}");
                assert!(
                    message.starts_with(&format!("{name} is not valid UTF-8")),
                    "{name}: {message}"
                );
            }
            // SAFETY: the metadata is live and freed once.
            unsafe { lindera_metadata_free(metadata) };
        }

        #[test]
        fn a_user_dictionary_is_built_with_a_metadata_and_loaded() {
            let dir = tempfile::tempdir().unwrap();
            let csv = simple_csv();
            let csv = utf8(&csv).as_bytes();
            // A directory that is not there yet: the build makes it.
            let with_null = dir.path().join("null").join("userdic.bin");
            let with_default = dir.path().join("default.bin");
            let with_a_cost = dir.path().join("cost.bin");
            let default = lindera_metadata_new();
            let costly = lindera_metadata_new();
            // SAFETY: the metadata is live.
            let status =
                unsafe { lindera_metadata_set_default_word_cost(costly, -1, std::ptr::null_mut()) };
            assert_eq!(status, LINDERA_STATUS_OK);

            for (output, metadata) in [
                (&with_null, std::ptr::null_mut()),
                (&with_default, default),
                (&with_a_cost, costly),
            ] {
                let (status, message) = build_user(csv, utf8(output).as_bytes(), metadata);
                assert_eq!(status, LINDERA_STATUS_OK, "{output:?}: {message}");
                assert!(output.is_file(), "{output:?}");
            }
            // Null is the default metadata, and the metadata is what the
            // entries are built with.
            let with_null_bytes = std::fs::read(&with_null).unwrap();
            assert_eq!(with_null_bytes, std::fs::read(&with_default).unwrap());
            assert_ne!(with_null_bytes, std::fs::read(&with_a_cost).unwrap());

            // The file that was built, and the CSV, are loaded with a
            // metadata.
            for uri in [utf8(&with_null).as_bytes(), csv] {
                let (status, message, user_dictionary) = load_user(uri, default);
                assert_eq!(status, LINDERA_STATUS_OK, "{message}");
                assert!(!user_dictionary.is_null());
                // SAFETY: the user dictionary is live and freed once.
                unsafe { lindera_user_dictionary_free(user_dictionary) };
            }

            // SAFETY: the two metadata are live and freed once.
            unsafe {
                lindera_metadata_free(default);
                lindera_metadata_free(costly);
            }
        }

        #[test]
        fn a_user_dictionary_that_is_not_built_or_loaded_says_why() {
            let dir = tempfile::tempdir().unwrap();
            let output = dir.path().join("userdic.bin");
            let csv = simple_csv();
            let csv = utf8(&csv).as_bytes();
            let metadata = lindera_metadata_new();
            let not_utf8: &[u8] = &[0xff, 0xfe];

            let (status, message) =
                build_user(b"/no/such/userdic.csv", utf8(&output).as_bytes(), metadata);
            assert_eq!(status, LINDERA_STATUS_IO);
            assert!(
                message.starts_with("Failed to build user dictionary: "),
                "{status}: {message}"
            );
            assert!(!output.exists());

            let (status, message) = build_user(not_utf8, utf8(&output).as_bytes(), metadata);
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
            assert!(
                message.starts_with("input_file is not valid UTF-8"),
                "{message}"
            );
            let (status, message) = build_user(csv, not_utf8, metadata);
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
            assert!(
                message.starts_with("output_file is not valid UTF-8"),
                "{message}"
            );

            let (status, message, user_dictionary) = load_user(csv, std::ptr::null());
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
            assert_eq!(message, "metadata is null");
            assert!(user_dictionary.is_null());

            let (status, message, user_dictionary) = load_user(b"/no/such/userdic.csv", metadata);
            assert_eq!(status, LINDERA_STATUS_IO);
            assert!(
                message.starts_with("Failed to load user dictionary from '/no/such/userdic.csv': "),
                "{status}: {message}"
            );
            assert!(user_dictionary.is_null());

            // SAFETY: a null `out` is refused before the file is read; a
            // null dictionary is refused; the metadata is freed once.
            unsafe {
                let (status, message) = outcome(|error| {
                    lindera_user_dictionary_load(
                        csv.as_ptr(),
                        csv.len(),
                        metadata,
                        std::ptr::null_mut(),
                        error,
                    )
                });
                assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
                assert_eq!(message, "out is null");

                let output = utf8(&output).as_bytes();
                let (status, message) = outcome(|error| {
                    lindera_user_dictionary_build_for(
                        csv.as_ptr(),
                        csv.len(),
                        output.as_ptr(),
                        output.len(),
                        std::ptr::null(),
                        error,
                    )
                });
                assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
                assert_eq!(message, "dictionary is null");

                assert!(lindera_dictionary_metadata(std::ptr::null()).is_null());
                lindera_metadata_free(metadata);
            }
        }

        /// A CSV with one word whose context IDs lie inside the 4 x 4
        /// connection matrix of the fixture.
        const DETAILED_CSV: &str =
            "東京都,2,2,-1000,カスタム名詞,*,*,*,*,*,東京都,トウキョウト,トウキョウト\n";

        /// Builds the dictionary of the fixture into a directory, and gives
        /// its path.
        fn built(dir: &Path) -> PathBuf {
            let output = dir.join("dictionary");
            let metadata = fixture_metadata();
            let (status, message) = build(
                utf8(&fixture().join("source")).as_bytes(),
                utf8(&output).as_bytes(),
                metadata,
                None,
            );
            assert_eq!(status, LINDERA_STATUS_OK, "{message}");
            // SAFETY: the metadata is live and freed once.
            unsafe { lindera_metadata_free(metadata) };
            output
        }

        /// The files of a directory: the name and the content of each.
        fn contents(dir: &Path) -> Vec<(String, Vec<u8>)> {
            std::fs::read_dir(dir)
                .unwrap()
                .map(|entry| {
                    let entry = entry.unwrap();
                    let name = entry.file_name().into_string().unwrap();
                    (name, std::fs::read(entry.path()).unwrap())
                })
                .collect()
        }

        /// Loads a dictionary from the contents of its files; the status,
        /// the message of the error and the dictionary (null on a failure).
        fn load_files(
            files: &[(String, Vec<u8>)],
        ) -> (LinderaStatus, String, *mut LinderaDictionary) {
            let files: Vec<LinderaFile> = files
                .iter()
                .map(|(name, content)| LinderaFile {
                    name: lend(name),
                    content: content.as_ptr(),
                    content_len: content.len(),
                })
                .collect();
            let mut dictionary = std::ptr::null_mut();
            // SAFETY: the pointers and the lengths are those of live bytes.
            let (status, message) = outcome(|error| unsafe {
                lindera_dictionary_load_from_bytes(
                    files.as_ptr(),
                    files.len(),
                    &mut dictionary,
                    error,
                )
            });
            (status, message, dictionary)
        }

        /// The tokens of a text, each with its range and its details,
        /// tokenized with a dictionary and a user dictionary (null for
        /// none).
        fn tokens(
            dictionary: *const LinderaDictionary,
            user_dictionary: *const LinderaUserDictionary,
            text: &str,
        ) -> Vec<String> {
            // SAFETY: the dictionary is live, and the user dictionary is
            // null or live.
            let (dictionary, user_dictionary) = unsafe {
                (
                    (*dictionary).inner.clone(),
                    user_dictionary
                        .as_ref()
                        .map(|user_dictionary| user_dictionary.inner.clone()),
                )
            };
            CoreTokenizer::from_segmenter(Mode::Normal, dictionary, user_dictionary)
                .unwrap()
                .tokenize(text)
                .unwrap()
                .into_iter()
                .map(|token| {
                    let details: Vec<&str> = token.details().collect();
                    format!(
                        "{} {}-{} {}",
                        token.surface(),
                        token.byte_start,
                        token.byte_end,
                        details.join(",")
                    )
                })
                .collect()
        }

        #[test]
        fn a_dictionary_is_loaded_from_the_contents_of_its_files() {
            let dir = tempfile::tempdir().unwrap();
            let output = built(dir.path());
            let (status, from_directory, message) = load(utf8(&output).as_bytes());
            assert_eq!(status, LINDERA_STATUS_OK, "{message:?}");
            let expected = tokens(from_directory, std::ptr::null(), "東京都");
            assert_eq!(expected.len(), 2, "fixture assumption: {expected:?}");
            assert_eq!(
                expected[0],
                "東京 0-6 名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トウキョウ"
            );

            // With a file a published dictionary has beside those it is
            // loaded from.
            let mut files = contents(&output);
            files.insert(0, ("NOTICE.txt".to_string(), b"notice".to_vec()));
            assert_eq!(files.len(), 10);
            let (status, message, from_bytes) = load_files(&files);
            assert_eq!(status, LINDERA_STATUS_OK, "{message}");
            // The library has a copy of the contents.
            for (_, content) in &mut files {
                content.fill(0);
            }
            assert_eq!(tokens(from_bytes, std::ptr::null(), "東京都"), expected);

            // SAFETY: the dictionaries are live and freed once.
            unsafe {
                assert_eq!(
                    text(lindera_dictionary_metadata_name(from_bytes)),
                    "connection_id_mapping"
                );
                lindera_dictionary_free(from_directory);
                lindera_dictionary_free(from_bytes);
            }
        }

        #[test]
        fn a_dictionary_that_is_not_loaded_from_bytes_says_why() {
            let dir = tempfile::tempdir().unwrap();
            let files = contents(&built(dir.path()));
            assert_eq!(files.len(), 9);

            // Whichever file is missing, the message names it.
            let mut wrong = Vec::new();
            for (missing, _) in &files {
                let mut given = files.clone();
                given.retain(|(name, _)| name != missing);
                let (status, message, dictionary) = load_files(&given);
                if status != LINDERA_STATUS_DICTIONARY
                    || !message.starts_with("Failed to load dictionary from bytes: ")
                    || !message.contains(&format!("The files of the dictionary have no {missing}"))
                    || !dictionary.is_null()
                {
                    wrong.push((missing, status, message));
                }
            }
            assert!(wrong.is_empty(), "{wrong:?}");

            // A dictionary of another format version.
            let mut given = files.clone();
            for (name, content) in &mut given {
                if name == "metadata.json" {
                    let mut metadata: serde_json::Value = serde_json::from_slice(content).unwrap();
                    let version = metadata["format_version"].as_u64().unwrap();
                    metadata["format_version"] = (version + 1).into();
                    *content = serde_json::to_vec(&metadata).unwrap();
                }
            }
            let (status, message, dictionary) = load_files(&given);
            assert_eq!(status, LINDERA_STATUS_PARSE, "{message}");
            assert!(
                message.starts_with("Failed to load dictionary from bytes: ")
                    && message.contains("has format version"),
                "{message}"
            );
            assert!(dictionary.is_null());

            // SAFETY: null with a length of 0 is no file, and a null `out`
            // is refused.
            unsafe {
                let mut dictionary = std::ptr::null_mut();
                let (status, message) = outcome(|error| {
                    lindera_dictionary_load_from_bytes(std::ptr::null(), 0, &mut dictionary, error)
                });
                assert_eq!(status, LINDERA_STATUS_DICTIONARY, "{message}");
                assert!(message.contains("no metadata.json"), "{message}");
                assert!(dictionary.is_null());

                let (status, message) = outcome(|error| {
                    lindera_dictionary_load_from_bytes(std::ptr::null(), 2, &mut dictionary, error)
                });
                assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
                assert_eq!(message, "files is null with a length of 2");

                let (status, message) = outcome(|error| {
                    lindera_dictionary_load_from_bytes(
                        std::ptr::null(),
                        0,
                        std::ptr::null_mut(),
                        error,
                    )
                });
                assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
                assert_eq!(message, "out is null");
            }
        }

        /// The three ways to load a user dictionary from bytes: with a
        /// metadata, for a dictionary, and the `.bin`.
        #[derive(Clone, Copy, Debug)]
        enum From {
            Csv(*const LinderaMetadata),
            CsvFor(*const LinderaDictionary),
            Bin,
        }

        /// Loads a user dictionary from bytes; the status, the message of
        /// the error and the user dictionary (null on a failure).
        fn load_user_bytes(
            bytes: &[u8],
            from: From,
        ) -> (LinderaStatus, String, *mut LinderaUserDictionary) {
            let (ptr, len) = (bytes.as_ptr(), bytes.len());
            let mut out = std::ptr::null_mut();
            // SAFETY: the pointer and the length are those of `bytes`, and
            // the metadata and the dictionary are null or live.
            let (status, message) = outcome(|error| unsafe {
                match from {
                    From::Csv(metadata) => {
                        lindera_user_dictionary_load_from_bytes(ptr, len, metadata, &mut out, error)
                    }
                    From::CsvFor(dictionary) => lindera_user_dictionary_load_from_bytes_for(
                        ptr, len, dictionary, &mut out, error,
                    ),
                    From::Bin => {
                        lindera_user_dictionary_load_bin_from_bytes(ptr, len, &mut out, error)
                    }
                }
            });
            (status, message, out)
        }

        #[test]
        fn a_user_dictionary_is_loaded_from_bytes() {
            let dir = tempfile::tempdir().unwrap();
            let (status, dictionary, message) = load(utf8(&built(dir.path())).as_bytes());
            assert_eq!(status, LINDERA_STATUS_OK, "{message:?}");
            let metadata = fixture_metadata();

            let csv = dir.path().join("userdic.csv");
            std::fs::write(&csv, DETAILED_CSV).unwrap();
            let bin = dir.path().join("userdic.bin");
            let (status, message) =
                build_user(utf8(&csv).as_bytes(), utf8(&bin).as_bytes(), metadata);
            assert_eq!(status, LINDERA_STATUS_OK, "{message}");

            let (status, message, from_path) = load_user(utf8(&csv).as_bytes(), metadata);
            assert_eq!(status, LINDERA_STATUS_OK, "{message}");
            let expected = tokens(dictionary, from_path, "東京都");
            assert_eq!(
                expected,
                ["東京都 0-9 カスタム名詞,*,*,*,*,*,東京都,トウキョウト,トウキョウト"]
            );
            // SAFETY: the user dictionary is live and freed once.
            unsafe { lindera_user_dictionary_free(from_path) };

            for (mut bytes, from) in [
                (DETAILED_CSV.as_bytes().to_vec(), From::Csv(metadata)),
                (DETAILED_CSV.as_bytes().to_vec(), From::CsvFor(dictionary)),
                (std::fs::read(&bin).unwrap(), From::Bin),
            ] {
                let (status, message, user_dictionary) = load_user_bytes(&bytes, from);
                assert_eq!(status, LINDERA_STATUS_OK, "{from:?}: {message}");
                // The library has a copy of what it needs.
                bytes.fill(0);
                assert_eq!(
                    tokens(dictionary, user_dictionary, "東京都"),
                    expected,
                    "{from:?}"
                );
                // SAFETY: the user dictionary is live and freed once.
                unsafe { lindera_user_dictionary_free(user_dictionary) };
            }

            // The metadata is what the entries are built with: a simple
            // entry gets its default field value.
            // SAFETY: the metadata is live.
            let status = unsafe {
                lindera_metadata_set_default_field_value(
                    metadata,
                    b"-".as_ptr(),
                    1,
                    std::ptr::null_mut(),
                )
            };
            assert_eq!(status, LINDERA_STATUS_OK);
            let (status, message, user_dictionary) = load_user_bytes(
                "東京都,カスタム名詞,トウキョウト\n".as_bytes(),
                From::Csv(metadata),
            );
            assert_eq!(status, LINDERA_STATUS_OK, "{message}");
            assert_eq!(
                tokens(dictionary, user_dictionary, "東京都"),
                ["東京都 0-9 カスタム名詞,-,-,-,-,-,-,トウキョウト,-"]
            );

            // SAFETY: each handle is live and freed once.
            unsafe {
                lindera_user_dictionary_free(user_dictionary);
                lindera_metadata_free(metadata);
                lindera_dictionary_free(dictionary);
            }
        }

        #[test]
        fn a_user_dictionary_that_is_not_loaded_from_bytes_says_why() {
            const START: &str = "Failed to load user dictionary from bytes: ";

            let dir = tempfile::tempdir().unwrap();
            let (status, dictionary, message) = load(utf8(&built(dir.path())).as_bytes());
            assert_eq!(status, LINDERA_STATUS_OK, "{message:?}");
            let metadata = fixture_metadata();

            // A CSV that is not UTF-8 is the content of a file and no text
            // argument: the error is that of the path of the file.
            let mut not_utf8 = DETAILED_CSV.as_bytes().to_vec();
            not_utf8.extend_from_slice(&[0xff, 0xfe, b'\n']);
            let csv = dir.path().join("not-utf8.csv");
            std::fs::write(&csv, &not_utf8).unwrap();
            let (path_status, path_message, _) = load_user(utf8(&csv).as_bytes(), metadata);
            assert_eq!(path_status, LINDERA_STATUS_PARSE, "{path_message}");
            let (_, reason) = path_message.split_once("': ").unwrap();
            for from in [From::Csv(metadata), From::CsvFor(dictionary)] {
                let (status, message, user_dictionary) = load_user_bytes(&not_utf8, from);
                assert_eq!(status, LINDERA_STATUS_PARSE, "{from:?}: {message}");
                assert_eq!(message, format!("{START}{reason}"), "{from:?}");
                assert!(user_dictionary.is_null(), "{from:?}");
            }

            // A row outside the 4 x 4 connection matrix of the dictionary is
            // refused with its line for the dictionary, and not seen with
            // the metadata, as the functions document.
            let out_of_range = format!("{DETAILED_CSV}{}", DETAILED_CSV.replace(",2,2,", ",4,2,"));
            let (status, message, user_dictionary) =
                load_user_bytes(out_of_range.as_bytes(), From::CsvFor(dictionary));
            assert_eq!(status, LINDERA_STATUS_PARSE, "{message}");
            assert!(
                message.starts_with(START)
                    && message.contains("line 2 (surface: '東京都')")
                    && message.contains("left context id 4 is out of range"),
                "{message}"
            );
            assert!(user_dictionary.is_null());
            let (status, message, user_dictionary) =
                load_user_bytes(out_of_range.as_bytes(), From::Csv(metadata));
            assert_eq!(status, LINDERA_STATUS_OK, "{message}");
            // SAFETY: the user dictionary is live and freed once.
            unsafe { lindera_user_dictionary_free(user_dictionary) };

            // More rows of one surface than a dictionary can hold.
            for from in [From::Csv(metadata), From::CsvFor(dictionary)] {
                let (status, message, user_dictionary) =
                    load_user_bytes(DETAILED_CSV.repeat(255).as_bytes(), from);
                assert_eq!(status, LINDERA_STATUS_OK, "{from:?}: {message}");
                // SAFETY: the user dictionary is live and freed once.
                unsafe { lindera_user_dictionary_free(user_dictionary) };
                let (status, message, user_dictionary) =
                    load_user_bytes(DETAILED_CSV.repeat(256).as_bytes(), from);
                assert_eq!(status, LINDERA_STATUS_BUILD, "{from:?}: {message}");
                assert!(message.starts_with(START), "{from:?}: {message}");
                assert!(user_dictionary.is_null(), "{from:?}");
            }

            // Bytes that are not those of a `.bin`.
            for bytes in [&b""[..], DETAILED_CSV.as_bytes()] {
                let (status, message, user_dictionary) = load_user_bytes(bytes, From::Bin);
                assert_eq!(status, LINDERA_STATUS_PARSE, "{message}");
                assert!(message.starts_with(START), "{message}");
                assert!(user_dictionary.is_null());
            }

            for (from, expected) in [
                (From::Csv(std::ptr::null()), "metadata is null"),
                (From::CsvFor(std::ptr::null()), "dictionary is null"),
            ] {
                let (status, message, user_dictionary) =
                    load_user_bytes(DETAILED_CSV.as_bytes(), from);
                assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
                assert_eq!(message, expected);
                assert!(user_dictionary.is_null());
            }

            // SAFETY: a null pointer is not read, and a null `out` is
            // refused; the handles are live and freed once.
            unsafe {
                let null = std::ptr::null();
                let no_out = std::ptr::null_mut();
                let mut out = std::ptr::null_mut();
                for (message, expected) in [
                    (
                        outcome(|error| {
                            lindera_user_dictionary_load_from_bytes(
                                null, 0, metadata, no_out, error,
                            )
                        }),
                        "out is null",
                    ),
                    (
                        outcome(|error| {
                            lindera_user_dictionary_load_from_bytes_for(
                                null, 0, dictionary, no_out, error,
                            )
                        }),
                        "out is null",
                    ),
                    (
                        outcome(|error| {
                            lindera_user_dictionary_load_bin_from_bytes(null, 0, no_out, error)
                        }),
                        "out is null",
                    ),
                    (
                        outcome(|error| {
                            lindera_user_dictionary_load_from_bytes(
                                null, 3, metadata, &mut out, error,
                            )
                        }),
                        "csv is null with a length of 3",
                    ),
                    (
                        outcome(|error| {
                            lindera_user_dictionary_load_from_bytes_for(
                                null, 3, dictionary, &mut out, error,
                            )
                        }),
                        "csv is null with a length of 3",
                    ),
                    (
                        outcome(|error| {
                            lindera_user_dictionary_load_bin_from_bytes(null, 3, &mut out, error)
                        }),
                        "bytes is null with a length of 3",
                    ),
                ] {
                    assert_eq!(
                        message,
                        (LINDERA_STATUS_INVALID_ARGUMENT, expected.to_string())
                    );
                }
                assert!(out.is_null());
                lindera_metadata_free(metadata);
                lindera_dictionary_free(dictionary);
            }
        }
    }

    /// User dictionaries for IPADIC.
    #[cfg(feature = "embed-ipadic")]
    mod ipadic_user_dictionaries {
        use std::path::Path;

        use lindera::mode::Mode;
        use lindera_binding::CoreTokenizer;

        use super::super::*;
        use super::load;
        use crate::error::{LINDERA_STATUS_OK, LINDERA_STATUS_PARSE};
        use crate::metadata::{lindera_metadata_free, lindera_metadata_name};
        use crate::test_support::{outcome, text};

        /// Line 1 lies inside the 1316 x 1316 connection matrix of IPADIC;
        /// line 2 has the context IDs 60000, far outside it.
        const OUT_OF_RANGE_CSV: &str = "\
東京タワー,1288,1288,-1000,名詞,固有名詞,一般,*,*,*,東京タワー,トウキョウタワー,トウキョウタワー
東京スカイツリー,60000,60000,-1000,名詞,固有名詞,一般,*,*,*,東京スカイツリー,トウキョウスカイツリー,トウキョウスカイツリー
";

        const SIMPLE_CSV: &str = "東京スカイツリー,カスタム名詞,トウキョウスカイツリー\n";

        /// Loads IPADIC.
        fn ipadic() -> *mut LinderaDictionary {
            let (status, dictionary, message) = load(b"embedded://ipadic");
            assert_eq!(status, LINDERA_STATUS_OK, "{message:?}");
            dictionary
        }

        /// Writes a CSV into a directory, and gives its path as text.
        fn write_csv(dir: &Path, content: &str) -> String {
            let csv = dir.join("userdic.csv");
            std::fs::write(&csv, content).unwrap();
            csv.to_str().unwrap().to_string()
        }

        /// The tokens of a text, each as its surface and its first detail
        /// (`surface/detail`), tokenized with a dictionary and a user
        /// dictionary, or the message of the tokenizer that was not made.
        fn words(
            dictionary: *const LinderaDictionary,
            user_dictionary: *const LinderaUserDictionary,
            text: &str,
        ) -> Result<Vec<String>, String> {
            // SAFETY: the dictionary is live, and the user dictionary is
            // null or live.
            let (dictionary, user_dictionary) = unsafe {
                (
                    (*dictionary).inner.clone(),
                    user_dictionary
                        .as_ref()
                        .map(|user_dictionary| user_dictionary.inner.clone()),
                )
            };
            let tokenizer =
                CoreTokenizer::from_segmenter(Mode::Normal, dictionary, user_dictionary)
                    .map_err(|err| err.to_string())?;
            let tokens = tokenizer.tokenize(text).map_err(|err| err.to_string())?;
            Ok(tokens
                .into_iter()
                .map(|token| {
                    format!(
                        "{}/{}",
                        token.surface(),
                        token.detail(0).unwrap_or_default()
                    )
                })
                .collect())
        }

        #[test]
        fn a_user_dictionary_is_built_for_a_dictionary_and_checked_against_it() {
            let dir = tempfile::tempdir().unwrap();
            let dictionary = ipadic();
            let baseline = words(dictionary, std::ptr::null(), "東京スカイツリー").unwrap();
            assert!(baseline.len() > 1, "fixture assumption: {baseline:?}");

            /// Builds a user dictionary for a dictionary; the status and
            /// the message of the error.
            fn build_for(
                input_file: &str,
                output_file: &str,
                dictionary: *const LinderaDictionary,
            ) -> (LinderaStatus, String) {
                // SAFETY: the texts and the dictionary are live.
                outcome(|error| unsafe {
                    lindera_user_dictionary_build_for(
                        input_file.as_ptr(),
                        input_file.len(),
                        output_file.as_ptr(),
                        output_file.len(),
                        dictionary,
                        error,
                    )
                })
            }

            let csv = write_csv(dir.path(), SIMPLE_CSV);
            let output = dir.path().join("out").join("userdic.bin");
            let output_text = output.to_str().unwrap();
            let (status, message) = build_for(&csv, output_text, dictionary);
            assert_eq!(status, LINDERA_STATUS_OK, "{message}");
            assert!(output.is_file());

            let mut user_dictionary = std::ptr::null_mut();
            // SAFETY: the text and the dictionary are live; the user
            // dictionary is freed once.
            unsafe {
                let (status, message) = outcome(|error| {
                    lindera_user_dictionary_load_for(
                        output_text.as_ptr(),
                        output_text.len(),
                        dictionary,
                        &mut user_dictionary,
                        error,
                    )
                });
                assert_eq!(status, LINDERA_STATUS_OK, "{message}");
                assert_eq!(
                    words(dictionary, user_dictionary, "東京スカイツリー").unwrap(),
                    ["東京スカイツリー/カスタム名詞"]
                );
                lindera_user_dictionary_free(user_dictionary);
            }

            // A row the dictionary cannot hold fails the build, with its
            // line and its surface, and no file is written.
            let csv = write_csv(dir.path(), OUT_OF_RANGE_CSV);
            let output = dir.path().join("out-of-range.bin");
            let (status, message) = build_for(&csv, output.to_str().unwrap(), dictionary);
            assert_eq!(status, LINDERA_STATUS_PARSE);
            assert!(
                message.starts_with("Failed to build user dictionary: "),
                "{status}: {message}"
            );
            assert!(
                message.contains("line 2 (surface: '東京スカイツリー')"),
                "{message}"
            );
            assert!(!output.exists());

            // SAFETY: the dictionary is live and freed once.
            unsafe { lindera_dictionary_free(dictionary) };
        }

        #[test]
        fn the_metadata_of_a_dictionary_loads_a_user_dictionary_without_the_check() {
            let dir = tempfile::tempdir().unwrap();
            let dictionary = ipadic();
            // SAFETY: the dictionary is live.
            let metadata = unsafe { lindera_dictionary_metadata(dictionary) };
            assert!(!metadata.is_null());
            // SAFETY: the metadata is live.
            assert_eq!(text(unsafe { lindera_metadata_name(metadata) }), "ipadic");

            /// Loads a user dictionary with a metadata; the status, the
            /// message of the error and the user dictionary.
            fn load_with(
                uri: &str,
                metadata: *const LinderaMetadata,
            ) -> (LinderaStatus, String, *mut LinderaUserDictionary) {
                let mut user_dictionary = std::ptr::null_mut();
                // SAFETY: the text and the metadata are live.
                let (status, message) = outcome(|error| unsafe {
                    lindera_user_dictionary_load(
                        uri.as_ptr(),
                        uri.len(),
                        metadata,
                        &mut user_dictionary,
                        error,
                    )
                });
                (status, message, user_dictionary)
            }

            let csv = write_csv(dir.path(), SIMPLE_CSV);
            let (status, message, user_dictionary) = load_with(&csv, metadata);
            assert_eq!(status, LINDERA_STATUS_OK, "{message}");
            assert_eq!(
                words(dictionary, user_dictionary, "東京スカイツリー").unwrap(),
                ["東京スカイツリー/カスタム名詞"]
            );
            // SAFETY: the user dictionary is live and freed once.
            unsafe { lindera_user_dictionary_free(user_dictionary) };

            // The row outside the matrix is not seen here, as the function
            // documents: the tokenizer refuses the user dictionary.
            let csv = write_csv(dir.path(), OUT_OF_RANGE_CSV);
            let (status, message, user_dictionary) = load_with(&csv, metadata);
            assert_eq!(status, LINDERA_STATUS_OK, "{message}");
            let refused = words(dictionary, user_dictionary, "東京スカイツリー").unwrap_err();
            assert!(refused.contains("60000"), "{refused}");

            // SAFETY: each handle is live and freed once.
            unsafe {
                lindera_user_dictionary_free(user_dictionary);
                lindera_metadata_free(metadata);
                lindera_dictionary_free(dictionary);
            }
        }
    }
}
