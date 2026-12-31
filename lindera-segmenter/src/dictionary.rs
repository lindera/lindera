use std::path::{Path, PathBuf};
use std::str::FromStr;

use percent_encoding::percent_decode_str;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use strum::IntoEnumIterator;
use strum_macros::EnumIter;
use url::Url;

#[cfg(feature = "embed-cc-cedict")]
use lindera_cc_cedict::DICTIONARY_NAME as CC_CEDICT_DICTIONARY_NAME;
#[cfg(feature = "embed-cc-cedict")]
use lindera_cc_cedict::embedded::EmbeddedCcCedictLoader;
use lindera_dictionary::loader::DictionaryLoader;
use lindera_dictionary::loader::FSDictionaryLoader;
use lindera_dictionary::loader::user_dictionary::UserDictionaryLoader;
#[cfg(feature = "embed-ipadic")]
use lindera_ipadic::DICTIONARY_NAME as IPADIC_DICTIONARY_NAME;
#[cfg(feature = "embed-ipadic")]
use lindera_ipadic::embedded::EmbeddedIPADICLoader;
#[cfg(feature = "embed-ipadic-neologd")]
use lindera_ipadic_neologd::DICTIONARY_NAME as IPADIC_NEOLOGD_DICTIONARY_NAME;
#[cfg(feature = "embed-ipadic-neologd")]
use lindera_ipadic_neologd::embedded::EmbeddedIPADICNEologdLoader;
#[cfg(feature = "embed-jieba")]
use lindera_jieba::DICTIONARY_NAME as JIEBA_DICTIONARY_NAME;
#[cfg(feature = "embed-jieba")]
use lindera_jieba::embedded::EmbeddedJiebaLoader;
#[cfg(feature = "embed-jumandic")]
use lindera_jumandic::DICTIONARY_NAME as JUMANDIC_DICTIONARY_NAME;
#[cfg(feature = "embed-jumandic")]
use lindera_jumandic::embedded::EmbeddedJumanDicLoader;
#[cfg(feature = "embed-ko-dic")]
use lindera_ko_dic::DICTIONARY_NAME as KO_DIC_DICTIONARY_NAME;
#[cfg(feature = "embed-ko-dic")]
use lindera_ko_dic::embedded::EmbeddedKoDicLoader;
#[cfg(feature = "embed-sudachidict")]
use lindera_sudachidict::DICTIONARY_NAME as SUDACHIDICT_DICTIONARY_NAME;
#[cfg(feature = "embed-sudachidict")]
use lindera_sudachidict::embedded::EmbeddedSudachiDictLoader;
#[cfg(feature = "train")]
#[cfg_attr(docsrs, doc(cfg(feature = "train")))]
pub use lindera_trainer as trainer;
#[cfg(feature = "embed-unidic")]
use lindera_unidic::DICTIONARY_NAME as UNIDIC_DICTIONARY_NAME;
#[cfg(feature = "embed-unidic")]
use lindera_unidic::embedded::EmbeddedUniDicLoader;
#[cfg(feature = "embed-unidic-csj")]
use lindera_unidic_csj::DICTIONARY_NAME as UNIDIC_CSJ_DICTIONARY_NAME;
#[cfg(feature = "embed-unidic-csj")]
use lindera_unidic_csj::embedded::EmbeddedUniDicCsjLoader;
#[cfg(feature = "embed-unidic-cwj")]
use lindera_unidic_cwj::DICTIONARY_NAME as UNIDIC_CWJ_DICTIONARY_NAME;
#[cfg(feature = "embed-unidic-cwj")]
use lindera_unidic_cwj::embedded::EmbeddedUniDicCwjLoader;

use crate::LinderaResult;
use crate::error::{LinderaError, LinderaErrorKind};

// Low-level building blocks of `lindera-dictionary`, exposed inside this
// module so facade users reach them as
// `lindera::dictionary::core::prefix_dictionary::PrefixDictionary` and
// `lindera::dictionary::builder::DictionaryBuilder`. rustdoc inlines them, so
// that they have pages under those paths: it does not link a `no_inline`
// re-export inside a module that another crate (`lindera`) inlines (#1415).
// `break_characters` and `whitespace` give the types of the public fields
// of `LatticeOptions` and of `Segmenter::break_characters`. `assets` is left
// out: it serves the build scripts of the dictionary crates.
pub use lindera_dictionary::dictionary as core;
pub use lindera_dictionary::embedded_dictionary;
pub use lindera_dictionary::{
    break_characters, builder, error, loader, mode, nbest, space_penalty, util, viterbi, whitespace,
};

pub use lindera_dictionary::builder::DictionaryBuilder;
pub use lindera_dictionary::dictionary::metadata::Metadata;
pub use lindera_dictionary::dictionary::schema::{FieldDefinition, FieldType, Schema};
pub use lindera_dictionary::dictionary::{Dictionary, UserDictionary};
pub use lindera_dictionary::viterbi::{Lattice, LexType, WordId};

pub type DictionaryConfig = Value;
pub type UserDictionaryConfig = Value;

/// A dictionary that a feature `embed-<name>` embeds, and whether this build
/// has it.
#[derive(Debug, Clone, Copy)]
struct EmbeddableDictionary {
    /// The name in `embedded://<name>`, as the crate of the dictionary gives
    /// it (`DICTIONARY_NAME`).
    name: &'static str,
    /// The feature that embeds it.
    feature: &'static str,
    /// Whether this build has the feature.
    embedded: bool,
}

/// The dictionaries a build can embed, in the order of [`DictionaryKind`].
/// The names are known without the features, which a build without them
/// needs to say what `embedded://<name>` asks for (#1618).
const EMBEDDABLE_DICTIONARIES: [EmbeddableDictionary; 10] = [
    EmbeddableDictionary {
        name: "ipadic",
        feature: "embed-ipadic",
        embedded: cfg!(feature = "embed-ipadic"),
    },
    EmbeddableDictionary {
        name: "ipadic-neologd",
        feature: "embed-ipadic-neologd",
        embedded: cfg!(feature = "embed-ipadic-neologd"),
    },
    EmbeddableDictionary {
        name: "unidic",
        feature: "embed-unidic",
        embedded: cfg!(feature = "embed-unidic"),
    },
    EmbeddableDictionary {
        name: "unidic-cwj",
        feature: "embed-unidic-cwj",
        embedded: cfg!(feature = "embed-unidic-cwj"),
    },
    EmbeddableDictionary {
        name: "unidic-csj",
        feature: "embed-unidic-csj",
        embedded: cfg!(feature = "embed-unidic-csj"),
    },
    EmbeddableDictionary {
        name: "sudachidict",
        feature: "embed-sudachidict",
        embedded: cfg!(feature = "embed-sudachidict"),
    },
    EmbeddableDictionary {
        name: "jumandic",
        feature: "embed-jumandic",
        embedded: cfg!(feature = "embed-jumandic"),
    },
    EmbeddableDictionary {
        name: "ko-dic",
        feature: "embed-ko-dic",
        embedded: cfg!(feature = "embed-ko-dic"),
    },
    EmbeddableDictionary {
        name: "cc-cedict",
        feature: "embed-cc-cedict",
        embedded: cfg!(feature = "embed-cc-cedict"),
    },
    EmbeddableDictionary {
        name: "jieba",
        feature: "embed-jieba",
        embedded: cfg!(feature = "embed-jieba"),
    },
];

#[derive(Debug, Clone, EnumIter, Deserialize, Serialize, PartialEq, Eq)]
pub enum DictionaryScheme {
    #[cfg(any(
        feature = "embed-ipadic",
        feature = "embed-ipadic-neologd",
        feature = "embed-unidic",
        feature = "embed-unidic-cwj",
        feature = "embed-unidic-csj",
        feature = "embed-sudachidict",
        feature = "embed-jumandic",
        feature = "embed-ko-dic",
        feature = "embed-cc-cedict",
        feature = "embed-jieba",
    ))]
    #[serde(rename = "embedded")]
    Embedded,
    #[serde(rename = "file")]
    File,
}

impl DictionaryScheme {
    pub fn as_str(&self) -> &str {
        match self {
            #[cfg(any(
                feature = "embed-ipadic",
                feature = "embed-ipadic-neologd",
                feature = "embed-unidic",
                feature = "embed-unidic-cwj",
                feature = "embed-unidic-csj",
                feature = "embed-sudachidict",
                feature = "embed-jumandic",
                feature = "embed-ko-dic",
                feature = "embed-cc-cedict",
                feature = "embed-jieba",
            ))]
            DictionaryScheme::Embedded => "embedded",
            DictionaryScheme::File => "file",
        }
    }
}

impl FromStr for DictionaryScheme {
    type Err = LinderaError;
    fn from_str(input: &str) -> Result<DictionaryScheme, Self::Err> {
        match input {
            #[cfg(any(
                feature = "embed-ipadic",
                feature = "embed-ipadic-neologd",
                feature = "embed-unidic",
                feature = "embed-unidic-cwj",
                feature = "embed-unidic-csj",
                feature = "embed-sudachidict",
                feature = "embed-jumandic",
                feature = "embed-ko-dic",
                feature = "embed-cc-cedict",
                feature = "embed-jieba",
            ))]
            "embedded" => Ok(DictionaryScheme::Embedded),
            "file" => Ok(DictionaryScheme::File),
            _ => Err(LinderaErrorKind::Dictionary.with_error(anyhow::anyhow!(
                "Invalid dictionary scheme: {input}; a dictionary is embedded://<name>, file://<path> or a path"
            ))),
        }
    }
}

/// The scheme of a dictionary URI. `embedded` in a build without an
/// embedded dictionary fails as the dictionary it names does
/// ([`embedded_dictionary_error`]), not as a scheme that does not exist.
fn dictionary_scheme(uri: &Url) -> LinderaResult<DictionaryScheme> {
    DictionaryScheme::from_str(uri.scheme()).map_err(|err| {
        if uri.scheme() == "embedded" {
            embedded_dictionary_error(uri.host_str().unwrap_or(""))
        } else {
            err
        }
    })
}

/// The error of `embedded://<name>` when this build cannot load it: the
/// build does not embed the dictionary, and the error names the feature that
/// embeds it, or no dictionary has the name, and the error lists those that
/// do. Either way it says which dictionaries the build embeds. The kind is
/// [`LinderaErrorKind::Dictionary`], as for a dictionary that cannot be
/// loaded.
fn embedded_dictionary_error(name: &str) -> LinderaError {
    let embedded: Vec<&str> = EMBEDDABLE_DICTIONARIES
        .iter()
        .filter(|dictionary| dictionary.embedded)
        .map(|dictionary| dictionary.name)
        .collect();
    let this_build = if embedded.is_empty() {
        "this build embeds no dictionary".to_string()
    } else {
        format!("this build embeds {}", embedded.join(", "))
    };
    let message = match EMBEDDABLE_DICTIONARIES
        .iter()
        .find(|dictionary| dictionary.name == name)
    {
        Some(dictionary) => format!(
            "embedded://{name}: this build does not embed {name}, which the feature {} embeds, and {this_build}; load a built dictionary from its directory instead, such as one of a release",
            dictionary.feature
        ),
        None => format!(
            "embedded://{name}: no dictionary is named {name}; the dictionaries a build can embed are {}, and {this_build}",
            EMBEDDABLE_DICTIONARIES
                .iter()
                .map(|dictionary| dictionary.name)
                .collect::<Vec<_>>()
                .join(", ")
        ),
    };
    LinderaErrorKind::Dictionary.with_error(anyhow::anyhow!(message))
}

/// The error of `embedded://` for a user dictionary, which is never
/// embedded, whatever the build embeds.
fn embedded_user_dictionary_error(uri: &Url) -> LinderaError {
    LinderaErrorKind::Dictionary.with_error(anyhow::anyhow!(
        "{uri}: a user dictionary is not embedded; give the path of its CSV file or of the user dictionary built from it"
    ))
}

#[derive(Debug, Clone, EnumIter, Deserialize, Serialize, PartialEq, Eq)]
pub enum DictionaryKind {
    #[cfg(feature = "embed-ipadic")]
    #[serde(rename = "ipadic")]
    IPADIC,
    #[cfg(feature = "embed-ipadic-neologd")]
    #[serde(rename = "ipadic-neologd")]
    IPADICNEologd,
    #[cfg(feature = "embed-unidic")]
    #[serde(rename = "unidic")]
    UniDic,
    #[cfg(feature = "embed-unidic-cwj")]
    #[serde(rename = "unidic-cwj")]
    UniDicCwj,
    #[cfg(feature = "embed-unidic-csj")]
    #[serde(rename = "unidic-csj")]
    UniDicCsj,
    #[cfg(feature = "embed-sudachidict")]
    #[serde(rename = "sudachidict")]
    SudachiDict,
    #[cfg(feature = "embed-jumandic")]
    #[serde(rename = "jumandic")]
    JumanDic,
    #[cfg(feature = "embed-ko-dic")]
    #[serde(rename = "ko-dic")]
    KoDic,
    #[cfg(feature = "embed-cc-cedict")]
    #[serde(rename = "cc-cedict")]
    CcCedict,
    #[cfg(feature = "embed-jieba")]
    #[serde(rename = "jieba")]
    Jieba,
}

impl DictionaryKind {
    pub fn variants() -> Vec<DictionaryKind> {
        DictionaryKind::iter().collect::<Vec<_>>()
    }

    pub fn contained_variants() -> Vec<DictionaryKind> {
        DictionaryKind::variants()
            .into_iter()
            .filter(|kind| match kind {
                #[cfg(feature = "embed-ipadic")]
                DictionaryKind::IPADIC => cfg!(feature = "embed-ipadic"),
                #[cfg(feature = "embed-ipadic-neologd")]
                DictionaryKind::IPADICNEologd => cfg!(feature = "embed-ipadic-neologd"),
                #[cfg(feature = "embed-unidic")]
                DictionaryKind::UniDic => cfg!(feature = "embed-unidic"),
                #[cfg(feature = "embed-unidic-cwj")]
                DictionaryKind::UniDicCwj => cfg!(feature = "embed-unidic-cwj"),
                #[cfg(feature = "embed-unidic-csj")]
                DictionaryKind::UniDicCsj => cfg!(feature = "embed-unidic-csj"),
                #[cfg(feature = "embed-sudachidict")]
                DictionaryKind::SudachiDict => cfg!(feature = "embed-sudachidict"),
                #[cfg(feature = "embed-jumandic")]
                DictionaryKind::JumanDic => cfg!(feature = "embed-jumandic"),
                #[cfg(feature = "embed-ko-dic")]
                DictionaryKind::KoDic => cfg!(feature = "embed-ko-dic"),
                #[cfg(feature = "embed-cc-cedict")]
                DictionaryKind::CcCedict => cfg!(feature = "embed-cc-cedict"),
                #[cfg(feature = "embed-jieba")]
                DictionaryKind::Jieba => cfg!(feature = "embed-jieba"),
                #[allow(unreachable_patterns)]
                _ => false,
            })
            .collect::<Vec<_>>()
    }

    pub fn as_str(&self) -> &str {
        match self {
            #[cfg(feature = "embed-ipadic")]
            DictionaryKind::IPADIC => IPADIC_DICTIONARY_NAME,
            #[cfg(feature = "embed-ipadic-neologd")]
            DictionaryKind::IPADICNEologd => IPADIC_NEOLOGD_DICTIONARY_NAME,
            #[cfg(feature = "embed-unidic")]
            DictionaryKind::UniDic => UNIDIC_DICTIONARY_NAME,
            #[cfg(feature = "embed-unidic-cwj")]
            DictionaryKind::UniDicCwj => UNIDIC_CWJ_DICTIONARY_NAME,
            #[cfg(feature = "embed-unidic-csj")]
            DictionaryKind::UniDicCsj => UNIDIC_CSJ_DICTIONARY_NAME,
            #[cfg(feature = "embed-sudachidict")]
            DictionaryKind::SudachiDict => SUDACHIDICT_DICTIONARY_NAME,
            #[cfg(feature = "embed-jumandic")]
            DictionaryKind::JumanDic => JUMANDIC_DICTIONARY_NAME,
            #[cfg(feature = "embed-ko-dic")]
            DictionaryKind::KoDic => KO_DIC_DICTIONARY_NAME,
            #[cfg(feature = "embed-cc-cedict")]
            DictionaryKind::CcCedict => CC_CEDICT_DICTIONARY_NAME,
            #[cfg(feature = "embed-jieba")]
            DictionaryKind::Jieba => JIEBA_DICTIONARY_NAME,
            #[allow(unreachable_patterns)]
            _ => "",
        }
    }
}

impl FromStr for DictionaryKind {
    type Err = LinderaError;
    fn from_str(input: &str) -> Result<DictionaryKind, Self::Err> {
        // Use if-else chain instead of match because const &str values
        // are interpreted as variable bindings in match patterns.
        #[cfg(feature = "embed-ipadic")]
        if input == IPADIC_DICTIONARY_NAME {
            return Ok(DictionaryKind::IPADIC);
        }
        #[cfg(feature = "embed-ipadic-neologd")]
        if input == IPADIC_NEOLOGD_DICTIONARY_NAME {
            return Ok(DictionaryKind::IPADICNEologd);
        }
        #[cfg(feature = "embed-unidic")]
        if input == UNIDIC_DICTIONARY_NAME {
            return Ok(DictionaryKind::UniDic);
        }
        #[cfg(feature = "embed-unidic-cwj")]
        if input == UNIDIC_CWJ_DICTIONARY_NAME {
            return Ok(DictionaryKind::UniDicCwj);
        }
        #[cfg(feature = "embed-unidic-csj")]
        if input == UNIDIC_CSJ_DICTIONARY_NAME {
            return Ok(DictionaryKind::UniDicCsj);
        }
        #[cfg(feature = "embed-sudachidict")]
        if input == SUDACHIDICT_DICTIONARY_NAME {
            return Ok(DictionaryKind::SudachiDict);
        }
        #[cfg(feature = "embed-jumandic")]
        if input == JUMANDIC_DICTIONARY_NAME {
            return Ok(DictionaryKind::JumanDic);
        }
        #[cfg(feature = "embed-ko-dic")]
        if input == KO_DIC_DICTIONARY_NAME {
            return Ok(DictionaryKind::KoDic);
        }
        #[cfg(feature = "embed-cc-cedict")]
        if input == CC_CEDICT_DICTIONARY_NAME {
            return Ok(DictionaryKind::CcCedict);
        }
        #[cfg(feature = "embed-jieba")]
        if input == JIEBA_DICTIONARY_NAME {
            return Ok(DictionaryKind::Jieba);
        }
        Err(embedded_dictionary_error(input))
    }
}

/// Resolve the embedded loader for a given dictionary kind.
///
/// # Arguments
///
/// * `dictionary_type` - Which embedded dictionary to load.
///
/// # Returns
///
/// A boxed loader for the requested dictionary kind, or an error if the
/// corresponding `embed-*` feature was not compiled in.
pub fn resolve_embedded_loader(
    dictionary_type: DictionaryKind,
) -> LinderaResult<Box<dyn DictionaryLoader>> {
    match dictionary_type {
        #[cfg(feature = "embed-ipadic")]
        DictionaryKind::IPADIC => Ok(Box::new(EmbeddedIPADICLoader::new())),
        #[cfg(feature = "embed-ipadic-neologd")]
        DictionaryKind::IPADICNEologd => Ok(Box::new(EmbeddedIPADICNEologdLoader::new())),
        #[cfg(feature = "embed-unidic")]
        DictionaryKind::UniDic => Ok(Box::new(EmbeddedUniDicLoader::new())),
        #[cfg(feature = "embed-unidic-cwj")]
        DictionaryKind::UniDicCwj => Ok(Box::new(EmbeddedUniDicCwjLoader::new())),
        #[cfg(feature = "embed-unidic-csj")]
        DictionaryKind::UniDicCsj => Ok(Box::new(EmbeddedUniDicCsjLoader::new())),
        #[cfg(feature = "embed-sudachidict")]
        DictionaryKind::SudachiDict => Ok(Box::new(EmbeddedSudachiDictLoader::new())),
        #[cfg(feature = "embed-jumandic")]
        DictionaryKind::JumanDic => Ok(Box::new(EmbeddedJumanDicLoader::new())),
        #[cfg(feature = "embed-ko-dic")]
        DictionaryKind::KoDic => Ok(Box::new(EmbeddedKoDicLoader::new())),
        #[cfg(feature = "embed-cc-cedict")]
        DictionaryKind::CcCedict => Ok(Box::new(EmbeddedCcCedictLoader::new())),
        #[cfg(feature = "embed-jieba")]
        DictionaryKind::Jieba => Ok(Box::new(EmbeddedJiebaLoader::new())),
    }
}

/// Load a dictionary from a filesystem directory, always doing a plain file
/// read (no memory mapping).
///
/// # Arguments
///
/// * `path` - Path to the directory containing dictionary files.
///
/// # Returns
///
/// A `Dictionary`, or an error if loading fails.
pub fn load_fs_dictionary(path: &Path) -> LinderaResult<Dictionary> {
    load_fs_dictionary_with_options(path, cfg!(feature = "mmap"))
}

/// Load a dictionary from a filesystem directory, optionally via
/// memory-mapped reads. See
/// [`lindera_dictionary::dictionary::Dictionary::load_from_path_with_options`]
/// for exactly which components `use_mmap` does and does not make lazy.
///
/// # Arguments
///
/// * `path` - Path to the directory containing dictionary files.
/// * `use_mmap` - Whether to route the connection-cost matrix and prefix
///   dictionary through memory-mapped reads.
///
/// # Returns
///
/// A `Dictionary`, or an error if loading fails.
pub fn load_fs_dictionary_with_options(path: &Path, use_mmap: bool) -> LinderaResult<Dictionary> {
    let loader = FSDictionaryLoader::new();
    loader.load_from_path_with_options(path, use_mmap)
}

/// Load an embedded dictionary of the given kind.
///
/// # Arguments
///
/// * `kind` - Which embedded dictionary to load.
///
/// # Returns
///
/// A `Dictionary`, or an error if the corresponding `embed-*` feature was
/// not compiled in or loading otherwise fails.
pub fn load_embedded_dictionary(kind: DictionaryKind) -> LinderaResult<Dictionary> {
    let loader = resolve_embedded_loader(kind)?;
    loader
        .load()
        .map_err(|e| LinderaErrorKind::NotFound.with_error(e))
}

/// Load a dictionary from a URI (`embedded://<kind>`, `file://<path>`) or a
/// bare filesystem path.
///
/// Filesystem dictionaries are memory-mapped when the `mmap` feature is on
/// (the default), and read into memory otherwise. To choose, use
/// [`load_dictionary_with_options`].
///
/// # Arguments
///
/// * `uri` - A dictionary URI or bare filesystem path.
///
/// # Returns
///
/// A `Dictionary`, or an error if the URI is invalid or loading fails.
pub fn load_dictionary(uri: &str) -> LinderaResult<Dictionary> {
    load_dictionary_with_options(uri, cfg!(feature = "mmap"))
}

/// Load a dictionary from a URI (`embedded://<kind>`, `file://<path>`) or a
/// bare filesystem path, optionally via memory-mapped reads for filesystem
/// dictionaries. `use_mmap` is silently ignored for `embedded://` URIs,
/// since embedded dictionary data is already a static, zero-copy byte slice
/// baked into the binary.
///
/// # Arguments
///
/// * `uri` - A dictionary URI or bare filesystem path.
/// * `use_mmap` - Whether to route filesystem-loaded dictionaries' connection
///   cost matrix and prefix dictionary through memory-mapped reads.
///
/// # Returns
///
/// A `Dictionary`, or an error if the URI is invalid or loading fails.
pub fn load_dictionary_with_options(uri: &str, use_mmap: bool) -> LinderaResult<Dictionary> {
    // Try to parse as URI first, but only if it looks like a URI
    // (contains "://" or starts with known schemes)
    if uri.contains("://") {
        match Url::parse(uri) {
            Ok(parsed_uri) => {
                // Parse the URI and return the appropriate dictionary
                let scheme = dictionary_scheme(&parsed_uri)?;

                match scheme {
                    #[cfg(any(
                        feature = "embed-ipadic",
                        feature = "embed-ipadic-neologd",
                        feature = "embed-unidic",
                        feature = "embed-unidic-cwj",
                        feature = "embed-unidic-csj",
                        feature = "embed-sudachidict",
                        feature = "embed-jumandic",
                        feature = "embed-ko-dic",
                        feature = "embed-cc-cedict",
                        feature = "embed-jieba",
                    ))]
                    DictionaryScheme::Embedded => {
                        let kind = DictionaryKind::from_str(parsed_uri.host_str().unwrap_or(""))?;

                        // Load the embedded dictionary
                        load_embedded_dictionary(kind)
                    }
                    DictionaryScheme::File => {
                        // Extract path from file:// URL manually
                        let path_str = parsed_uri.path();

                        // Handle Windows paths that might start with /C:/ etc.
                        let path_str =
                            if cfg!(windows) && path_str.len() > 1 && path_str.starts_with('/') {
                                &path_str[1..]
                            } else {
                                path_str
                            };

                        // Decode percent-encoded characters
                        let decoded_path =
                            percent_decode_str(path_str).decode_utf8().map_err(|e| {
                                LinderaErrorKind::Dictionary
                                    .with_error(anyhow::anyhow!("Invalid UTF-8 in path: {e}"))
                            })?;

                        let path = Path::new(decoded_path.as_ref());

                        // Load the file-based dictionary
                        load_fs_dictionary_with_options(path, use_mmap)
                    }
                }
            }
            Err(e) => {
                Err(LinderaErrorKind::Dictionary
                    .with_error(anyhow::anyhow!("Invalid URI format: {e}")))
            }
        }
    } else {
        // Treat it as a file path directly
        let path = Path::new(uri);
        load_fs_dictionary_with_options(path, use_mmap)
    }
}

/// Load a dictionary from the contents of its files, for a program that has
/// them but no directory with them: the assets of an app, the resources of an
/// archive, files embedded in the program.
///
/// Where there is a directory, prefer [`load_dictionary`]: it maps the large
/// files into memory (with the `mmap` feature), while the contents given here
/// stay in memory as a whole.
///
/// # Arguments
///
/// * `files` - The name of each file with its content, such as a
///   `HashMap<String, Vec<u8>>` or an array of pairs. The names are those in
///   the directory of a built dictionary, without the directory:
///   `metadata.json`, `dict.trie` and so on. Other files are ignored. See
///   [`Dictionary::load_from_bytes`](core::Dictionary::load_from_bytes).
///
/// # Returns
///
/// A `Dictionary`, or an error if a file is missing, which the error names,
/// if the dictionary has another format version than this build reads, or if
/// a content is malformed.
///
/// # Example
///
/// ```no_run
/// use std::collections::HashMap;
/// use std::fs;
///
/// use lindera_segmenter::dictionary::load_dictionary_from_bytes;
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let mut files = HashMap::new();
/// for entry in fs::read_dir("/path/to/lindera-ipadic")? {
///     let entry = entry?;
///     let name = entry.file_name().to_string_lossy().into_owned();
///     files.insert(name, fs::read(entry.path())?);
/// }
/// let dictionary = load_dictionary_from_bytes(files)?;
/// # Ok(())
/// # }
/// ```
pub fn load_dictionary_from_bytes<K, D>(
    files: impl IntoIterator<Item = (K, D)>,
) -> LinderaResult<Dictionary>
where
    K: AsRef<str>,
    D: Into<util::Data>,
{
    Dictionary::load_from_bytes(files)
}

pub fn load_user_dictionary_from_csv(
    metadata: &Metadata,
    path: &Path,
) -> LinderaResult<UserDictionary> {
    let builder = DictionaryBuilder::new(metadata.clone());
    UserDictionaryLoader::load_from_csv(builder, path)
}

pub fn load_user_dictionary_from_bin(path: &Path) -> LinderaResult<UserDictionary> {
    UserDictionaryLoader::load_from_bin(path)
}

/// Load a user dictionary from a URI (`file://<path>`) or a bare filesystem
/// path, by its extension: a `.csv` is built with `metadata`, and a `.bin`
/// is loaded as `lindera dictionary build --user` wrote it.
///
/// A `.csv` loaded this way is not checked against a system dictionary's
/// connection matrix until it is combined with one:
/// [`Segmenter::try_new`](crate::segmenter::Segmenter::try_new) then names
/// an entry outside the matrix by its word id. [`load_user_dictionary_for`]
/// checks a `.csv` as it builds it instead, and names the CSV line and
/// surface.
///
/// # Arguments
///
/// * `uri` - A `file://` URI or a bare filesystem path of a `.csv` or `.bin`
///   user dictionary.
/// * `metadata` - The metadata to build a `.csv` with, normally that of the
///   system dictionary the user dictionary is used with.
///
/// # Returns
///
/// The user dictionary, or an error if the URI or the extension is invalid
/// or the file cannot be loaded or built.
pub fn load_user_dictionary(uri: &str, metadata: &Metadata) -> LinderaResult<UserDictionary> {
    load_user_dictionary_with(uri, || DictionaryBuilder::new(metadata.clone()))
}

/// Load a user dictionary for the system dictionary `dictionary` from a URI
/// (`file://<path>`) or a bare filesystem path, as [`load_user_dictionary`]
/// does with `dictionary`'s metadata, and check a `.csv` against
/// `dictionary`'s connection matrix as it is built.
///
/// A `.csv` is built with [`DictionaryBuilder::with_system_matrix`], so a
/// row whose left or right context ID lies outside the matrix fails with an
/// error that names its CSV line and surface, as
/// `lindera dictionary build --user --system-dict` reports it. A `.bin` is loaded as it
/// was built; [`Segmenter::try_new`](crate::segmenter::Segmenter::try_new)
/// checks it when it is combined with `dictionary`, and names an entry
/// outside the matrix by its word id.
///
/// # Arguments
///
/// * `uri` - A `file://` URI or a bare filesystem path of a `.csv` or `.bin`
///   user dictionary.
/// * `dictionary` - The system dictionary the user dictionary is used with.
///
/// # Returns
///
/// The user dictionary, or an error if the URI or the extension is invalid,
/// the file cannot be loaded or built, or a `.csv` row has a context ID
/// outside `dictionary`'s connection matrix.
///
/// # Example
///
/// ```
/// use lindera_segmenter::dictionary::{load_dictionary, load_user_dictionary_for};
/// use lindera_segmenter::mode::Mode;
/// use lindera_segmenter::segmenter::Segmenter;
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// # #[cfg(feature = "embed-ipadic")]
/// # {
/// let dictionary = load_dictionary("embedded://ipadic")?;
/// let user_dictionary = load_user_dictionary_for(
///     "../resources/user_dict/ipadic_simple_userdic.csv",
///     &dictionary,
/// )?;
/// let segmenter = Segmenter::try_new(Mode::Normal, dictionary, Some(user_dictionary))?;
/// # }
/// # Ok(())
/// # }
/// ```
pub fn load_user_dictionary_for(
    uri: &str,
    dictionary: &Dictionary,
) -> LinderaResult<UserDictionary> {
    load_user_dictionary_with(uri, || user_dictionary_builder_for(dictionary))
}

/// Build a user dictionary from the content of a CSV file, as
/// [`load_user_dictionary`] builds one from its path.
///
/// # Arguments
///
/// * `csv` - The content of the CSV file, in UTF-8.
/// * `metadata` - The metadata to build the CSV with, normally that of the
///   system dictionary the user dictionary is used with.
///
/// # Returns
///
/// The user dictionary, or an error if the CSV cannot be built.
pub fn load_user_dictionary_from_bytes(
    csv: &[u8],
    metadata: &Metadata,
) -> LinderaResult<UserDictionary> {
    DictionaryBuilder::new(metadata.clone()).build_user_dict_from_reader(csv)
}

/// Build a user dictionary for the system dictionary `dictionary` from the
/// content of a CSV file, as [`load_user_dictionary_for`] builds one from its
/// path: with the metadata of `dictionary`, and checked against its
/// connection matrix.
///
/// # Arguments
///
/// * `csv` - The content of the CSV file, in UTF-8.
/// * `dictionary` - The system dictionary the user dictionary is used with.
///
/// # Returns
///
/// The user dictionary, or an error if the CSV cannot be built, or if a row
/// has a context ID outside `dictionary`'s connection matrix; the error names
/// its CSV line and surface.
pub fn load_user_dictionary_from_bytes_for(
    csv: &[u8],
    dictionary: &Dictionary,
) -> LinderaResult<UserDictionary> {
    user_dictionary_builder_for(dictionary).build_user_dict_from_reader(csv)
}

/// Load a user dictionary from the content of a `.bin` file, which
/// `lindera dictionary build --user` writes.
///
/// # Arguments
///
/// * `bytes` - The content of the `.bin` file.
///
/// # Returns
///
/// The user dictionary, or an error if the content is not a user dictionary
/// that this build reads.
pub fn load_user_dictionary_bin_from_bytes(bytes: &[u8]) -> LinderaResult<UserDictionary> {
    UserDictionary::load(bytes)
}

/// Make the builder of a user dictionary for the system dictionary
/// `dictionary`: with its metadata, and with its connection matrix to check
/// the context IDs of the rows against.
///
/// # Arguments
///
/// * `dictionary` - The system dictionary the user dictionary is used with.
///
/// # Returns
///
/// The builder.
fn user_dictionary_builder_for(dictionary: &Dictionary) -> DictionaryBuilder {
    DictionaryBuilder::new((*dictionary.metadata).clone())
        .with_system_matrix(&dictionary.connection_cost_matrix)
}

/// Resolve a user dictionary URI or path and load the file by its
/// extension, building a `.csv` with the builder that `builder` makes.
///
/// # Arguments
///
/// * `uri` - A `file://` URI or a bare filesystem path of a `.csv` or `.bin`
///   user dictionary.
/// * `builder` - Makes the builder for a `.csv`. It is called only for a
///   `.csv`, so loading a `.bin` copies no metadata.
///
/// # Returns
///
/// The user dictionary, or an error if the URI or the extension is invalid
/// or the file cannot be loaded or built.
fn load_user_dictionary_with(
    uri: &str,
    builder: impl FnOnce() -> DictionaryBuilder,
) -> LinderaResult<UserDictionary> {
    // Try to parse as URI first, but only if it looks like a URI
    // (contains "://" or starts with known schemes)
    let path = if uri.contains("://") {
        match Url::parse(uri) {
            Ok(parsed_uri) => {
                // A user dictionary is never embedded, so `embedded://` fails
                // the same way in every build.
                if parsed_uri.scheme() == "embedded" {
                    return Err(embedded_user_dictionary_error(&parsed_uri));
                }
                let scheme = DictionaryScheme::from_str(parsed_uri.scheme())?;

                match scheme {
                    DictionaryScheme::File => {
                        // Extract path from file:// URL manually
                        let path_str = parsed_uri.path();

                        // Handle Windows paths that might start with /C:/ etc.
                        let path_str =
                            if cfg!(windows) && path_str.len() > 1 && path_str.starts_with('/') {
                                &path_str[1..]
                            } else {
                                path_str
                            };

                        // Decode percent-encoded characters
                        let decoded_path =
                            percent_decode_str(path_str).decode_utf8().map_err(|e| {
                                LinderaErrorKind::Dictionary
                                    .with_error(anyhow::anyhow!("Invalid UTF-8 in path: {e}"))
                            })?;

                        PathBuf::from(decoded_path.as_ref())
                    }
                    #[cfg(any(
                        feature = "embed-ipadic",
                        feature = "embed-ipadic-neologd",
                        feature = "embed-unidic",
                        feature = "embed-unidic-cwj",
                        feature = "embed-unidic-csj",
                        feature = "embed-sudachidict",
                        feature = "embed-jumandic",
                        feature = "embed-ko-dic",
                        feature = "embed-cc-cedict",
                        feature = "embed-jieba",
                    ))]
                    DictionaryScheme::Embedded => {
                        return Err(embedded_user_dictionary_error(&parsed_uri));
                    }
                }
            }
            Err(e) => {
                return Err(LinderaErrorKind::Dictionary
                    .with_error(anyhow::anyhow!("Invalid URI format: {e}")));
            }
        }
    } else {
        // Treat it as a file path directly
        PathBuf::from(uri)
    };

    // extract file extension
    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .ok_or_else(|| {
            LinderaErrorKind::Args
                .with_error(anyhow::anyhow!("Invalid user dictionary source file"))
        })?;

    match extension {
        "csv" => UserDictionaryLoader::load_from_csv(builder(), &path),
        "bin" => load_user_dictionary_from_bin(&path),
        _ => Err(LinderaErrorKind::Args.with_error(anyhow::anyhow!(
            "Invalid user dictionary source file extension"
        ))),
    }
}

#[cfg(test)]
mod tests {
    /// The errors of a URI whose dictionary this build cannot load: an
    /// embedded dictionary the build does not have, a name that is no
    /// dictionary, a scheme that is unknown, and an embedded user dictionary
    /// (#1618). Each runs with and without an `embed-*` feature.
    mod uri_errors {
        use crate::dictionary::{
            EMBEDDABLE_DICTIONARIES, Metadata, load_dictionary, load_user_dictionary,
        };
        use crate::error::LinderaErrorKind;

        fn dictionary_error(uri: &str) -> (LinderaErrorKind, String) {
            match load_dictionary(uri) {
                Ok(_) => panic!("{uri} was loaded"),
                Err(err) => (err.kind(), err.to_string()),
            }
        }

        fn user_dictionary_error(uri: &str) -> (LinderaErrorKind, String) {
            match load_user_dictionary(uri, &Metadata::default()) {
                Ok(_) => panic!("{uri} was loaded"),
                Err(err) => (err.kind(), err.to_string()),
            }
        }

        /// The dictionaries this build embeds, as the error lists them.
        fn embedded_here() -> String {
            let names: Vec<&str> = EMBEDDABLE_DICTIONARIES
                .iter()
                .filter(|dictionary| dictionary.embedded)
                .map(|dictionary| dictionary.name)
                .collect();
            if names.is_empty() {
                "embeds no dictionary".to_string()
            } else {
                format!("embeds {}", names.join(", "))
            }
        }

        /// A dictionary the build does not embed: the error names it, the
        /// feature that embeds it, the dictionaries of the build, and the
        /// other way to load one, once.
        #[test]
        fn an_embedded_dictionary_the_build_does_not_have_names_its_feature() {
            let Some(missing) = EMBEDDABLE_DICTIONARIES
                .iter()
                .find(|dictionary| !dictionary.embedded)
            else {
                return; // a build with every dictionary embedded
            };
            let uri = format!("embedded://{}", missing.name);
            let (kind, message) = dictionary_error(&uri);
            assert_eq!(kind, LinderaErrorKind::Dictionary, "{message}");
            assert!(
                message.contains(&format!("does not embed {}", missing.name)),
                "{message}"
            );
            assert!(message.contains(missing.feature), "{message}");
            assert!(message.contains(&embedded_here()), "{message}");
            assert!(message.contains("from its directory"), "{message}");
            assert_eq!(message.matches(&uri).count(), 1, "{message}");
            assert!(!message.contains("Invalid dictionary scheme"), "{message}");
        }

        /// A name that is no dictionary: the error lists the ones that a
        /// build can embed.
        #[test]
        fn a_name_that_is_no_dictionary_lists_the_dictionaries() {
            let (kind, message) = dictionary_error("embedded://nosuch");
            assert_eq!(kind, LinderaErrorKind::Dictionary, "{message}");
            assert!(
                message.contains("no dictionary is named nosuch"),
                "{message}"
            );
            for dictionary in EMBEDDABLE_DICTIONARIES {
                assert!(message.contains(dictionary.name), "{message}");
            }
            assert!(message.contains(&embedded_here()), "{message}");
        }

        /// An unknown scheme fails as one, once, with the forms a dictionary
        /// can be given in.
        #[test]
        fn an_unknown_scheme_fails_once() {
            let (kind, message) = dictionary_error("nosuch://ipadic");
            assert_eq!(kind, LinderaErrorKind::Dictionary, "{message}");
            assert_eq!(
                message.matches("Invalid dictionary scheme: nosuch").count(),
                1,
                "{message}"
            );
            assert!(message.contains("embedded://<name>"), "{message}");
        }

        /// A user dictionary is never embedded, whatever the build embeds.
        #[test]
        fn an_embedded_user_dictionary_fails_in_every_build() {
            let (kind, message) = user_dictionary_error("embedded://ipadic");
            assert_eq!(kind, LinderaErrorKind::Dictionary, "{message}");
            assert!(
                message.contains("a user dictionary is not embedded"),
                "{message}"
            );
            assert!(!message.contains("Invalid dictionary scheme"), "{message}");
        }

        /// Each row of the table is the name the crate of the dictionary
        /// gives, when its feature is on, and the rows that say embedded are
        /// the dictionaries `DictionaryKind` knows.
        #[test]
        fn the_table_follows_the_dictionary_crates() {
            let embedded: Vec<&str> = EMBEDDABLE_DICTIONARIES
                .iter()
                .filter(|dictionary| dictionary.embedded)
                .map(|dictionary| dictionary.name)
                .collect();
            let kinds: Vec<String> = crate::dictionary::DictionaryKind::contained_variants()
                .iter()
                .map(|kind| kind.as_str().to_string())
                .collect();
            assert_eq!(embedded, kinds);
            for dictionary in EMBEDDABLE_DICTIONARIES {
                assert_eq!(
                    dictionary.feature,
                    format!("embed-{}", dictionary.name),
                    "{}",
                    dictionary.name
                );
            }
            #[cfg(feature = "embed-ipadic")]
            assert!(embedded.contains(&lindera_ipadic::DICTIONARY_NAME));
            #[cfg(feature = "embed-ipadic-neologd")]
            assert!(embedded.contains(&lindera_ipadic_neologd::DICTIONARY_NAME));
            #[cfg(feature = "embed-unidic")]
            assert!(embedded.contains(&lindera_unidic::DICTIONARY_NAME));
            #[cfg(feature = "embed-unidic-cwj")]
            assert!(embedded.contains(&lindera_unidic_cwj::DICTIONARY_NAME));
            #[cfg(feature = "embed-unidic-csj")]
            assert!(embedded.contains(&lindera_unidic_csj::DICTIONARY_NAME));
            #[cfg(feature = "embed-sudachidict")]
            assert!(embedded.contains(&lindera_sudachidict::DICTIONARY_NAME));
            #[cfg(feature = "embed-jumandic")]
            assert!(embedded.contains(&lindera_jumandic::DICTIONARY_NAME));
            #[cfg(feature = "embed-ko-dic")]
            assert!(embedded.contains(&lindera_ko_dic::DICTIONARY_NAME));
            #[cfg(feature = "embed-cc-cedict")]
            assert!(embedded.contains(&lindera_cc_cedict::DICTIONARY_NAME));
            #[cfg(feature = "embed-jieba")]
            assert!(embedded.contains(&lindera_jieba::DICTIONARY_NAME));
        }
    }

    #[cfg(feature = "embed-ipadic")]
    mod ipadic {
        use std::borrow::Cow;
        use std::path::{Path, PathBuf};

        use crate::dictionary::{
            Dictionary, DictionaryBuilder, load_dictionary, load_user_dictionary_for,
        };
        use crate::mode::Mode;
        use crate::segmenter::Segmenter;

        /// Line 1 lies inside IPADIC's 1316 x 1316 connection matrix (1288 is
        /// its 名詞,固有名詞,一般 context ID); line 2 does not. Line 1's surface
        /// sorts first, so line 2 is the user dictionary's entry 1.
        const CSV_LINE_2_OUT_OF_RANGE: &str = "\
とうきょうスカイツリー駅,1288,1288,-1000,名詞,固有名詞,一般,*,*,*,とうきょうスカイツリー駅,トウキョウスカイツリーエキ,トウキョウスカイツリーエキ
東京スカイツリー,60000,60000,-1000,名詞,固有名詞,一般,*,*,*,東京スカイツリー,トウキョウスカイツリー,トウキョウスカイツリー
";

        fn ipadic() -> Dictionary {
            load_dictionary("embedded://ipadic").unwrap()
        }

        fn write_csv(dir: &Path, csv: &str) -> PathBuf {
            let path = dir.join("userdic.csv");
            std::fs::write(&path, csv).unwrap();
            path
        }

        fn bundled_simple_csv() -> PathBuf {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../resources/user_dict/ipadic_simple_userdic.csv")
        }

        fn surfaces(segmenter: &Segmenter, text: &str) -> Vec<String> {
            segmenter
                .segment(Cow::Borrowed(text))
                .unwrap()
                .into_iter()
                .map(|token| token.surface.to_string())
                .collect()
        }

        /// A `.csv` row outside the system dictionary's matrix fails the load,
        /// and the error names the row's CSV line and surface (#1187).
        #[test]
        fn load_user_dictionary_for_names_the_csv_line_and_surface() {
            let dir = tempfile::tempdir().unwrap();
            let csv = write_csv(dir.path(), CSV_LINE_2_OUT_OF_RANGE);

            let err = match load_user_dictionary_for(csv.to_str().unwrap(), &ipadic()) {
                Ok(_) => panic!("loaded a user dictionary outside the matrix"),
                Err(err) => err.to_string(),
            };
            assert!(
                err.contains(
                    "user dictionary line 2 (surface: '東京スカイツリー'): left context id 60000 \
                     is out of range for the connection matrix (matrix.def size 1316 1316; left \
                     context ids must be below 1316)"
                ),
                "{err}"
            );
        }

        /// A `.csv` inside the matrix loads and segments as the user
        /// dictionary says.
        #[test]
        fn load_user_dictionary_for_loads_a_csv_inside_the_matrix() {
            let dictionary = ipadic();
            let user_dictionary =
                load_user_dictionary_for(bundled_simple_csv().to_str().unwrap(), &dictionary)
                    .unwrap();
            let segmenter =
                Segmenter::try_new(Mode::Normal, dictionary, Some(user_dictionary)).unwrap();

            assert_eq!(
                surfaces(&segmenter, "東京スカイツリー"),
                ["東京スカイツリー"]
            );
        }

        /// A `.bin` is loaded as it was built, without the matrix check;
        /// `Segmenter::try_new` still rejects it, naming the entry by word id.
        #[test]
        fn load_user_dictionary_for_loads_a_bin_as_built() {
            let dictionary = ipadic();
            let dir = tempfile::tempdir().unwrap();
            let csv = write_csv(dir.path(), CSV_LINE_2_OUT_OF_RANGE);
            let bin = dir.path().join("userdic.bin");
            DictionaryBuilder::new((*dictionary.metadata).clone())
                .build_user_dictionary(&csv, &bin)
                .unwrap();

            let user_dictionary =
                load_user_dictionary_for(bin.to_str().unwrap(), &dictionary).unwrap();
            let err = match Segmenter::try_new(Mode::Normal, dictionary, Some(user_dictionary)) {
                Ok(_) => panic!("try_new accepted a user dictionary outside the matrix"),
                Err(err) => err.to_string(),
            };
            assert!(
                err.contains(
                    "user dictionary entry 1 (名詞,固有名詞,一般,*,*,*,東京スカイツリー,\
                     トウキョウスカイツリー,トウキョウスカイツリー): left context id 60000 is out \
                     of range"
                ),
                "{err}"
            );
        }

        /// A `file://` URI resolves to the same file as the bare path.
        #[test]
        fn load_user_dictionary_for_resolves_a_file_uri() {
            let dictionary = ipadic();
            let path = bundled_simple_csv().canonicalize().unwrap();
            let uri = url::Url::from_file_path(&path).unwrap();

            let user_dictionary = load_user_dictionary_for(uri.as_str(), &dictionary).unwrap();
            let segmenter =
                Segmenter::try_new(Mode::Normal, dictionary, Some(user_dictionary)).unwrap();

            assert_eq!(
                surfaces(&segmenter, "東京スカイツリー"),
                ["東京スカイツリー"]
            );
        }
    }
}
