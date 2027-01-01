//! Dictionary management for morphological analysis in PHP.
//!
//! This module provides functionality for building, loading, and managing dictionaries
//! used in morphological analysis.

use std::path::Path;

use ext_php_rs::binary_slice::BinarySlice;
use ext_php_rs::prelude::*;
use ext_php_rs::types::ZendHashTable;

use lindera::LinderaResult;
use lindera::dictionary::{
    Dictionary, DictionaryBuilder, Metadata, UserDictionary,
    load_dictionary as lindera_load_dictionary,
    load_dictionary_from_bytes as lindera_load_dictionary_from_bytes,
    load_user_dictionary as lindera_load_user_dictionary,
    load_user_dictionary_bin_from_bytes as lindera_load_user_dictionary_bin_from_bytes,
    load_user_dictionary_for as lindera_load_user_dictionary_for,
    load_user_dictionary_from_bytes as lindera_load_user_dictionary_from_bytes,
    load_user_dictionary_from_bytes_for as lindera_load_user_dictionary_from_bytes_for,
};

use crate::convert::files_arg;
use crate::error::lindera_value_err;
use crate::metadata::PhpMetadata;

/// A morphological analysis dictionary.
///
/// Contains the data structures needed for tokenization and morphological analysis.
#[php_class]
#[php(name = "Lindera\\Dictionary")]
pub struct PhpDictionary {
    /// The inner Lindera dictionary.
    pub inner: Dictionary,
}

#[php_impl]
impl PhpDictionary {
    /// Returns the version of lindera-php.
    ///
    /// # Returns
    ///
    /// The version string.
    pub fn version() -> String {
        env!("CARGO_PKG_VERSION").to_string()
    }

    /// Loads a dictionary from the specified URI.
    ///
    /// # Arguments
    ///
    /// * `uri` - URI to the dictionary (file path or embedded name like "ipadic").
    ///
    /// # Returns
    ///
    /// A loaded Dictionary object.
    pub fn load(uri: String) -> PhpResult<PhpDictionary> {
        lindera_load_dictionary(&uri)
            .map_err(|e| lindera_value_err(format!("Failed to load dictionary from '{uri}': {e}")))
            .map(PhpDictionary::new)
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
    pub fn load_user(uri: String, metadata: &PhpMetadata) -> PhpResult<PhpUserDictionary> {
        let meta: Metadata = metadata.clone().into();
        lindera_load_user_dictionary(&uri, &meta)
            .map_err(|e| {
                lindera_value_err(format!("Failed to load user dictionary from '{uri}': {e}"))
            })
            .map(PhpUserDictionary::new)
    }

    /// Loads a user dictionary for a loaded system dictionary.
    ///
    /// A `.csv` is built with the system dictionary's metadata and checked
    /// against its connection matrix as it is built, so a row whose context
    /// ID lies outside the matrix fails with an error that names its CSV line
    /// and surface. A `.bin` is loaded as it was built; the `Tokenizer`
    /// checks it when it is built with the system dictionary.
    ///
    /// # Arguments
    ///
    /// * `uri` - URI or path of the `.csv` or `.bin` user dictionary.
    /// * `dictionary` - The system dictionary the user dictionary is used with.
    ///
    /// # Returns
    ///
    /// A loaded UserDictionary object.
    pub fn load_user_for(uri: String, dictionary: &PhpDictionary) -> PhpResult<PhpUserDictionary> {
        lindera_load_user_dictionary_for(&uri, &dictionary.inner)
            .map_err(|e| {
                lindera_value_err(format!("Failed to load user dictionary from '{uri}': {e}"))
            })
            .map(PhpUserDictionary::new)
    }

    /// Loads a dictionary from the contents of its files.
    ///
    /// The contents are copied, so the program can change or drop the strings
    /// after the call. Where there is a directory, `load` is faster and takes
    /// less memory, as it maps the files.
    ///
    /// # Arguments
    ///
    /// * `files` - An array of the contents of the files, strings, by their
    ///   names in the directory of the dictionary, such as `dict.trie`. Files
    ///   that a dictionary is not loaded from can be among them.
    ///
    /// # Returns
    ///
    /// A loaded Dictionary object, a `TypeError` for a content that is not a
    /// string, or a `ValueError` when a file is missing or cannot be read.
    pub fn load_from_bytes(files: &ZendHashTable) -> PhpResult<PhpDictionary> {
        lindera_load_dictionary_from_bytes(files_arg(files)?)
            .map_err(|e| lindera_value_err(format!("Failed to load dictionary from bytes: {e}")))
            .map(PhpDictionary::new)
    }

    /// Loads a user dictionary from the content of its CSV.
    ///
    /// # Arguments
    ///
    /// * `csv` - The content of the CSV.
    /// * `metadata` - Metadata configuration for the user dictionary.
    ///
    /// # Returns
    ///
    /// A loaded UserDictionary object, or a `ValueError` when the CSV cannot
    /// be read.
    pub fn load_user_from_bytes(
        csv: BinarySlice<u8>,
        metadata: &PhpMetadata,
    ) -> PhpResult<PhpUserDictionary> {
        let metadata: Metadata = metadata.clone().into();
        user_dictionary_from_bytes(lindera_load_user_dictionary_from_bytes(&csv, &metadata))
    }

    /// Loads a user dictionary from the content of its CSV, for a loaded
    /// system dictionary.
    ///
    /// As `loadUserFor` does for a `.csv`, it builds the CSV with the system
    /// dictionary's metadata and checks each row's context IDs against its
    /// connection matrix.
    ///
    /// # Arguments
    ///
    /// * `csv` - The content of the CSV.
    /// * `dictionary` - The system dictionary the user dictionary is used with.
    ///
    /// # Returns
    ///
    /// A loaded UserDictionary object, or a `ValueError` when the CSV cannot
    /// be read or a row has a context ID outside the matrix.
    pub fn load_user_from_bytes_for(
        csv: BinarySlice<u8>,
        dictionary: &PhpDictionary,
    ) -> PhpResult<PhpUserDictionary> {
        user_dictionary_from_bytes(lindera_load_user_dictionary_from_bytes_for(
            &csv,
            &dictionary.inner,
        ))
    }

    /// Loads a user dictionary from the content of a `.bin`, which `buildUser`
    /// or `buildUserFor` wrote.
    ///
    /// # Arguments
    ///
    /// * `bin` - The content of the `.bin`.
    ///
    /// # Returns
    ///
    /// A loaded UserDictionary object, or a `ValueError` when the content
    /// cannot be read.
    pub fn load_user_bin_from_bytes(bin: BinarySlice<u8>) -> PhpResult<PhpUserDictionary> {
        user_dictionary_from_bytes(lindera_load_user_dictionary_bin_from_bytes(&bin))
    }

    /// Builds a dictionary from source files.
    ///
    /// When the metadata enables `connection_id_mapping`, as the
    /// `metadata.json` of ko-dic and UniDic does, the build relabels the
    /// connection matrix's context IDs by access frequency: by the counts of
    /// `context_id_freq`, or, without it, by the count of dictionary entries.
    /// The relabelling changes the speed of tokenization, never its result.
    ///
    /// # Arguments
    ///
    /// * `input_dir` - Directory containing dictionary source files.
    /// * `output_dir` - Directory where the built dictionary will be saved.
    /// * `metadata` - Metadata configuration for the dictionary.
    /// * `context_id_freq` - Optional path of a context-ID frequency
    ///   histogram, such as the `context_id_freq.txt` of a dictionary crate,
    ///   as `lindera dictionary build --context-id-freq` takes it. Read only with
    ///   `connection_id_mapping`.
    pub fn build(
        input_dir: String,
        output_dir: String,
        metadata: &PhpMetadata,
        context_id_freq: Option<String>,
    ) -> PhpResult<()> {
        let input_path = Path::new(&input_dir);
        let output_path = Path::new(&output_dir);

        if !input_path.exists() {
            return Err(lindera_value_err(format!(
                "Input directory does not exist: {input_dir}"
            )));
        }

        let meta: Metadata = metadata.clone().into();
        lindera_binding::dictionary::build_dictionary(
            input_path,
            output_path,
            meta,
            context_id_freq.as_deref().map(Path::new),
        )
        .map_err(|e| lindera_value_err(format!("Failed to build dictionary: {e}")))?;

        Ok(())
    }

    /// Builds a user dictionary from a CSV file.
    ///
    /// The rows' context IDs are not checked here; they are checked when the
    /// user dictionary is combined with a system dictionary. To check them as
    /// the CSV is built, use `buildUserFor` with the system dictionary.
    ///
    /// # Arguments
    ///
    /// * `kind` - Dictionary kind (reserved for future use).
    /// * `input_file` - Path to the CSV file.
    /// * `output_dir` - Path of the file to write the built user dictionary
    ///   to, not a directory despite its name. The user dictionary loaders
    ///   choose how to load a file by its extension, so end it with `.bin`.
    /// * `metadata` - Optional metadata configuration. A value of another
    ///   type than `Lindera\Metadata` or `null` throws instead of selecting
    ///   the default metadata.
    pub fn build_user(
        _kind: String,
        input_file: String,
        output_dir: String,
        metadata: Option<&PhpMetadata>,
    ) -> PhpResult<()> {
        let input_path = Path::new(&input_file);
        let output_path = Path::new(&output_dir);

        if !input_path.exists() {
            return Err(lindera_value_err(format!(
                "Input file does not exist: {input_file}"
            )));
        }

        let meta = match metadata {
            Some(m) => {
                let lindera_meta: Metadata = m.clone().into();
                lindera_meta
            }
            None => Metadata::default(),
        };

        let builder = DictionaryBuilder::new(meta);

        builder
            .build_user_dictionary(input_path, output_path)
            .map_err(|e| lindera_value_err(format!("Failed to build user dictionary: {e}")))?;

        Ok(())
    }

    /// Builds a user dictionary from a CSV file for a loaded system
    /// dictionary.
    ///
    /// The CSV is built with the system dictionary's metadata, and every
    /// row's context IDs are checked against its connection matrix, so a row
    /// outside the matrix fails with an error that names its CSV line and
    /// surface, and no file is written.
    ///
    /// # Arguments
    ///
    /// * `input_file` - Path to the CSV file.
    /// * `output_file` - Path of the file to write the built user dictionary
    ///   to. The user dictionary loaders choose how to load a file by its
    ///   extension, so end it with `.bin`.
    /// * `dictionary` - The system dictionary the user dictionary is built
    ///   for.
    ///
    /// # Returns
    ///
    /// `Ok(())` once the file is written, or a `ValueError` if the CSV cannot
    /// be read or built, a row has a context ID outside the system
    /// dictionary's connection matrix, or the file cannot be written.
    pub fn build_user_for(
        input_file: String,
        output_file: String,
        dictionary: &PhpDictionary,
    ) -> PhpResult<()> {
        lindera_binding::dictionary::build_user_dictionary_for(
            Path::new(&input_file),
            Path::new(&output_file),
            &dictionary.inner,
        )
        .map_err(|e| lindera_value_err(format!("Failed to build user dictionary: {e}")))
    }

    /// Returns the name of the dictionary metadata.
    ///
    /// # Returns
    ///
    /// The dictionary name.
    pub fn metadata_name(&self) -> String {
        self.inner.metadata.name.clone()
    }

    /// Returns the character encoding of the dictionary.
    ///
    /// # Returns
    ///
    /// The encoding string.
    pub fn metadata_encoding(&self) -> String {
        self.inner.metadata.encoding.clone()
    }

    /// Returns the full metadata object of the dictionary.
    ///
    /// # Returns
    ///
    /// A Metadata instance.
    pub fn metadata(&self) -> PhpMetadata {
        PhpMetadata::from((*self.inner.metadata).clone())
    }

    /// Returns a string representation.
    ///
    /// # Returns
    ///
    /// The string "Dictionary".
    pub fn __to_string(&self) -> String {
        "Dictionary".to_string()
    }
}

impl PhpDictionary {
    /// Creates a new PhpDictionary from a Lindera Dictionary.
    ///
    /// # Arguments
    ///
    /// * `dictionary` - The Lindera Dictionary to wrap.
    ///
    /// # Returns
    ///
    /// A new PhpDictionary instance.
    pub fn new(dictionary: Dictionary) -> Self {
        Self { inner: dictionary }
    }
}

/// Wraps a user dictionary that was loaded from the content of its file.
///
/// # Arguments
///
/// * `loaded` - What the loader of `lindera` returned.
///
/// # Returns
///
/// The UserDictionary object, or a `ValueError` with the error of the loader.
fn user_dictionary_from_bytes(
    loaded: LinderaResult<UserDictionary>,
) -> PhpResult<PhpUserDictionary> {
    loaded
        .map_err(|e| lindera_value_err(format!("Failed to load user dictionary from bytes: {e}")))
        .map(PhpUserDictionary::new)
}

/// A user-defined dictionary for custom words.
///
/// User dictionaries allow you to add custom words and their morphological features
/// that are not present in the main dictionary.
#[php_class]
#[php(name = "Lindera\\UserDictionary")]
pub struct PhpUserDictionary {
    /// The inner Lindera user dictionary.
    pub inner: UserDictionary,
}

#[php_impl]
impl PhpUserDictionary {
    /// Returns a string representation.
    ///
    /// # Returns
    ///
    /// The string "UserDictionary".
    pub fn __to_string(&self) -> String {
        "UserDictionary".to_string()
    }
}

impl PhpUserDictionary {
    /// Creates a new PhpUserDictionary from a Lindera UserDictionary.
    ///
    /// # Arguments
    ///
    /// * `user_dictionary` - The Lindera UserDictionary to wrap.
    ///
    /// # Returns
    ///
    /// A new PhpUserDictionary instance.
    pub fn new(user_dictionary: UserDictionary) -> Self {
        Self {
            inner: user_dictionary,
        }
    }
}
