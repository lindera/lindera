//! Dictionary management for morphological analysis.
//!
//! This module provides functionality for building, loading, and managing dictionaries
//! used in morphological analysis.

use std::path::Path;

use lindera::dictionary::{
    Dictionary, DictionaryBuilder, Metadata, UserDictionary,
    load_dictionary as lindera_load_dictionary,
    load_user_dictionary as lindera_load_user_dictionary,
    load_user_dictionary_for as lindera_load_user_dictionary_for,
};

use crate::error::to_napi_error;
use crate::metadata::JsMetadata;
use crate::util::NamedArgument;

/// A morphological analysis dictionary.
///
/// Contains the data structures needed for tokenization and morphological analysis.
#[napi(js_name = "Dictionary")]
pub struct JsDictionary {
    pub(crate) inner: Dictionary,
}

impl NamedArgument for JsDictionary {
    const EXPECTED: &'static str = "path must be a string or a Dictionary";
}

#[napi]
impl JsDictionary {
    /// Returns the name of the dictionary metadata.
    #[napi(catch_unwind)]
    pub fn metadata_name(&self) -> String {
        self.inner.metadata.name.clone()
    }

    /// Returns the character encoding of the dictionary.
    #[napi(catch_unwind)]
    pub fn metadata_encoding(&self) -> String {
        self.inner.metadata.encoding.clone()
    }

    /// Returns the full metadata object of the dictionary.
    #[napi(catch_unwind)]
    pub fn metadata(&self) -> JsMetadata {
        JsMetadata::from((*self.inner.metadata).clone())
    }
}

/// A user-defined dictionary for custom words.
///
/// User dictionaries allow you to add custom words and their morphological features
/// that are not present in the main dictionary.
#[napi(js_name = "UserDictionary")]
pub struct JsUserDictionary {
    pub(crate) inner: UserDictionary,
}

impl NamedArgument for JsUserDictionary {
    const EXPECTED: &'static str = "uri must be a string or a UserDictionary";
}

/// Builds a dictionary from source files.
///
/// When the metadata enables `connection_id_mapping`, as the `metadata.json`
/// of ko-dic and UniDic does, the build relabels the connection matrix's
/// context IDs by access frequency: by the counts of `context_id_freq`, or,
/// without it, by the count of dictionary entries. The relabelling changes
/// the speed of tokenization, never its result.
///
/// # Arguments
///
/// * `input_dir` - Directory containing dictionary source files.
/// * `output_dir` - Directory where the built dictionary will be saved.
/// * `metadata` - Metadata configuration for the dictionary.
/// * `context_id_freq` - Optional path of a context-ID frequency histogram,
///   such as the `context_id_freq.txt` of a dictionary crate, as `lindera
///   dictionary build --context-id-freq` takes it. Read only with
///   `connection_id_mapping`.
#[napi(catch_unwind)]
pub fn build_dictionary(
    input_dir: String,
    output_dir: String,
    metadata: &JsMetadata,
    context_id_freq: Option<String>,
) -> napi::Result<()> {
    let input_path = Path::new(&input_dir);
    let output_path = Path::new(&output_dir);

    if !input_path.exists() {
        return Err(napi::Error::new(
            napi::Status::InvalidArg,
            format!("Input directory does not exist: {input_dir}"),
        ));
    }

    let meta: Metadata = JsMetadata::to_lindera_metadata(metadata);
    lindera_binding::dictionary::build_dictionary(
        input_path,
        output_path,
        meta,
        context_id_freq.as_deref().map(Path::new),
    )
    .map_err(|e| to_napi_error(format!("Failed to build dictionary: {e}")))?;

    Ok(())
}

/// Builds a user dictionary from a CSV file.
///
/// The rows' context IDs are not checked here; they are checked when the
/// user dictionary is combined with a system dictionary. To check them as
/// the CSV is built, use `buildUserDictionaryFor` with the system dictionary.
///
/// # Arguments
///
/// * `kind` - Dictionary kind (reserved for future use).
/// * `input_file` - Path to the CSV file containing user dictionary entries.
/// * `output_dir` - Path of the file to write the built user dictionary to,
///   not a directory despite its name. The user dictionary loaders choose
///   how to load a file by its extension, so end it with `.bin`.
/// * `metadata` - Optional metadata configuration. If omitted, default values are used.
#[napi(catch_unwind)]
pub fn build_user_dictionary(
    _kind: String,
    input_file: String,
    output_dir: String,
    metadata: Option<&JsMetadata>,
) -> napi::Result<()> {
    let input_path = Path::new(&input_file);
    let output_path = Path::new(&output_dir);

    if !input_path.exists() {
        return Err(napi::Error::new(
            napi::Status::InvalidArg,
            format!("Input file does not exist: {input_file}"),
        ));
    }

    let meta = match metadata {
        Some(m) => JsMetadata::to_lindera_metadata(m),
        None => Metadata::default(),
    };

    let builder = DictionaryBuilder::new(meta);

    builder
        .build_user_dictionary(input_path, output_path)
        .map_err(|e| to_napi_error(format!("Failed to build user dictionary: {e}")))?;

    Ok(())
}

/// Builds a user dictionary from a CSV file for a loaded system dictionary.
///
/// The CSV is built with the system dictionary's metadata, and every row's
/// context IDs are checked against its connection matrix, so a row outside
/// the matrix fails with an error that names its CSV line and surface, and
/// no file is written.
///
/// # Arguments
///
/// * `input_file` - Path to the CSV file containing user dictionary entries.
/// * `output_file` - Path of the file to write the built user dictionary to.
///   The user dictionary loaders choose how to load a file by its extension,
///   so end it with `.bin`.
/// * `dictionary` - The system dictionary the user dictionary is built for.
#[napi(catch_unwind)]
pub fn build_user_dictionary_for(
    input_file: String,
    output_file: String,
    dictionary: &JsDictionary,
) -> napi::Result<()> {
    lindera_binding::dictionary::build_user_dictionary_for(
        Path::new(&input_file),
        Path::new(&output_file),
        &dictionary.inner,
    )
    .map_err(|e| to_napi_error(format!("Failed to build user dictionary: {e}")))
}

/// Loads a dictionary from the specified URI.
///
/// # Arguments
///
/// * `uri` - URI to the dictionary. Can be a file path or embedded dictionary URI
///   (e.g. "embedded://ipadic").
///
/// # Returns
///
/// A loaded Dictionary object.
#[napi(catch_unwind)]
pub fn load_dictionary(uri: String) -> napi::Result<JsDictionary> {
    lindera_load_dictionary(&uri)
        .map_err(|e| to_napi_error(format!("Failed to load dictionary from '{uri}': {e}")))
        .map(|inner| JsDictionary { inner })
}

/// Loads a user dictionary from the specified URI.
///
/// # Arguments
///
/// * `uri` - URI to the user dictionary directory.
/// * `metadata` - Metadata configuration for the user dictionary.
///
/// # Returns
///
/// A loaded UserDictionary object.
#[napi(catch_unwind)]
pub fn load_user_dictionary(uri: String, metadata: &JsMetadata) -> napi::Result<JsUserDictionary> {
    let meta: Metadata = JsMetadata::to_lindera_metadata(metadata);
    lindera_load_user_dictionary(&uri, &meta)
        .map_err(|e| to_napi_error(format!("Failed to load user dictionary from '{uri}': {e}")))
        .map(|inner| JsUserDictionary { inner })
}

/// Loads a user dictionary for a loaded system dictionary.
///
/// A `.csv` is built with the system dictionary's metadata and checked
/// against its connection matrix as it is built, so a row whose context ID
/// lies outside the matrix fails with an error that names its CSV line and
/// surface. A `.bin` is loaded as it was built; the `Tokenizer` checks it
/// when it is built with the system dictionary.
///
/// # Arguments
///
/// * `uri` - URI or path of the `.csv` or `.bin` user dictionary.
/// * `dictionary` - The system dictionary the user dictionary is used with.
///
/// # Returns
///
/// A loaded UserDictionary object.
#[napi(catch_unwind)]
pub fn load_user_dictionary_for(
    uri: String,
    dictionary: &JsDictionary,
) -> napi::Result<JsUserDictionary> {
    lindera_load_user_dictionary_for(&uri, &dictionary.inner)
        .map_err(|e| to_napi_error(format!("Failed to load user dictionary from '{uri}': {e}")))
        .map(|inner| JsUserDictionary { inner })
}
