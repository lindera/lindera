//! The metadata of a dictionary: its name, its encoding, the values a simple
//! user dictionary entry gets, and its two schemas.

use lindera::dictionary::Metadata;
use lindera_binding::{CoreError, CoreMetadata, CoreResult, ErrorKind};

use crate::error::{LinderaError, LinderaStatus};
use crate::schema::{LinderaSchema, schema_ref};
use crate::string::{LinderaStr, text_arg};

/// The metadata of a dictionary: what its `metadata.json` holds.
/// `lindera_metadata_new` makes one with the default values,
/// `lindera_metadata_from_json_file` reads one, `lindera_dictionary_metadata`
/// copies that of a loaded dictionary, and `lindera_metadata_free` frees it.
///
/// A metadata keeps the settings of a `metadata.json` that have no function
/// here (the left-space penalty rules, the relabelling of the context IDs,
/// the formats of the files), so a dictionary built with a metadata that was
/// read from a file is built as `lindera dictionary build` builds it.
pub struct LinderaMetadata {
    /// The metadata of lindera-binding.
    inner: CoreMetadata,
    /// The left-space penalty rules of `inner` as JSON, which
    /// `lindera_metadata_space_penalty_json` lends. No function changes the
    /// rules, so the text is made once.
    space_penalty_json: Option<String>,
}

impl LinderaMetadata {
    /// Wraps a metadata of lindera-binding.
    ///
    /// # Arguments
    ///
    /// * `inner` - The metadata.
    ///
    /// # Returns
    ///
    /// The handle, with the JSON of the left-space penalty rules, if the
    /// metadata has some.
    pub(crate) fn new(inner: CoreMetadata) -> Self {
        let space_penalty_json = inner.space_penalty_json();
        Self {
            inner,
            space_penalty_json,
        }
    }

    /// The metadata as lindera takes it, to load or to build a dictionary.
    ///
    /// # Returns
    ///
    /// A copy of the metadata, as a metadata of lindera.
    pub(crate) fn to_lindera(&self) -> Metadata {
        self.inner.clone().into()
    }
}

/// Borrows the metadata behind a pointer.
///
/// # Arguments
///
/// * `metadata` - The pointer a caller passed.
///
/// # Returns
///
/// The metadata, or an invalid-argument error for null.
///
/// # Safety
///
/// `metadata` is null or a metadata that was not freed.
pub(crate) unsafe fn metadata_ref<'a>(
    metadata: *const LinderaMetadata,
) -> CoreResult<&'a LinderaMetadata> {
    // SAFETY: by the contract of this function.
    unsafe { metadata.as_ref() }.ok_or_else(|| CoreError::invalid_argument("metadata is null"))
}

/// Borrows the metadata behind a pointer, to change it.
///
/// # Arguments
///
/// * `metadata` - The pointer a caller passed.
///
/// # Returns
///
/// The metadata, or an invalid-argument error for null.
///
/// # Safety
///
/// `metadata` is null or a metadata that was not freed, which no other call
/// uses while the result is.
unsafe fn metadata_mut<'a>(metadata: *mut LinderaMetadata) -> CoreResult<&'a mut LinderaMetadata> {
    // SAFETY: by the contract of this function.
    unsafe { metadata.as_mut() }.ok_or_else(|| CoreError::invalid_argument("metadata is null"))
}

/// Makes a metadata with the default values: the name `default`, the
/// encoding `UTF-8`, a default word cost of -10000, default context IDs of
/// 1288, a default field value of `*`, the two flags off, the default
/// schema (`lindera_schema_default`) for the dictionary and the schema
/// `surface`, `reading`, `pronunciation` for the user dictionary. Null when
/// the library panics.
#[unsafe(no_mangle)]
pub extern "C" fn lindera_metadata_new() -> *mut LinderaMetadata {
    guard_or!(std::ptr::null_mut(), {
        Box::into_raw(Box::new(LinderaMetadata::new(
            CoreMetadata::create_default(),
        )))
    })
}

/// Reads a metadata from a JSON file, such as the `metadata.json` of a
/// dictionary, and stores it in `out`.
///
/// `path` is `path_len` bytes of UTF-8. Fails with
/// `LINDERA_STATUS_INVALID_ARGUMENT` when `out` is null or `path` is not
/// UTF-8, with `LINDERA_STATUS_IO` when the file cannot be read, and with
/// `LINDERA_STATUS_PARSE` when it is not the JSON of a metadata.
///
/// # Safety
///
/// `path` is null with a `path_len` of 0, or points to `path_len` readable
/// bytes. `out` and `error` are null or pointers the function may write a
/// pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_metadata_from_json_file(
    path: *const u8,
    path_len: usize,
    out: *mut *mut LinderaMetadata,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        if out.is_null() {
            return Err(CoreError::invalid_argument("out is null"));
        }
        // SAFETY: by the contract of this function.
        let path = unsafe { text_arg("path", path, path_len) }?;
        let json = std::fs::read_to_string(path).map_err(|err| {
            CoreError::new(
                ErrorKind::Io,
                format!("Failed to load metadata from '{path}': {err}"),
            )
        })?;
        let metadata: Metadata = serde_json::from_str(&json).map_err(|err| {
            CoreError::new(
                ErrorKind::Parse,
                format!("Failed to load metadata from '{path}': {err}"),
            )
        })?;
        let metadata = LinderaMetadata::new(CoreMetadata::from(metadata));
        // SAFETY: `out` is not null and, by the contract of this function,
        // may be written through.
        unsafe { *out = Box::into_raw(Box::new(metadata)) };
        Ok(())
    })
}

/// Frees a metadata. Null does nothing.
///
/// # Safety
///
/// `metadata` is null or a metadata a function of this library gave, which
/// was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_metadata_free(metadata: *mut LinderaMetadata) {
    guard_or!((), {
        if !metadata.is_null() {
            // SAFETY: by the contract of this function, `metadata` came from
            // `Box::into_raw` and was not freed.
            drop(unsafe { Box::from_raw(metadata) });
        }
    })
}

/// The name of the dictionary. It is valid until the name is set again or
/// the metadata is freed. No string for null.
///
/// # Safety
///
/// `metadata` is null or a metadata that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_metadata_name(metadata: *const LinderaMetadata) -> LinderaStr {
    guard_or!(LinderaStr::NONE, {
        // SAFETY: by the contract of this function.
        unsafe { metadata.as_ref() }.map_or(LinderaStr::NONE, |metadata| {
            LinderaStr::borrow(&metadata.inner.name)
        })
    })
}

/// Sets the name of the dictionary. `name` is `name_len` bytes of UTF-8.
///
/// # Safety
///
/// `metadata` is null or a metadata that was not freed. `name` is null with
/// a `name_len` of 0, or points to `name_len` readable bytes. `error` is
/// null or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_metadata_set_name(
    metadata: *mut LinderaMetadata,
    name: *const u8,
    name_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let metadata = unsafe { metadata_mut(metadata) }?;
        // SAFETY: by the contract of this function.
        let name = unsafe { text_arg("name", name, name_len) }?;
        metadata.inner.name = name.to_string();
        Ok(())
    })
}

/// The character encoding of the source files of the dictionary (for
/// example `"UTF-8"` or `"EUC-JP"`). It is valid until the encoding is set
/// again or the metadata is freed. No string for null.
///
/// # Safety
///
/// `metadata` is null or a metadata that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_metadata_encoding(metadata: *const LinderaMetadata) -> LinderaStr {
    guard_or!(LinderaStr::NONE, {
        // SAFETY: by the contract of this function.
        unsafe { metadata.as_ref() }.map_or(LinderaStr::NONE, |metadata| {
            LinderaStr::borrow(&metadata.inner.encoding)
        })
    })
}

/// Sets the character encoding of the source files of the dictionary.
/// `encoding` is `encoding_len` bytes of UTF-8. A name that is no encoding
/// fails when a dictionary is built with the metadata.
///
/// # Safety
///
/// `metadata` is null or a metadata that was not freed. `encoding` is null
/// with an `encoding_len` of 0, or points to `encoding_len` readable bytes.
/// `error` is null or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_metadata_set_encoding(
    metadata: *mut LinderaMetadata,
    encoding: *const u8,
    encoding_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let metadata = unsafe { metadata_mut(metadata) }?;
        // SAFETY: by the contract of this function.
        let encoding = unsafe { text_arg("encoding", encoding, encoding_len) }?;
        metadata.inner.encoding = encoding.to_string();
        Ok(())
    })
}

/// The cost of an entry of a user dictionary that gives none (a simple
/// entry). 0 for null.
///
/// # Safety
///
/// `metadata` is null or a metadata that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_metadata_default_word_cost(
    metadata: *const LinderaMetadata,
) -> i16 {
    guard_or!(0, {
        // SAFETY: by the contract of this function.
        unsafe { metadata.as_ref() }.map_or(0, |metadata| metadata.inner.default_word_cost)
    })
}

/// Sets the cost of an entry of a user dictionary that gives none.
///
/// # Safety
///
/// `metadata` is null or a metadata that was not freed. `error` is null or
/// a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_metadata_set_default_word_cost(
    metadata: *mut LinderaMetadata,
    cost: i16,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { metadata_mut(metadata) }?.inner.default_word_cost = cost;
        Ok(())
    })
}

/// The left context ID of an entry of a user dictionary that gives none. 0
/// for null.
///
/// # Safety
///
/// `metadata` is null or a metadata that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_metadata_default_left_context_id(
    metadata: *const LinderaMetadata,
) -> u16 {
    guard_or!(0, {
        // SAFETY: by the contract of this function.
        unsafe { metadata.as_ref() }.map_or(0, |metadata| metadata.inner.default_left_context_id)
    })
}

/// Sets the left context ID of an entry of a user dictionary that gives
/// none.
///
/// # Safety
///
/// `metadata` is null or a metadata that was not freed. `error` is null or
/// a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_metadata_set_default_left_context_id(
    metadata: *mut LinderaMetadata,
    id: u16,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { metadata_mut(metadata) }?
            .inner
            .default_left_context_id = id;
        Ok(())
    })
}

/// The right context ID of an entry of a user dictionary that gives none. 0
/// for null.
///
/// # Safety
///
/// `metadata` is null or a metadata that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_metadata_default_right_context_id(
    metadata: *const LinderaMetadata,
) -> u16 {
    guard_or!(0, {
        // SAFETY: by the contract of this function.
        unsafe { metadata.as_ref() }.map_or(0, |metadata| metadata.inner.default_right_context_id)
    })
}

/// Sets the right context ID of an entry of a user dictionary that gives
/// none.
///
/// # Safety
///
/// `metadata` is null or a metadata that was not freed. `error` is null or
/// a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_metadata_set_default_right_context_id(
    metadata: *mut LinderaMetadata,
    id: u16,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { metadata_mut(metadata) }?
            .inner
            .default_right_context_id = id;
        Ok(())
    })
}

/// The value of the fields a simple entry of a user dictionary lacks (`*`
/// by default). It is valid until the value is set again or the metadata is
/// freed. No string for null.
///
/// # Safety
///
/// `metadata` is null or a metadata that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_metadata_default_field_value(
    metadata: *const LinderaMetadata,
) -> LinderaStr {
    guard_or!(LinderaStr::NONE, {
        // SAFETY: by the contract of this function.
        unsafe { metadata.as_ref() }.map_or(LinderaStr::NONE, |metadata| {
            LinderaStr::borrow(&metadata.inner.default_field_value)
        })
    })
}

/// Sets the value of the fields a simple entry of a user dictionary lacks.
/// `value` is `value_len` bytes of UTF-8.
///
/// # Safety
///
/// `metadata` is null or a metadata that was not freed. `value` is null
/// with a `value_len` of 0, or points to `value_len` readable bytes. `error`
/// is null or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_metadata_set_default_field_value(
    metadata: *mut LinderaMetadata,
    value: *const u8,
    value_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let metadata = unsafe { metadata_mut(metadata) }?;
        // SAFETY: by the contract of this function.
        let value = unsafe { text_arg("value", value, value_len) }?;
        metadata.inner.default_field_value = value.to_string();
        Ok(())
    })
}

/// Whether the rows of the CSV files may have a varying number of columns.
/// `false` for null.
///
/// # Safety
///
/// `metadata` is null or a metadata that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_metadata_flexible_csv(metadata: *const LinderaMetadata) -> bool {
    guard_or!(false, {
        // SAFETY: by the contract of this function.
        unsafe { metadata.as_ref() }.is_some_and(|metadata| metadata.inner.flexible_csv)
    })
}

/// Sets whether the rows of the CSV files may have a varying number of
/// columns.
///
/// # Safety
///
/// `metadata` is null or a metadata that was not freed. `error` is null or
/// a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_metadata_set_flexible_csv(
    metadata: *mut LinderaMetadata,
    flexible_csv: bool,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { metadata_mut(metadata) }?.inner.flexible_csv = flexible_csv;
        Ok(())
    })
}

/// Whether a build skips the rows with an invalid cost or context ID (one
/// that is no number, or a context ID outside the connection matrix),
/// instead of failing. `false` for null.
///
/// # Safety
///
/// `metadata` is null or a metadata that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_metadata_skip_invalid_cost_or_id(
    metadata: *const LinderaMetadata,
) -> bool {
    guard_or!(false, {
        // SAFETY: by the contract of this function.
        unsafe { metadata.as_ref() }.is_some_and(|metadata| metadata.inner.skip_invalid_cost_or_id)
    })
}

/// Sets whether a build skips the rows with an invalid cost or context ID,
/// instead of failing.
///
/// # Safety
///
/// `metadata` is null or a metadata that was not freed. `error` is null or
/// a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_metadata_set_skip_invalid_cost_or_id(
    metadata: *mut LinderaMetadata,
    skip_invalid_cost_or_id: bool,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { metadata_mut(metadata) }?
            .inner
            .skip_invalid_cost_or_id = skip_invalid_cost_or_id;
        Ok(())
    })
}

/// A copy of the schema of the dictionary: the fields of the rows of its
/// lexicons. The caller frees it with `lindera_schema_free`. Null for null.
///
/// # Safety
///
/// `metadata` is null or a metadata that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_metadata_dictionary_schema(
    metadata: *const LinderaMetadata,
) -> *mut LinderaSchema {
    guard_or!(std::ptr::null_mut(), {
        // SAFETY: by the contract of this function.
        unsafe { metadata.as_ref() }.map_or(std::ptr::null_mut(), |metadata| {
            Box::into_raw(Box::new(LinderaSchema::new(
                metadata.inner.dictionary_schema.clone(),
            )))
        })
    })
}

/// Sets the schema of the dictionary. The metadata copies the schema.
///
/// # Safety
///
/// `metadata` is null or a metadata that was not freed. `schema` is null or
/// a schema that was not freed. `error` is null or a pointer the function
/// may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_metadata_set_dictionary_schema(
    metadata: *mut LinderaMetadata,
    schema: *const LinderaSchema,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let metadata = unsafe { metadata_mut(metadata) }?;
        // SAFETY: by the contract of this function.
        let schema = unsafe { schema_ref(schema) }?;
        metadata.inner.dictionary_schema = schema.inner().clone();
        Ok(())
    })
}

/// A copy of the schema of the user dictionaries: the fields of a simple
/// entry of a CSV. The caller frees it with `lindera_schema_free`. Null for
/// null.
///
/// # Safety
///
/// `metadata` is null or a metadata that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_metadata_user_dictionary_schema(
    metadata: *const LinderaMetadata,
) -> *mut LinderaSchema {
    guard_or!(std::ptr::null_mut(), {
        // SAFETY: by the contract of this function.
        unsafe { metadata.as_ref() }.map_or(std::ptr::null_mut(), |metadata| {
            Box::into_raw(Box::new(LinderaSchema::new(
                metadata.inner.user_dictionary_schema.clone(),
            )))
        })
    })
}

/// Sets the schema of the user dictionaries. The metadata copies the
/// schema.
///
/// # Safety
///
/// `metadata` is null or a metadata that was not freed. `schema` is null or
/// a schema that was not freed. `error` is null or a pointer the function
/// may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_metadata_set_user_dictionary_schema(
    metadata: *mut LinderaMetadata,
    schema: *const LinderaSchema,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let metadata = unsafe { metadata_mut(metadata) }?;
        // SAFETY: by the contract of this function.
        let schema = unsafe { schema_ref(schema) }?;
        metadata.inner.user_dictionary_schema = schema.inner().clone();
        Ok(())
    })
}

/// The left-space penalty rules the dictionary ships (those of ko-dic, for
/// one), as JSON text such as `{"rules":[{"pos":["JKS"],"cost":6000}]}`:
/// what `lindera_tokenizer_builder_set_space_penalty` takes. It is valid
/// until the metadata is freed. No string for null and for a metadata
/// without rules.
///
/// # Safety
///
/// `metadata` is null or a metadata that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_metadata_space_penalty_json(
    metadata: *const LinderaMetadata,
) -> LinderaStr {
    guard_or!(LinderaStr::NONE, {
        // SAFETY: by the contract of this function.
        unsafe { metadata.as_ref() }
            .and_then(|metadata| metadata.space_penalty_json.as_deref())
            .map_or(LinderaStr::NONE, LinderaStr::borrow)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::{
        LINDERA_STATUS_INVALID_ARGUMENT, LINDERA_STATUS_IO, LINDERA_STATUS_OK, LINDERA_STATUS_PARSE,
    };
    use crate::schema::{lindera_schema_fields, lindera_schema_free, lindera_schema_new};
    use crate::test_support::{lend, outcome, text, texts};

    /// The eight values of a metadata that are no schema, in the order of
    /// its functions.
    type Values = (
        &'static str,
        &'static str,
        i16,
        u16,
        u16,
        &'static str,
        bool,
        bool,
    );

    /// Reads the eight values of a live metadata.
    fn values(metadata: *const LinderaMetadata) -> Values {
        // SAFETY: `metadata` is a live metadata.
        unsafe {
            (
                text(lindera_metadata_name(metadata)),
                text(lindera_metadata_encoding(metadata)),
                lindera_metadata_default_word_cost(metadata),
                lindera_metadata_default_left_context_id(metadata),
                lindera_metadata_default_right_context_id(metadata),
                text(lindera_metadata_default_field_value(metadata)),
                lindera_metadata_flexible_csv(metadata),
                lindera_metadata_skip_invalid_cost_or_id(metadata),
            )
        }
    }

    /// The fields of the two schemas of a live metadata: those of the
    /// dictionary, then those of the user dictionaries.
    fn schemas(metadata: *const LinderaMetadata) -> (Vec<String>, Vec<String>) {
        /// Reads the fields of a copy of a schema, and frees the copy.
        fn fields(schema: *mut LinderaSchema) -> Vec<String> {
            assert!(!schema.is_null());
            // SAFETY: the schema is live, read and then freed once.
            unsafe {
                let fields = texts(lindera_schema_fields(schema))
                    .into_iter()
                    .map(String::from)
                    .collect();
                lindera_schema_free(schema);
                fields
            }
        }
        // SAFETY: `metadata` is a live metadata.
        unsafe {
            (
                fields(lindera_metadata_dictionary_schema(metadata)),
                fields(lindera_metadata_user_dictionary_schema(metadata)),
            )
        }
    }

    /// Makes a schema of the given names.
    fn schema_of(names: &[&str]) -> *mut LinderaSchema {
        let fields: Vec<LinderaStr> = names.iter().map(|name| lend(name)).collect();
        let mut schema = std::ptr::null_mut();
        // SAFETY: the array and its strings are live during the call.
        let (status, message) = outcome(|error| unsafe {
            lindera_schema_new(fields.as_ptr(), fields.len(), &mut schema, error)
        });
        assert_eq!(status, LINDERA_STATUS_OK, "{message}");
        schema
    }

    /// Reads a metadata from a file; the status, the message of the error
    /// and the metadata (null on a failure).
    fn from_json_file(path: &[u8]) -> (LinderaStatus, String, *mut LinderaMetadata) {
        let mut metadata = std::ptr::null_mut();
        // SAFETY: the pointer and the length are those of `path`.
        let (status, message) = outcome(|error| unsafe {
            lindera_metadata_from_json_file(path.as_ptr(), path.len(), &mut metadata, error)
        });
        (status, message, metadata)
    }

    #[test]
    fn a_new_metadata_has_the_default_values() {
        let metadata = lindera_metadata_new();
        assert!(!metadata.is_null());
        assert_eq!(
            values(metadata),
            ("default", "UTF-8", -10000, 1288, 1288, "*", false, false)
        );
        // The values of lindera-binding, so that a change of its defaults
        // shows.
        let default = CoreMetadata::create_default();
        assert_eq!(
            values(metadata),
            (
                default.name.as_str(),
                default.encoding.as_str(),
                default.default_word_cost,
                default.default_left_context_id,
                default.default_right_context_id,
                default.default_field_value.as_str(),
                default.flexible_csv,
                default.skip_invalid_cost_or_id,
            )
        );
        let (dictionary, user_dictionary) = schemas(metadata);
        assert_eq!(dictionary, default.dictionary_schema.fields());
        assert_eq!(dictionary.len(), 13);
        assert_eq!(user_dictionary, ["surface", "reading", "pronunciation"]);
        // SAFETY: the metadata is live and freed once; null is allowed.
        unsafe {
            assert!(lindera_metadata_space_penalty_json(metadata).ptr.is_null());
            lindera_metadata_free(metadata);
            lindera_metadata_free(std::ptr::null_mut());
        }
    }

    #[test]
    fn each_setter_sets_its_own_value() {
        let metadata = lindera_metadata_new();
        let null = std::ptr::null_mut();
        // The texts are dropped after they are set: the metadata copies
        // them.
        let name = String::from("辞書");
        let encoding = String::from("EUC-JP");
        let value = String::from("N/A");
        // SAFETY: the metadata is live and freed once; the texts are live
        // during the calls that read them.
        unsafe {
            assert_eq!(
                lindera_metadata_set_name(metadata, name.as_ptr(), name.len(), null),
                LINDERA_STATUS_OK
            );
            drop(name);
            assert_eq!(
                values(metadata),
                ("辞書", "UTF-8", -10000, 1288, 1288, "*", false, false)
            );
            assert_eq!(
                lindera_metadata_set_encoding(metadata, encoding.as_ptr(), encoding.len(), null),
                LINDERA_STATUS_OK
            );
            drop(encoding);
            assert_eq!(
                values(metadata),
                ("辞書", "EUC-JP", -10000, 1288, 1288, "*", false, false)
            );
            assert_eq!(
                lindera_metadata_set_default_word_cost(metadata, -5000, null),
                LINDERA_STATUS_OK
            );
            assert_eq!(
                values(metadata),
                ("辞書", "EUC-JP", -5000, 1288, 1288, "*", false, false)
            );
            assert_eq!(
                lindera_metadata_set_default_left_context_id(metadata, 100, null),
                LINDERA_STATUS_OK
            );
            assert_eq!(
                values(metadata),
                ("辞書", "EUC-JP", -5000, 100, 1288, "*", false, false)
            );
            assert_eq!(
                lindera_metadata_set_default_right_context_id(metadata, 200, null),
                LINDERA_STATUS_OK
            );
            assert_eq!(
                values(metadata),
                ("辞書", "EUC-JP", -5000, 100, 200, "*", false, false)
            );
            assert_eq!(
                lindera_metadata_set_default_field_value(
                    metadata,
                    value.as_ptr(),
                    value.len(),
                    null
                ),
                LINDERA_STATUS_OK
            );
            drop(value);
            assert_eq!(
                values(metadata),
                ("辞書", "EUC-JP", -5000, 100, 200, "N/A", false, false)
            );
            assert_eq!(
                lindera_metadata_set_flexible_csv(metadata, true, null),
                LINDERA_STATUS_OK
            );
            assert_eq!(
                values(metadata),
                ("辞書", "EUC-JP", -5000, 100, 200, "N/A", true, false)
            );
            assert_eq!(
                lindera_metadata_set_skip_invalid_cost_or_id(metadata, true, null),
                LINDERA_STATUS_OK
            );
            assert_eq!(
                values(metadata),
                ("辞書", "EUC-JP", -5000, 100, 200, "N/A", true, true)
            );
            assert_eq!(
                lindera_metadata_set_flexible_csv(metadata, false, null),
                LINDERA_STATUS_OK
            );
            assert_eq!(
                values(metadata),
                ("辞書", "EUC-JP", -5000, 100, 200, "N/A", false, true)
            );
            // The empty text is a value too.
            assert_eq!(
                lindera_metadata_set_default_field_value(metadata, std::ptr::null(), 0, null),
                LINDERA_STATUS_OK
            );
            assert_eq!(lindera_metadata_default_field_value(metadata).len, 0);

            // What a dictionary is built with has the values that were set.
            let built_with = (*metadata).to_lindera();
            assert_eq!(built_with.name, "辞書");
            assert_eq!(built_with.encoding, "EUC-JP");
            assert_eq!(built_with.default_word_cost, -5000);
            assert_eq!(built_with.default_left_context_id, 100);
            assert_eq!(built_with.default_right_context_id, 200);
            assert_eq!(built_with.default_field_value, "");
            assert!(!built_with.flexible_csv);
            assert!(built_with.skip_invalid_cost_or_id);

            lindera_metadata_free(metadata);
        }
    }

    #[test]
    fn the_schemas_are_copied_in_and_out() {
        let metadata = lindera_metadata_new();
        let (default_dictionary, default_user_dictionary) = schemas(metadata);

        let dictionary_schema = schema_of(&[
            "surface",
            "left_context_id",
            "right_context_id",
            "cost",
            "pos",
        ]);
        let user_dictionary_schema = schema_of(&["surface", "pos"]);
        // SAFETY: the metadata and the schemas are live, and each is freed
        // once.
        unsafe {
            // A copy that was read before does not follow the metadata.
            let before = lindera_metadata_dictionary_schema(metadata);

            let (status, message) = outcome(|error| {
                lindera_metadata_set_dictionary_schema(metadata, dictionary_schema, error)
            });
            assert_eq!(status, LINDERA_STATUS_OK, "{message}");
            // The metadata has a copy: the schema may be freed.
            lindera_schema_free(dictionary_schema);
            let (dictionary, user_dictionary) = schemas(metadata);
            assert_eq!(
                dictionary,
                [
                    "surface",
                    "left_context_id",
                    "right_context_id",
                    "cost",
                    "pos"
                ]
            );
            assert_eq!(user_dictionary, default_user_dictionary);
            assert_eq!(texts(lindera_schema_fields(before)), default_dictionary);
            lindera_schema_free(before);

            let (status, message) = outcome(|error| {
                lindera_metadata_set_user_dictionary_schema(metadata, user_dictionary_schema, error)
            });
            assert_eq!(status, LINDERA_STATUS_OK, "{message}");
            lindera_schema_free(user_dictionary_schema);
            let (dictionary, user_dictionary) = schemas(metadata);
            assert_eq!(dictionary.len(), 5);
            assert_eq!(user_dictionary, ["surface", "pos"]);

            // What a dictionary is built with has the two schemas.
            let built_with = (*metadata).to_lindera();
            assert_eq!(built_with.dictionary_schema.get_all_fields().len(), 5);
            assert_eq!(
                built_with.user_dictionary_schema.get_all_fields(),
                ["surface", "pos"]
            );

            for set in [
                lindera_metadata_set_dictionary_schema,
                lindera_metadata_set_user_dictionary_schema,
            ] {
                let (status, message) = outcome(|error| set(metadata, std::ptr::null(), error));
                assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
                assert_eq!(message, "schema is null");
            }
            assert_eq!(schemas(metadata).1, ["surface", "pos"]);

            lindera_metadata_free(metadata);
        }
    }

    #[test]
    fn the_setters_refuse_null_and_text_that_is_not_utf8() {
        let null: *mut LinderaMetadata = std::ptr::null_mut();
        let text = b"x";
        let schema = schema_of(&["surface"]);
        // SAFETY: null is refused by every setter before anything is read.
        let statuses = unsafe {
            [
                outcome(|error| lindera_metadata_set_name(null, text.as_ptr(), 1, error)),
                outcome(|error| lindera_metadata_set_encoding(null, text.as_ptr(), 1, error)),
                outcome(|error| lindera_metadata_set_default_word_cost(null, 1, error)),
                outcome(|error| lindera_metadata_set_default_left_context_id(null, 1, error)),
                outcome(|error| lindera_metadata_set_default_right_context_id(null, 1, error)),
                outcome(|error| {
                    lindera_metadata_set_default_field_value(null, text.as_ptr(), 1, error)
                }),
                outcome(|error| lindera_metadata_set_flexible_csv(null, true, error)),
                outcome(|error| lindera_metadata_set_skip_invalid_cost_or_id(null, true, error)),
                outcome(|error| lindera_metadata_set_dictionary_schema(null, schema, error)),
                outcome(|error| lindera_metadata_set_user_dictionary_schema(null, schema, error)),
            ]
        };
        for (index, (status, message)) in statuses.into_iter().enumerate() {
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT, "setter {index}");
            assert_eq!(message, "metadata is null", "setter {index}");
        }
        // SAFETY: the schema is live and freed once.
        unsafe { lindera_schema_free(schema) };

        let metadata = lindera_metadata_new();
        let not_utf8 = [0xe8u8, 0xaa];
        // SAFETY: the metadata is live and freed once; the bytes are live.
        unsafe {
            let (status, message) = outcome(|error| {
                lindera_metadata_set_name(metadata, not_utf8.as_ptr(), not_utf8.len(), error)
            });
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
            assert!(message.starts_with("name is not valid UTF-8"), "{message}");
            let (status, message) = outcome(|error| {
                lindera_metadata_set_encoding(metadata, not_utf8.as_ptr(), not_utf8.len(), error)
            });
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
            assert!(
                message.starts_with("encoding is not valid UTF-8"),
                "{message}"
            );
            let (status, message) = outcome(|error| {
                lindera_metadata_set_default_field_value(
                    metadata,
                    not_utf8.as_ptr(),
                    not_utf8.len(),
                    error,
                )
            });
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
            assert!(message.starts_with("value is not valid UTF-8"), "{message}");
            // A setter that fails leaves the metadata as it was.
            assert_eq!(
                values(metadata),
                ("default", "UTF-8", -10000, 1288, 1288, "*", false, false)
            );
            lindera_metadata_free(metadata);
        }
    }

    #[test]
    fn the_readers_give_nothing_for_null() {
        let metadata: *const LinderaMetadata = std::ptr::null();
        // SAFETY: null is allowed by every reader.
        unsafe {
            assert!(lindera_metadata_name(metadata).ptr.is_null());
            assert!(lindera_metadata_encoding(metadata).ptr.is_null());
            assert_eq!(lindera_metadata_default_word_cost(metadata), 0);
            assert_eq!(lindera_metadata_default_left_context_id(metadata), 0);
            assert_eq!(lindera_metadata_default_right_context_id(metadata), 0);
            assert!(lindera_metadata_default_field_value(metadata).ptr.is_null());
            assert!(!lindera_metadata_flexible_csv(metadata));
            assert!(!lindera_metadata_skip_invalid_cost_or_id(metadata));
            assert!(lindera_metadata_dictionary_schema(metadata).is_null());
            assert!(lindera_metadata_user_dictionary_schema(metadata).is_null());
            assert!(lindera_metadata_space_penalty_json(metadata).ptr.is_null());
        }
    }

    // The tests below read files, which Miri does not do in its isolation.

    #[test]
    #[cfg_attr(miri, ignore)]
    fn a_metadata_is_read_from_a_json_file() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../resources/connection_id_mapping/metadata.json"
        );
        let (status, message, metadata) = from_json_file(path.as_bytes());
        assert_eq!(status, LINDERA_STATUS_OK, "{message}");
        assert_eq!(
            values(metadata),
            (
                "connection_id_mapping",
                "UTF-8",
                -10000,
                0,
                0,
                "*",
                false,
                false
            )
        );
        let (dictionary, user_dictionary) = schemas(metadata);
        assert_eq!(dictionary.len(), 13);
        assert_eq!(dictionary[4], "part_of_speech");
        assert_eq!(user_dictionary, ["surface", "part_of_speech", "reading"]);
        // SAFETY: the metadata is live and freed once.
        unsafe {
            // A setting of the file that has no function here is kept for
            // the build.
            assert!((*metadata).to_lindera().connection_id_mapping);
            assert!(lindera_metadata_space_penalty_json(metadata).ptr.is_null());
            lindera_metadata_free(metadata);
        }
    }

    #[test]
    #[cfg_attr(miri, ignore)]
    fn the_space_penalty_rules_of_a_file_are_lent_as_json() {
        // The metadata of ko-dic ships left-space penalty rules.
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../lindera-ko-dic/metadata.json"
        );
        let (status, message, metadata) = from_json_file(path.as_bytes());
        assert_eq!(status, LINDERA_STATUS_OK, "{message}");
        // SAFETY: the metadata is live and freed once.
        unsafe {
            let json = text(lindera_metadata_space_penalty_json(metadata));
            let rules: serde_json::Value = serde_json::from_str(json).unwrap();
            assert!(rules["rules"].is_array(), "{json}");
            assert!(json.contains("JKS"), "{json}");
            // The rules a dictionary is built with are those of the file.
            let built_with = (*metadata).to_lindera();
            assert_eq!(
                serde_json::to_value(built_with.space_penalty.unwrap()).unwrap(),
                rules
            );
            lindera_metadata_free(metadata);
        }
    }

    #[test]
    #[cfg_attr(miri, ignore)]
    fn a_file_that_cannot_be_read_or_is_no_metadata_is_an_error_with_its_path() {
        let (status, message, metadata) = from_json_file(b"/no/such/metadata.json");
        assert_eq!(status, LINDERA_STATUS_IO);
        assert!(
            message.starts_with("Failed to load metadata from '/no/such/metadata.json': "),
            "{message}"
        );
        assert!(metadata.is_null());

        // A file that is not JSON.
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml");
        let (status, message, metadata) = from_json_file(path.as_bytes());
        assert_eq!(status, LINDERA_STATUS_PARSE);
        assert!(
            message.starts_with(&format!("Failed to load metadata from '{path}': ")),
            "{message}"
        );
        assert!(metadata.is_null());

        let (status, message, metadata) = from_json_file(&[0xff, 0xfe]);
        assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
        assert!(message.starts_with("path is not valid UTF-8"), "{message}");
        assert!(metadata.is_null());

        let path = b"metadata.json";
        // SAFETY: a null `out` is refused before the file is read.
        let (status, message) = outcome(|error| unsafe {
            lindera_metadata_from_json_file(path.as_ptr(), path.len(), std::ptr::null_mut(), error)
        });
        assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
        assert_eq!(message, "out is null");
    }

    #[test]
    fn the_handle_crosses_threads() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<LinderaMetadata>();
    }
}
