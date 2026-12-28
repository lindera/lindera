//! # lindera-wasm
//!
//! WebAssembly bindings for [Lindera](https://github.com/lindera/lindera), a morphological analysis library.
//!
//! This crate provides WASM bindings that enable Japanese, Korean, and Chinese text tokenization
//! in web browsers and bundler environments.
//!
//! ## Features
//!
//! - **Multiple dictionaries**: IPADIC, UniDic (Japanese), ko-dic (Korean), CC-CEDICT (Chinese)
//! - **Flexible tokenization modes**: Normal and decompose modes
//! - **Character filters**: Unicode normalization and more
//! - **Token filters**: Lowercase, compound word handling, number normalization
//! - **Custom user dictionaries**: Built from CSV or prebuilt bytes via `loadUserDictionaryFromBytes()` / `loadUserDictionaryBinFromBytes()`
//!
//! ## Usage
//!
//! ### Web (Browser)
//!
//! ```javascript
//! import __wbg_init, { Mode, TokenizerBuilder } from 'lindera-wasm';
//!
//! __wbg_init().then(() => {
//!     const builder = new TokenizerBuilder();
//!     builder.set_dictionary("embedded://ipadic");
//!     builder.set_mode(Mode.normal());
//!
//!     const tokenizer = builder.build();
//!     const tokens = tokenizer.tokenize("関西国際空港");
//!     console.log(tokens);
//! });
//! ```

mod argument;
pub mod character_filter;
pub mod dictionary;
pub mod error;
#[cfg(all(test, target_arch = "wasm32"))]
mod filter_tests;
mod json;
pub mod metadata;
pub mod mode;
pub mod schema;
#[cfg(all(test, target_arch = "wasm32"))]
mod test_utils;
pub mod token;
pub mod token_filter;
pub mod tokenizer;
mod warning;

use wasm_bindgen::prelude::*;

pub use crate::character_filter::CharacterFilter;
pub use crate::dictionary::{JsDictionary as Dictionary, JsUserDictionary as UserDictionary};
pub use crate::error::JsLinderaError as LinderaError;
pub use crate::metadata::JsMetadata as Metadata;
pub use crate::mode::{JsMode as Mode, JsPenalty as Penalty};
pub use crate::schema::{
    JsFieldDefinition as FieldDefinition, JsFieldType as FieldType, JsSchema as Schema,
};
pub use crate::token_filter::TokenFilter;
pub use crate::tokenizer::{Tokenizer, TokenizerBuilder};

// Top-level function aliases for consistency with Python API
#[wasm_bindgen(js_name = "load_dictionary")]
pub fn py_load_dictionary(uri: &str) -> Result<Dictionary, JsValue> {
    crate::dictionary::load_dictionary(uri)
}

#[wasm_bindgen(js_name = "load_dictionary_from_bytes")]
#[allow(clippy::too_many_arguments)]
pub fn py_load_dictionary_from_bytes(
    metadata: &[u8],
    dict_trie: &[u8],
    dict_vals_idx: &[u8],
    dict_vals: &[u8],
    dict_words_idx: &[u8],
    dict_words: &[u8],
    matrix_mtx: &[u8],
    char_def: &[u8],
    unk: &[u8],
) -> Result<Dictionary, JsValue> {
    crate::dictionary::load_dictionary_from_bytes(
        metadata,
        dict_trie,
        dict_vals_idx,
        dict_vals,
        dict_words_idx,
        dict_words,
        matrix_mtx,
        char_def,
        unk,
    )
}

/// Snake-case alias of `loadUserDictionaryFromBytes`
/// ([`crate::dictionary::load_user_dictionary_from_bytes`]).
///
/// # Arguments
///
/// * `csv` - The user dictionary CSV content (UTF-8).
/// * `metadata` - The metadata the CSV is built with. It is borrowed, so it
///   stays usable and can be passed again (#1238).
///
/// # Returns
///
/// The user dictionary, or an error if the CSV cannot be built.
#[wasm_bindgen(js_name = "load_user_dictionary_from_bytes")]
pub fn py_load_user_dictionary_from_bytes(
    csv: &[u8],
    metadata: &Metadata,
) -> Result<UserDictionary, JsValue> {
    crate::dictionary::load_user_dictionary_from_bytes(csv, metadata)
}

/// Snake-case alias of `loadUserDictionaryFromBytesFor`
/// ([`crate::dictionary::load_user_dictionary_from_bytes_for`]).
///
/// # Arguments
///
/// * `csv` - The user dictionary CSV content (UTF-8).
/// * `dictionary` - The system dictionary the user dictionary is used with.
///
/// # Returns
///
/// The user dictionary, or an error if the CSV cannot be built or a row has
/// a context ID outside the system dictionary's connection matrix.
#[wasm_bindgen(js_name = "load_user_dictionary_from_bytes_for")]
pub fn py_load_user_dictionary_from_bytes_for(
    csv: &[u8],
    dictionary: &Dictionary,
) -> Result<UserDictionary, JsValue> {
    crate::dictionary::load_user_dictionary_from_bytes_for(csv, dictionary)
}

#[wasm_bindgen(js_name = "load_user_dictionary_bin_from_bytes")]
pub fn py_load_user_dictionary_bin_from_bytes(bytes: &[u8]) -> Result<UserDictionary, JsValue> {
    crate::dictionary::load_user_dictionary_bin_from_bytes(bytes)
}

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Returns the version of the lindera-wasm package.
#[wasm_bindgen]
pub fn version() -> String {
    VERSION.to_string()
}

/// Gets the version of the lindera-wasm library.
/// Backward compatibility alias for version().
#[wasm_bindgen(js_name = "getVersion")]
pub fn get_version() -> String {
    version()
}

#[cfg(test)]
mod tests {
    #[cfg(target_arch = "wasm32")]
    use wasm_bindgen_test::wasm_bindgen_test;

    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen_test]
    fn test_version() {
        let v = super::version();
        assert!(!v.is_empty());
    }

    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen_test]
    fn test_get_version() {
        let v1 = super::version();
        let v2 = super::get_version();
        assert_eq!(v1, v2);
    }
}
