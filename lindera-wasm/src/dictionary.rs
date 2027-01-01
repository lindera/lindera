use std::fmt::Debug;
use std::iter;
use std::rc::Rc;

use wasm_bindgen::prelude::*;

use lindera::config::warn_once;
use lindera::dictionary::{
    Dictionary, Metadata, UserDictionary, load_dictionary as lindera_load_dictionary,
    load_dictionary_from_bytes as lindera_load_dictionary_from_bytes,
    load_user_dictionary_bin_from_bytes as lindera_load_user_dictionary_bin_from_bytes,
    load_user_dictionary_from_bytes as lindera_load_user_dictionary_from_bytes,
    load_user_dictionary_from_bytes_for as lindera_load_user_dictionary_from_bytes_for,
};

use crate::argument::{NamedArgument, copy_of};
use crate::bytes_arg::{Content, files_from_js};
use crate::metadata::JsMetadata;

/// A morphological analysis dictionary.
#[wasm_bindgen(js_name = "Dictionary")]
#[derive(Clone)]
pub struct JsDictionary {
    pub(crate) inner: Dictionary,
}

impl NamedArgument for JsDictionary {
    const EXPECTED: &'static str = "uri must be a string or a Dictionary";
}

#[wasm_bindgen(js_class = "Dictionary")]
impl JsDictionary {
    #[wasm_bindgen(getter)]
    pub fn name(&self) -> String {
        self.inner.metadata.name.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn encoding(&self) -> String {
        self.inner.metadata.encoding.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn metadata(&self) -> JsMetadata {
        JsMetadata::from((*self.inner.metadata).clone())
    }

    /// Returns a handle sharing the payload of `dictionary`, for
    /// the arguments that take one and leave it usable; hidden from the
    /// TypeScript declarations.
    #[wasm_bindgen(js_name = "__copyOf", skip_typescript)]
    pub fn copy_of(dictionary: &JsDictionary) -> JsDictionary {
        dictionary.clone()
    }
}

/// A user-defined dictionary for custom words.
///
/// It stays usable when it is passed to the `Tokenizer` constructor or to
/// `TokenizerBuilder.setUserDictionaryInstance()`, so one user dictionary can
/// serve several tokenizers and builders (#1238).
#[wasm_bindgen(js_name = "UserDictionary")]
#[derive(Clone)]
pub struct JsUserDictionary {
    /// The user dictionary, shared with the builders it is set on and with
    /// the copies `__copyOf` returns. A clone of a `UserDictionary` copies
    /// its automaton and data, unlike one of a `Dictionary`.
    pub(crate) inner: Rc<UserDictionary>,
}

impl JsUserDictionary {
    /// Wraps a user dictionary.
    pub fn new(inner: UserDictionary) -> Self {
        Self {
            inner: Rc::new(inner),
        }
    }

    /// Returns a copy of the user dictionary, for a tokenizer, whose
    /// segmenter owns its user dictionary.
    pub(crate) fn to_lindera(&self) -> UserDictionary {
        UserDictionary::clone(&self.inner)
    }
}

#[wasm_bindgen(js_class = "UserDictionary")]
impl JsUserDictionary {
    /// Returns a handle sharing the payload of `user_dictionary`, for
    /// [`user_dictionary_from_js`]; hidden from the TypeScript declarations.
    ///
    /// Called through the JS glue, which checks that `user_dictionary` is a
    /// `UserDictionary` and, as it is a reference, leaves it usable.
    #[wasm_bindgen(js_name = "__copyOf", skip_typescript)]
    pub fn copy_of(user_dictionary: &JsUserDictionary) -> JsUserDictionary {
        user_dictionary.clone()
    }
}

/// Reads the optional `UserDictionary` argument of the `Tokenizer`
/// constructor (#1238).
///
/// wasm-bindgen takes no `Option<&UserDictionary>`, and an
/// `Option<UserDictionary>` destroys the JS object of the argument, so the
/// caller could not pass the same `UserDictionary` again. The argument is
/// taken as a `JsValue` and copied through its class instead.
///
/// # Arguments
///
/// * `value` - The argument, or `None` when it is left out.
///
/// # Returns
///
/// `None` for an argument that is left out, `null` or `undefined`, a copy of
/// the user dictionary otherwise, or `Error("expected instance of
/// UserDictionary")`, which the glue throws for any other class argument, for
/// a value that is not a `UserDictionary`.
pub fn user_dictionary_from_js(value: Option<JsValue>) -> Result<Option<UserDictionary>, JsValue> {
    let Some(value) = value.filter(|value| !value.is_null() && !value.is_undefined()) else {
        return Ok(None);
    };
    let user_dictionary: JsUserDictionary = copy_of(&value)?
        .ok_or_else(|| js_sys::Error::new("expected instance of UserDictionary"))?;
    Ok(Some(user_dictionary.to_lindera()))
}

/// Loads a dictionary from the specified URI.
///
/// On WebAssembly only `embedded://` dictionaries can be loaded by URI:
/// there is no filesystem on `wasm32-unknown-unknown`, so file URIs and
/// bare paths are rejected up front with a pointer at the bytes API (#971).
#[wasm_bindgen(js_name = "loadDictionary")]
pub fn load_dictionary(uri: &str) -> Result<JsDictionary, JsValue> {
    if !uri.starts_with("embedded://") {
        return Err(JsValue::from_str(
            "filesystem dictionaries are not available in WebAssembly; \
             use loadDictionaryFromBytes() with bytes obtained in JavaScript \
             (see the OPFS helper in js/opfs.js), or an embedded:// dictionary",
        ));
    }
    let dict = lindera_load_dictionary(uri).map_err(|e| JsValue::from_str(&e.to_string()))?;
    Ok(JsDictionary { inner: dict })
}

/// The types of `loadDictionaryFromBytes` and its alias, which have two forms.
#[wasm_bindgen(typescript_custom_section)]
const LOAD_DICTIONARY_FROM_BYTES_TYPES: &str = r#"
/**
 * Loads a dictionary from the contents of its files, such as those that
 * `loadDictionaryFiles()` of `opfs.js` reads.
 *
 * @param files - An object with the content of each file by its name. The
 *   names are those in the directory of a built dictionary, without the
 *   directory: `metadata.json`, `dict.trie` and so on. Other files, such as
 *   `NOTICE.txt`, are ignored. The contents are copied, so they can be
 *   changed or dropped as soon as the function returns.
 * @returns The dictionary. Throws if a file is missing, if the dictionary has
 *   another format version than this package reads, or if a content cannot be
 *   read.
 */
export function loadDictionaryFromBytes(files: Record<string, Uint8Array | ArrayBuffer>): Dictionary;
/**
 * Loads a dictionary from the contents of its files, each of them an argument.
 *
 * @deprecated Will be removed in v8.0.0. Pass one object with the content of
 *   each file by its name, such as the result of `loadDictionaryFiles()`.
 */
export function loadDictionaryFromBytes(metadata: Uint8Array | number[], dict_trie: Uint8Array | number[], dict_vals_idx: Uint8Array | number[], dict_vals: Uint8Array | number[], dict_words_idx: Uint8Array | number[], dict_words: Uint8Array | number[], matrix_mtx: Uint8Array | number[], char_def: Uint8Array | number[], unk: Uint8Array | number[]): Dictionary;

/** Snake-case alias of `loadDictionaryFromBytes`. */
export function load_dictionary_from_bytes(files: Record<string, Uint8Array | ArrayBuffer>): Dictionary;
/**
 * Snake-case alias of `loadDictionaryFromBytes`.
 *
 * @deprecated Will be removed in v8.0.0. Pass one object with the content of
 *   each file by its name, such as the result of `loadDictionaryFiles()`.
 */
export function load_dictionary_from_bytes(metadata: Uint8Array | number[], dict_trie: Uint8Array | number[], dict_vals_idx: Uint8Array | number[], dict_vals: Uint8Array | number[], dict_words_idx: Uint8Array | number[], dict_words: Uint8Array | number[], matrix_mtx: Uint8Array | number[], char_def: Uint8Array | number[], unk: Uint8Array | number[]): Dictionary;
"#;

/// The arguments of the deprecated form of `loadDictionaryFromBytes`, each
/// with the file it is the content of. The form goes in v8.0.0 (#1492).
const CONTENT_ARGUMENTS: [(&str, &str); 9] = [
    ("metadata", "metadata.json"),
    ("dictTrie", "dict.trie"),
    ("dictValsIdx", "dict.valsidx"),
    ("dictVals", "dict.vals"),
    ("dictWordsIdx", "dict.wordsidx"),
    ("dictWords", "dict.words"),
    ("matrixMtx", "matrix.mtx"),
    ("charDef", "char_def.bin"),
    ("unk", "unk.bin"),
];

/// Loads a dictionary from the contents of its files.
///
/// For a program that has the files of a dictionary from OPFS, a `fetch` or
/// another storage: there is no file system on `wasm32-unknown-unknown`.
///
/// # Arguments
///
/// * `files` - An object with the content of each file by its name, a
///   `Uint8Array` or an `ArrayBuffer`. The names are those in the directory
///   of a built dictionary, without the directory: `metadata.json`,
///   `dict.trie` and so on. Other files, such as `NOTICE.txt`, are ignored.
/// * `rest` - The other arguments. With eight of them or more, the arguments
///   are the contents of the nine files: metadata, dictTrie, dictValsIdx,
///   dictVals, dictWordsIdx, dictWords, matrixMtx, charDef and unk. That is
///   the form of v7.5.0 and before, which gives a warning and goes in v8.0.0
///   (#1492). Fewer are ignored, as JavaScript does.
///
/// # Returns
///
/// The dictionary, or an error if a file is missing, which the error names,
/// if the dictionary has another format version than this build reads, such
/// as one saved in OPFS by an older Lindera, or if a content cannot be read.
#[wasm_bindgen(js_name = "loadDictionaryFromBytes", variadic, skip_typescript)]
pub fn load_dictionary_from_bytes(
    files: &JsValue,
    rest: Vec<JsValue>,
) -> Result<JsDictionary, JsValue> {
    let files = if rest.len() + 1 < CONTENT_ARGUMENTS.len() {
        files_from_js(files)?
    } else {
        warn_once(
            "Warning: loadDictionaryFromBytes with an argument for each file is deprecated and \
             will be removed in v8.0.0; pass one object with the content of each file by its \
             name, such as the result of loadDictionaryFiles",
        );
        CONTENT_ARGUMENTS
            .iter()
            .zip(iter::once(files).chain(&rest))
            .map(|((argument, file), content)| {
                Ok((
                    file.to_string(),
                    Content::from_js_or_numbers(argument, content)?,
                ))
            })
            .collect::<Result<_, JsValue>>()?
    };
    let inner = lindera_load_dictionary_from_bytes(files)
        .map_err(|e| JsValue::from_str(&format!("Failed to load dictionary from bytes: {e}")))?;
    Ok(JsDictionary { inner })
}

/// Builds a user dictionary from CSV bytes.
///
/// The bytes typically come from `fetch`, an `<input type="file">` element,
/// or OPFS. The content must be UTF-8. Rows follow either the simple format
/// defined by the metadata's user dictionary schema (for IPADIC:
/// `surface,part_of_speech,reading`) or the full dictionary format; pass the
/// metadata of the system dictionary the user dictionary will be used with
/// (e.g. `dictionary.metadata`).
///
/// The result feeds `Tokenizer`'s user-dictionary argument or
/// `TokenizerBuilder.setUserDictionaryInstance()`.
///
/// # Arguments
///
/// * `csv` - The user dictionary CSV content (UTF-8), a `Uint8Array` or an
///   `ArrayBuffer`.
/// * `metadata` - The metadata the CSV is built with. It is borrowed, so it
///   stays usable and can be passed again (#1238).
///
/// # Returns
///
/// The user dictionary, or an error if the CSV cannot be built.
#[wasm_bindgen(js_name = "loadUserDictionaryFromBytes")]
pub fn load_user_dictionary_from_bytes(
    #[wasm_bindgen(unchecked_param_type = "Uint8Array | ArrayBuffer | number[]")] csv: &JsValue,
    metadata: &JsMetadata,
) -> Result<JsUserDictionary, JsValue> {
    let csv = Content::from_js_or_numbers("csv", csv)?.to_vec();
    let meta: Metadata = metadata.clone().into();
    lindera_load_user_dictionary_from_bytes(&csv, &meta)
        .map_err(user_dictionary_error)
        .map(JsUserDictionary::new)
}

/// Builds a user dictionary from CSV bytes for a loaded system dictionary.
///
/// The CSV is built with the system dictionary's metadata, as
/// `loadUserDictionaryFromBytes` builds it with the metadata passed, and is
/// checked against the system dictionary's connection matrix as it is
/// built: a row whose context ID lies outside the matrix fails with an error
/// that names its CSV line and surface. The system dictionary is borrowed,
/// so it can still be passed to `Tokenizer` or
/// `TokenizerBuilder.setDictionaryInstance()` afterwards.
///
/// # Arguments
///
/// * `csv` - The user dictionary CSV content (UTF-8), a `Uint8Array` or an
///   `ArrayBuffer`.
/// * `dictionary` - The system dictionary the user dictionary is used with.
///
/// # Returns
///
/// The user dictionary, or an error if the CSV cannot be built or a row has
/// a context ID outside the system dictionary's connection matrix.
#[wasm_bindgen(js_name = "loadUserDictionaryFromBytesFor")]
pub fn load_user_dictionary_from_bytes_for(
    #[wasm_bindgen(unchecked_param_type = "Uint8Array | ArrayBuffer | number[]")] csv: &JsValue,
    dictionary: &JsDictionary,
) -> Result<JsUserDictionary, JsValue> {
    let csv = Content::from_js_or_numbers("csv", csv)?.to_vec();
    lindera_load_user_dictionary_from_bytes_for(&csv, &dictionary.inner)
        .map_err(user_dictionary_error)
        .map(JsUserDictionary::new)
}

/// Loads a prebuilt user dictionary (`.bin`) from bytes.
///
/// The bytes are the output of `lindera dictionary build --user` (a serialized user
/// dictionary), obtained in JavaScript via `fetch`, a file input, or OPFS.
///
/// # Arguments
///
/// * `bytes` - The content of the file, a `Uint8Array` or an `ArrayBuffer`.
///
/// # Returns
///
/// The user dictionary, or an error if the content cannot be read.
#[wasm_bindgen(js_name = "loadUserDictionaryBinFromBytes")]
pub fn load_user_dictionary_bin_from_bytes(
    #[wasm_bindgen(unchecked_param_type = "Uint8Array | ArrayBuffer | number[]")] bytes: &JsValue,
) -> Result<JsUserDictionary, JsValue> {
    let bytes = Content::from_js_or_numbers("bytes", bytes)?.to_vec();
    lindera_load_user_dictionary_bin_from_bytes(&bytes)
        .map_err(user_dictionary_error)
        .map(JsUserDictionary::new)
}

/// The error of a content that no user dictionary could be loaded from.
///
/// The debug form has the cause too, such as how many fields a row can have.
fn user_dictionary_error(error: impl Debug) -> JsValue {
    JsValue::from_str(&format!(
        "Failed to load user dictionary from bytes: {error:?}"
    ))
}

#[cfg(test)]
mod tests {
    #[cfg(target_arch = "wasm32")]
    use wasm_bindgen_test::wasm_bindgen_test;

    #[cfg(target_arch = "wasm32")]
    use crate::test_utils::bytes;

    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen_test]
    fn test_load_dictionary() {
        use super::load_dictionary;

        let dict = load_dictionary("embedded://ipadic").unwrap();

        assert!(!dict.name().is_empty());
        assert!(!dict.encoding().is_empty());

        let metadata = dict.metadata();
        assert!(!metadata.name().is_empty());
        assert!(!metadata.encoding().is_empty());
    }

    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen_test]
    fn test_load_dictionary_invalid_uri() {
        use super::load_dictionary;

        let result = load_dictionary("embedded://nonexistent");

        assert!(result.is_err());
    }

    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen_test]
    fn test_load_dictionary_from_bytes_invalid_metadata() {
        use super::load_dictionary_from_bytes;
        use crate::test_utils::eval;

        let files = eval(r#"{ "metadata.json": new TextEncoder().encode("not valid json") }"#);
        let result = load_dictionary_from_bytes(&files, Vec::new());

        assert!(result.is_err());
        let err = result.err().unwrap().as_string().unwrap();
        assert!(
            err.contains("metadata"),
            "error should mention metadata: {err}"
        );
    }

    /// Filesystem URIs and bare paths must fail fast with a pointer at the
    /// bytes API, not with an opaque platform error (#971).
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen_test]
    fn test_load_dictionary_fs_uri_fails_fast() {
        use super::load_dictionary;

        for uri in ["file:///path/to/dict", "/path/to/dict", "./relative/dict"] {
            let err = match load_dictionary(uri) {
                Ok(_) => panic!("{uri} must not load on wasm32"),
                Err(err) => err.as_string().unwrap_or_default(),
            };
            assert!(
                err.contains("loadDictionaryFromBytes"),
                "error for {uri} must name the bytes API: {err}"
            );
        }
    }

    /// A user dictionary built from CSV bytes must change tokenization:
    /// `東京スカイツリー` splits under bare IPADIC and becomes a single token
    /// with the user dictionary (#972).
    #[cfg(all(target_arch = "wasm32", feature = "embed-ipadic"))]
    #[wasm_bindgen_test]
    fn test_user_dictionary_from_csv_bytes_changes_tokenization() {
        use super::{load_dictionary, load_user_dictionary_from_bytes};
        use crate::tokenizer::Tokenizer;

        let dict = load_dictionary("embedded://ipadic").unwrap();
        let csv = include_bytes!("../../resources/user_dict/ipadic_simple_userdic.csv");

        let without = Tokenizer::new(&dict, None, None, None).unwrap();
        let baseline = without.tokenize_surfaces("東京スカイツリー").unwrap();
        assert!(
            baseline.len() > 1,
            "fixture assumption: 東京スカイツリー must split under bare IPADIC: {baseline:?}"
        );

        let user_dict = load_user_dictionary_from_bytes(&bytes(csv), &dict.metadata()).unwrap();
        let with = Tokenizer::new(&dict, None, Some(user_dict.into()), None).unwrap();
        let surfaces = with.tokenize_surfaces("東京スカイツリー").unwrap();
        assert_eq!(
            surfaces,
            vec!["東京スカイツリー".to_string()],
            "the user dictionary must take effect"
        );
    }

    /// A prebuilt `.bin` user dictionary loaded from bytes must work the
    /// same way (#972).
    #[cfg(all(target_arch = "wasm32", feature = "embed-ipadic"))]
    #[wasm_bindgen_test]
    fn test_user_dictionary_bin_from_bytes_changes_tokenization() {
        use super::{load_dictionary, load_user_dictionary_bin_from_bytes};
        use crate::tokenizer::Tokenizer;

        let dict = load_dictionary("embedded://ipadic").unwrap();
        let bin = include_bytes!("../../resources/user_dict/ipadic_simple_userdic.bin");

        let user_dict = load_user_dictionary_bin_from_bytes(&bytes(bin)).unwrap();
        let tokenizer = Tokenizer::new(&dict, None, Some(user_dict.into()), None).unwrap();
        let surfaces = tokenizer.tokenize_surfaces("東京スカイツリー").unwrap();
        assert_eq!(surfaces, vec!["東京スカイツリー".to_string()]);
    }

    /// A CSV built for a loaded system dictionary is checked against its
    /// connection matrix, and a row outside it is reported by its CSV line
    /// and surface (#1193). Line 1 lies inside IPADIC's 1316 x 1316 matrix;
    /// line 2 has the context IDs 60000.
    #[cfg(all(target_arch = "wasm32", feature = "embed-ipadic"))]
    #[wasm_bindgen_test]
    fn test_user_dictionary_from_csv_bytes_for_names_the_csv_line_and_surface() {
        use super::{load_dictionary, load_user_dictionary_from_bytes_for};

        let dict = load_dictionary("embedded://ipadic").unwrap();
        let csv = "東京タワー,1288,1288,-1000,名詞,固有名詞,一般,*,*,*,\
                   東京タワー,トウキョウタワー,トウキョウタワー\n\
                   東京スカイツリー,60000,60000,-1000,名詞,固有名詞,一般,*,*,*,\
                   東京スカイツリー,トウキョウスカイツリー,トウキョウスカイツリー\n";

        let err = match load_user_dictionary_from_bytes_for(&bytes(csv.as_bytes()), &dict) {
            Ok(_) => panic!("a row outside the matrix must be rejected"),
            Err(err) => err.as_string().unwrap_or_default(),
        };
        assert!(
            err.contains("line 2 (surface: '東京スカイツリー')"),
            "the error must name the CSV line and surface: {err}"
        );
        assert!(
            err.contains("left context id 60000 is out of range"),
            "the error must name the context id: {err}"
        );
    }

    /// A CSV inside the matrix loads for the system dictionary, which stays
    /// usable for the tokenizer (#1193).
    #[cfg(all(target_arch = "wasm32", feature = "embed-ipadic"))]
    #[wasm_bindgen_test]
    fn test_user_dictionary_from_csv_bytes_for_changes_tokenization() {
        use super::{load_dictionary, load_user_dictionary_from_bytes_for};
        use crate::tokenizer::Tokenizer;

        let dict = load_dictionary("embedded://ipadic").unwrap();
        let csv = "東京スカイツリー,カスタム名詞,トウキョウスカイツリー\n";

        let csv = bytes(csv.as_bytes());
        let user_dict = load_user_dictionary_from_bytes_for(&csv, &dict).unwrap();
        let tokenizer = Tokenizer::new(&dict, None, Some(user_dict.into()), None).unwrap();
        let surfaces = tokenizer.tokenize_surfaces("東京スカイツリー").unwrap();
        assert_eq!(surfaces, vec!["東京スカイツリー".to_string()]);
    }

    /// Malformed CSV (rows shorter than the simple format) must return an
    /// error rather than panic — a panic aborts the module on wasm32 (#972).
    #[cfg(all(target_arch = "wasm32", feature = "embed-ipadic"))]
    #[wasm_bindgen_test]
    fn test_user_dictionary_malformed_csv_returns_error() {
        use super::{load_dictionary, load_user_dictionary_from_bytes};

        let dict = load_dictionary("embedded://ipadic").unwrap();
        let csv = bytes("東京,1288\n".as_bytes());
        let result = load_user_dictionary_from_bytes(&csv, &dict.metadata());
        assert!(result.is_err(), "a 2-field row must be rejected, not panic");
    }

    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen_test]
    fn test_load_dictionary_from_bytes_incomplete_metadata() {
        use super::load_dictionary_from_bytes;
        use crate::test_utils::eval;

        // Incomplete metadata JSON (missing required fields)
        let files = eval(
            r#"{
                "metadata.json": new TextEncoder().encode('{"name":"test","encoding":"utf-8"}'),
            }"#,
        );
        let result = load_dictionary_from_bytes(&files, Vec::new());

        assert!(result.is_err());
    }

    /// `user_dictionary_from_js` reads a `UserDictionary` through the JS glue
    /// and leaves it usable, and `null`, `undefined` or a left-out argument
    /// mean none (#1238).
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen_test]
    fn test_user_dictionary_from_js_reads_a_user_dictionary() {
        use wasm_bindgen::JsValue;

        use super::{load_user_dictionary_bin_from_bytes, user_dictionary_from_js};

        let bin = include_bytes!("../../resources/user_dict/ipadic_simple_userdic.bin");
        let loaded = load_user_dictionary_bin_from_bytes(&bytes(bin)).unwrap();
        let words = loaded.inner.dict.words_data().to_vec();
        let user_dictionary = JsValue::from(loaded);
        for attempt in 0..2 {
            let Some(read) = user_dictionary_from_js(Some(user_dictionary.clone())).unwrap() else {
                panic!("attempt {attempt}: no user dictionary was read");
            };
            assert_eq!(read.dict.words_data(), &words[..], "attempt {attempt}");
        }

        assert!(user_dictionary_from_js(None).unwrap().is_none());
        assert!(
            user_dictionary_from_js(Some(JsValue::NULL))
                .unwrap()
                .is_none()
        );
        assert!(
            user_dictionary_from_js(Some(JsValue::UNDEFINED))
                .unwrap()
                .is_none()
        );
    }

    /// A value that is not a `UserDictionary` is an error, not none, with the
    /// message the JS glue gives for a class argument. A `Mode` has a
    /// `__copyOf` too, and is rejected all the same (#1238).
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen_test]
    fn test_user_dictionary_from_js_rejects_other_values() {
        use wasm_bindgen::{JsCast, JsValue};

        use super::{load_dictionary, user_dictionary_from_js};
        use crate::metadata::JsMetadata;
        use crate::mode::JsMode;

        let without_constructor: js_sys::Object =
            js_sys::Object::create(&JsValue::NULL.unchecked_into());
        for value in [
            JsValue::from_str("user_dictionary"),
            JsValue::from_f64(0.0),
            JsValue::TRUE,
            js_sys::Object::new().into(),
            without_constructor.into(),
            JsValue::from(JsMode::normal()),
            JsValue::from(JsMetadata::create_default()),
            JsValue::from(load_dictionary("embedded://ipadic").unwrap()),
        ] {
            let shown = format!("{value:?}");
            let message = match user_dictionary_from_js(Some(value)) {
                Ok(read) => panic!("{shown} was read: {}", read.is_some()),
                Err(error) => error
                    .dyn_into::<js_sys::Error>()
                    .map(|error| String::from(error.message()))
                    .unwrap_or_else(|error| format!("not an Error: {error:?}")),
            };
            assert_eq!(message, "expected instance of UserDictionary", "{shown}");
        }
    }

    /// `loadUserDictionaryFromBytes` and its alias borrow the metadata, so
    /// one `Metadata` can be passed to several calls (#1238). A test cannot
    /// call a free function through the JS glue; the glue leaves an argument
    /// usable because the function takes a reference, which these calls
    /// need to compile.
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen_test]
    fn test_load_user_dictionary_from_bytes_borrows_the_metadata() {
        use super::{load_dictionary, load_user_dictionary_from_bytes};

        let metadata = load_dictionary("embedded://ipadic").unwrap().metadata();
        let csv = bytes("東京スカイツリー,カスタム名詞,トウキョウスカイツリー\n".as_bytes());
        for attempt in 0..2 {
            assert!(
                load_user_dictionary_from_bytes(&csv, &metadata).is_ok(),
                "attempt {attempt}"
            );
            assert!(
                crate::py_load_user_dictionary_from_bytes(&csv, &metadata).is_ok(),
                "alias, attempt {attempt}"
            );
        }
    }

    /// A copy made by `__copyOf` shares the user dictionary instead of
    /// copying its automaton and data (#1238).
    #[test]
    fn test_copy_of_shares_the_user_dictionary() {
        use std::rc::Rc;

        use super::{JsUserDictionary, lindera_load_user_dictionary_bin_from_bytes};

        // This test runs on the host too, where there are no bytes of JavaScript.
        let bin = include_bytes!("../../resources/user_dict/ipadic_simple_userdic.bin");
        let user_dictionary =
            JsUserDictionary::new(lindera_load_user_dictionary_bin_from_bytes(bin).unwrap());
        let copy = JsUserDictionary::copy_of(&user_dictionary);
        assert!(Rc::ptr_eq(&copy.inner, &user_dictionary.inner));
    }
}
