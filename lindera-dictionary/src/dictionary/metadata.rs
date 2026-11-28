use rkyv::{Archive, Deserialize as RkyvDeserialize, Serialize as RkyvSerialize};
use serde::{Deserialize, Serialize};

use crate::dictionary::character_definition::CharDefFormat;
use crate::dictionary::context_id_map::ContextIdMap;
use crate::dictionary::lexicon_format::LexiconFormat;
use crate::dictionary::schema::Schema;
use crate::space_penalty::SpacePenaltyConfig;

const DEFAULT_WORD_COST: i16 = -10000;
const DEFAULT_LEFT_CONTEXT_ID: u16 = 1288;
const DEFAULT_RIGHT_CONTEXT_ID: u16 = 1288;
const DEFAULT_FIELD_VALUE: &str = "*";

/// On-disk layout version of a *built* dictionary directory.
///
/// Written into the built `metadata.json` by
/// [`crate::builder::DictionaryBuilder::build_metadata`] and checked by
/// [`Metadata::validate_format_version`] when a dictionary directory is
/// loaded, so that a dictionary built by an incompatible version of this crate
/// fails with a clear message instead of being silently misread. `matrix.mtx`,
/// `dict.vals` and `dict.words` are headerless raw arrays; nothing about them
/// makes a stale file detectable on its own.
///
/// # When to bump this
///
/// Bump on **any** change to the bytes of a built artifact, including:
///
/// - adding, removing or renaming a file in the dictionary directory,
/// - changing a record layout or a value encoding,
/// - upgrading a dependency whose serialized form is written verbatim
///   (`crawdad` for `dict.trie`, `rkyv` for `char_def.bin` and `unk.bin`,
///   `daachorse` inside user dictionary `.bin` files).
///
/// That last case is easy to miss: such a bump changes the artifact bytes
/// without a single line of this crate changing, and the build cache keyed
/// on this constant is what stops a stale automaton from being served to a
/// binary that walks a different layout.
///
/// # History
///
/// * `1` - the layout shipped through v5.x.
/// * `2` - v6.0.0: the system prefix dictionary's daachorse automaton
///   (`dict.da`, value-packed as `offset << 8 | count`) was replaced by a
///   crawdad char-wise trie walked in place (`dict.trie`, keyed by ordinal)
///   plus a `u32` prefix-sum index (`dict.valsidx`). `dict.vals`,
///   `dict.words`, `dict.wordsidx`, `matrix.mtx`, `char_def.bin` and
///   `unk.bin` are unchanged, as are user dictionary `.bin` files.
/// * `3` - v7.0.0: each `char_def.bin` row lists the code point's default
///   category (MeCab's `default_type`) first, then the other categories in
///   category id order; the unknown-word candidates come from the first
///   entry only (#1111). The layout is unchanged, but a version 2 row
///   (category id order) would silently give the wrong default category.
///   The version also covers the earlier 7.0.0 builder changes that kept
///   version 2: the IPADIC `conjugation_type` and `conjugation_form` column
///   names (#1086), entries with whitespace kept (#1094), the last
///   overlapping `char.def` line deciding (#1104) and IPADIC dashes and
///   tildes kept as written (#1130). It also covers a later 7.0.0 change,
///   made before any release read version 3: `char_def.bin` records the
///   format of `char.def` and, in Sudachi's format, the flags of each row
///   (#1388).
pub const DICTIONARY_FORMAT_VERSION: u32 = 3;

/// The format version assumed for a built dictionary whose `metadata.json`
/// predates the `format_version` field.
///
/// Dictionaries built before the field existed are exactly the v5.x layout,
/// which is version 1. Source `metadata.json` files also omit the field, but
/// they describe build *inputs* and are never format-checked -- see
/// [`Metadata::validate_format_version`].
const LEGACY_FORMAT_VERSION: u32 = 1;

/// Returns the format version to assume when `metadata.json` does not carry
/// one.
///
/// # Returns
///
/// [`LEGACY_FORMAT_VERSION`].
fn legacy_format_version() -> u32 {
    LEGACY_FORMAT_VERSION
}

#[derive(Clone, Serialize, Deserialize, Archive, RkyvSerialize, RkyvDeserialize)]

pub struct ModelInfo {
    /// Number of trained feature weights.
    pub feature_count: usize,
    /// Number of labels (vocabulary entries) in the trained model.
    pub label_count: usize,
    /// Highest left context ID used by the model.
    pub max_left_context_id: usize,
    /// Highest right context ID used by the model.
    pub max_right_context_id: usize,
    /// Connection matrix dimensions, formatted as `{rows}x{cols}`.
    pub connection_matrix_size: String,
    /// Version of the model format.
    pub version: String,
    /// Number of training iterations that were run.
    pub training_iterations: u64,
    /// Regularization coefficient used during training.
    pub regularization: f64,
    /// Regularization type used during training: `l1`, `l2` or `elasticnet`
    /// (#1272). Absent from a `model_info` that `lindera dictionary export` wrote before
    /// it recorded the type, and then left out when the metadata is written
    /// again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub regularization_type: Option<String>,
    /// L1 ratio of Elastic Net regularization, present only when
    /// `regularization_type` is `elasticnet` (#1272).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub elastic_net_l1_ratio: Option<f64>,
}

#[derive(Clone, Serialize, Deserialize, Archive, RkyvSerialize, RkyvDeserialize)]

pub struct Metadata {
    /// On-disk layout version of the dictionary directory this metadata was
    /// written into. See [`DICTIONARY_FORMAT_VERSION`].
    ///
    /// Absent from source `metadata.json` files, which describe build inputs
    /// rather than a built dictionary, and absent from dictionaries built
    /// before the field existed; both read back as the legacy version, 1.
    #[serde(default = "legacy_format_version")]
    pub format_version: u32,
    /// Version of Lindera that built the dictionary directory this metadata
    /// was written into, such as `7.0.0` (#1303). `lindera dictionary list` shows it,
    /// and `lindera dictionary download` downloads a dictionary again when it differs
    /// from the CLI's version.
    ///
    /// Absent from source `metadata.json` files and from dictionaries built
    /// before v7.0.0, which read back as `None`, and omitted from the file
    /// when `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lindera_version: Option<String>,
    pub name: String,                  // Name of the dictionary
    pub encoding: String,              // Character encoding
    pub default_word_cost: i16,        // Word cost for simple user dictionary
    pub default_left_context_id: u16,  // Context ID for simple user dictionary
    pub default_right_context_id: u16, // Context ID for simple user dictionary
    pub default_field_value: String,   // Default value for fields in simple user dictionary
    pub flexible_csv: bool,            // Handle CSV columns flexibly
    pub skip_invalid_cost_or_id: bool, // Skip invalid cost or ID
    /// Skip the rows of the lexicon CSV files that are not text in
    /// `encoding`, with a warning that names the file and the line (#1466).
    /// Without it, such a row fails the build of a UTF-8 dictionary, and
    /// for another encoding the bytes without a character become U+FFFD.
    /// mecab-jumandic sets it: six rows of its `AuxV.csv` end a character
    /// after two of its three bytes, in the release itself. Optional and
    /// `false` by default, which is right for a source without such rows:
    /// a wrong `encoding` of a UTF-8 source then fails the build instead of
    /// dropping rows. Omitted from the file when `false`, so existing
    /// `metadata.json` files stay byte-identical.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub skip_invalid_encoding: bool,
    /// Reorder connection-cost context IDs by frequency at build time so that
    /// frequently-used connection-matrix cells cluster in cache. Optional and
    /// defaults to `false`; when `false` the field is omitted from `metadata.json`
    /// so existing files stay byte-identical, and the build output is unchanged.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub connection_id_mapping: bool,
    /// The context-ID permutation that was applied when this dictionary was built.
    ///
    /// Written into the *built* `metadata.json` when `connection_id_mapping` is on, so
    /// that anything compiled later against this dictionary — most importantly a
    /// detailed user dictionary — can be relabeled into the same ID space. Absent (and
    /// omitted from the file) for an un-remapped dictionary, which keeps those builds
    /// byte-identical. Source `metadata.json` files carry only the boolean flag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_id_map: Option<ContextIdMap>,
    pub dictionary_schema: Schema,      // Schema for the dictionary
    pub user_dictionary_schema: Schema, // Schema for user dictionary
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_info: Option<ModelInfo>, // Training model information (optional)
    /// Left-space penalty rules this dictionary ships as its default (see
    /// [`crate::space_penalty`]); ko-dic carries mecab-ko-dic's
    /// `left-space-penalty-factor` here. Optional, and omitted from the file
    /// when absent so existing `metadata.json` files stay byte-identical.
    /// When present, the rules are applied by default: the `lindera`
    /// Segmenter picks them up unless told otherwise, e.g. with
    /// `Segmenter::space_penalty(None)`, the segmenter config value
    /// `"space_penalty": false`, or `lindera tokenize --disable-space-penalty`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub space_penalty: Option<SpacePenaltyConfig>,
    /// Whether the segmenter skips whitespace in the lattice by default (see
    /// `LatticeOptions::skip_whitespace`). `None`, the value of every
    /// dictionary that does not set it, means yes, as MeCab skips
    /// whitespace. SudachiDict sets `false`, because Sudachi keeps whitespace in the
    /// lattice and its costs are tuned for that. Optional, and omitted from
    /// the file when absent, like `space_penalty`. The `lindera` Segmenter
    /// applies it unless told otherwise, e.g. with
    /// `Segmenter::skip_whitespace`, the segmenter config value
    /// `"skip_whitespace"`, or `lindera tokenize --disable-skip-whitespace`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skip_whitespace: Option<bool>,
    /// The format of the dictionary's `char.def` (#1388): MeCab's, the
    /// default (`"mecab"`), or Sudachi's (`"sudachi"`), which the builder
    /// reads as Sudachi does (the union of overlapping lines, `ALL`, the
    /// flags `NOOOVBOW` and `NOOOVEOW`) and which makes the lattice create
    /// unknown words as Sudachi does. SudachiDict sets `"sudachi"`. The
    /// built `char_def.bin` records the format, so the runtime reads it from
    /// there. Omitted from the file when it is MeCab's, so existing
    /// `metadata.json` files stay byte-identical.
    #[serde(default, skip_serializing_if = "CharDefFormat::is_mecab")]
    pub char_def_format: CharDefFormat,
    /// The format of the dictionary's lexicon CSV files (#1389): MeCab's,
    /// the default (`"mecab"`), whose fields are taken as written, or
    /// Sudachi's (`"sudachi"`), whose escapes (a backslash, `u` and four hex
    /// digits, or one to six in braces) the builder decodes in every field,
    /// as Sudachi's dictionary builder does. SudachiDict sets `"sudachi"`.
    /// It applies to the user dictionaries built for the dictionary too, so
    /// the built `metadata.json` keeps it. Omitted from the file when it is
    /// MeCab's, so existing `metadata.json` files stay byte-identical.
    #[serde(default, skip_serializing_if = "LexiconFormat::is_mecab")]
    pub lexicon_format: LexiconFormat,
}

impl Default for Metadata {
    fn default() -> Self {
        // Default metadata values can be adjusted as needed
        Metadata::new(
            "default".to_string(),
            "UTF-8".to_string(),
            DEFAULT_WORD_COST,
            DEFAULT_LEFT_CONTEXT_ID,
            DEFAULT_RIGHT_CONTEXT_ID,
            DEFAULT_FIELD_VALUE.to_string(),
            false,
            false,
            Schema::default(),
            Schema::new(vec![
                "surface".to_string(),
                "reading".to_string(),
                "pronunciation".to_string(),
            ]),
        )
    }
}

impl Metadata {
    /// Creates metadata for a dictionary in the current on-disk format, with
    /// `lindera_version` and every optional setting (`skip_invalid_encoding`,
    /// `connection_id_mapping`,
    /// `context_id_map`, `model_info`, `space_penalty`, `skip_whitespace`)
    /// left unset, and `char_def_format` and `lexicon_format` at MeCab's.
    ///
    /// # Arguments
    ///
    /// * `name` - Name of the dictionary.
    /// * `encoding` - Character encoding of the source CSV files.
    /// * `simple_word_cost` - Word cost for simple user dictionary entries.
    /// * `default_left_context_id` - Left context ID for simple user dictionary entries.
    /// * `default_right_context_id` - Right context ID for simple user dictionary entries.
    /// * `default_field_value` - Value for fields a simple user dictionary entry lacks.
    /// * `flexible_csv` - Whether CSV rows may have a varying number of columns.
    /// * `skip_invalid_cost_or_id` - Whether rows with an invalid cost or context ID are skipped.
    /// * `schema` - Schema of the system dictionary.
    /// * `userdic_schema` - Schema of the user dictionary.
    ///
    /// # Returns
    ///
    /// The new `Metadata`, with `format_version` set to
    /// [`DICTIONARY_FORMAT_VERSION`].
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        name: String,
        encoding: String,
        simple_word_cost: i16,
        default_left_context_id: u16,
        default_right_context_id: u16,
        default_field_value: String,
        flexible_csv: bool,
        skip_invalid_cost_or_id: bool,
        schema: Schema,
        userdic_schema: Schema,
    ) -> Self {
        Self {
            format_version: DICTIONARY_FORMAT_VERSION,
            lindera_version: None,
            encoding,
            default_word_cost: simple_word_cost,
            default_left_context_id,
            default_right_context_id,
            default_field_value,
            dictionary_schema: schema,
            name,
            flexible_csv,
            skip_invalid_cost_or_id,
            skip_invalid_encoding: false,
            connection_id_mapping: false,
            context_id_map: None,
            user_dictionary_schema: userdic_schema,
            model_info: None,
            space_penalty: None,
            skip_whitespace: None,
            char_def_format: CharDefFormat::Mecab,
            lexicon_format: LexiconFormat::Mecab,
        }
    }

    /// Load metadata from binary data (JSON format).
    /// This provides a consistent interface with other dictionary components.
    pub fn load(data: &[u8]) -> crate::LinderaResult<Self> {
        // If data is empty, return an error since metadata is required
        if data.is_empty() {
            return Err(crate::error::LinderaErrorKind::Io
                .with_error(anyhow::anyhow!("Empty metadata data")));
        }

        // Deserialize as JSON
        serde_json::from_slice(data).map_err(|err| {
            crate::error::LinderaErrorKind::Deserialize
                .with_error(anyhow::anyhow!(err))
                .add_context("Failed to deserialize metadata from JSON")
        })
    }

    /// Rejects a built dictionary whose on-disk layout this build cannot read.
    ///
    /// Call this after loading the `metadata.json` of a *built dictionary
    /// directory*. Do **not** call it on a source `metadata.json`: those
    /// describe build inputs (schema, encoding, `flexible_csv` and friends),
    /// carry no `format_version`, and stay valid across format changes.
    ///
    /// Without this check a stale dictionary is not merely unreadable but
    /// silently wrong: `matrix.mtx`, `dict.vals` and `dict.words` are
    /// headerless raw arrays, so an old file of a plausible length decodes
    /// into garbage costs rather than failing.
    ///
    /// # Returns
    ///
    /// `Ok(())` when the dictionary was built with this crate's format
    /// version, otherwise an error naming both versions and how to recover.
    pub fn validate_format_version(&self) -> crate::LinderaResult<()> {
        if self.format_version == DICTIONARY_FORMAT_VERSION {
            return Ok(());
        }

        let hint = if self.format_version < DICTIONARY_FORMAT_VERSION {
            "rebuild it with `lindera dictionary build`, or download a matching prebuilt dictionary with `lindera dictionary download`"
        } else {
            "upgrade Lindera to a version that understands this dictionary"
        };

        Err(crate::error::LinderaErrorKind::Deserialize.with_error(anyhow::anyhow!(
            "Dictionary '{}' has format version {}, but this build of Lindera reads format version {}. To fix this, {hint}.",
            self.name,
            self.format_version,
            DICTIONARY_FORMAT_VERSION,
        )))
    }

    /// Load metadata with fallback to default values.
    /// This is used when feature flags are disabled and data might be empty.
    pub fn load_or_default(data: &[u8], default_fn: fn() -> Self) -> Self {
        if data.is_empty() {
            default_fn()
        } else {
            match Self::load(data) {
                Ok(metadata) => metadata,
                Err(_) => default_fn(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metadata_default() {
        let metadata = Metadata::default();
        assert_eq!(metadata.name, "default");
        // Schema no longer has name field
        assert!(metadata.space_penalty.is_none());
    }

    /// `space_penalty` is optional: absent from the file it reads as `None`
    /// and is not written back, so dictionaries without rules stay
    /// byte-identical; present, it round-trips.
    #[test]
    fn space_penalty_is_optional_and_round_trips() {
        use crate::space_penalty::{SpacePenaltyConfig, SpacePenaltyRule};

        let without = serde_json::to_string(&Metadata::default()).unwrap();
        assert!(!without.contains("space_penalty"));
        let parsed: Metadata = serde_json::from_str(&without).unwrap();
        assert!(parsed.space_penalty.is_none());

        let rules = SpacePenaltyConfig::new(vec![
            SpacePenaltyRule::new(["EP", "EC"], 3000),
            SpacePenaltyRule::new(["JKS"], 6000),
        ]);
        let metadata = Metadata {
            space_penalty: Some(rules.clone()),
            ..Metadata::default()
        };
        let json = serde_json::to_string(&metadata).unwrap();
        assert!(json.contains("\"space_penalty\""));
        let parsed: Metadata = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.space_penalty, Some(rules));

        // The hand-written form used in a dictionary crate's metadata.json.
        let mut value = serde_json::to_value(Metadata::default()).unwrap();
        value["space_penalty"] = serde_json::json!({
            "rules": [{ "pos": ["JKB", "JX"], "cost": 6000 }]
        });
        let parsed: Metadata = serde_json::from_value(value).unwrap();
        assert_eq!(parsed.space_penalty.unwrap().cost_for_tag("JX"), 6000);
    }

    /// `skip_whitespace` is optional in the same way: absent it reads as
    /// `None` and is not written back; present, it round-trips.
    #[test]
    fn skip_whitespace_is_optional_and_round_trips() {
        let without = serde_json::to_string(&Metadata::default()).unwrap();
        assert!(!without.contains("skip_whitespace"));
        let parsed: Metadata = serde_json::from_str(&without).unwrap();
        assert_eq!(parsed.skip_whitespace, None);

        for value in [false, true] {
            let metadata = Metadata {
                skip_whitespace: Some(value),
                ..Metadata::default()
            };
            let json = serde_json::to_string(&metadata).unwrap();
            assert!(json.contains(&format!("\"skip_whitespace\":{value}")));
            let parsed: Metadata = serde_json::from_str(&json).unwrap();
            assert_eq!(parsed.skip_whitespace, Some(value));
        }
    }

    /// `char_def_format` is MeCab's when absent, is not written for MeCab's,
    /// and round-trips as `"sudachi"` (#1388). An unknown format is an
    /// error, rather than silently MeCab's.
    #[test]
    fn char_def_format_is_optional_and_round_trips() {
        let without = serde_json::to_string(&Metadata::default()).unwrap();
        assert!(!without.contains("char_def_format"), "{without}");
        let parsed = Metadata::load(without.as_bytes()).unwrap();
        assert_eq!(parsed.char_def_format, CharDefFormat::Mecab);

        let metadata = Metadata {
            char_def_format: CharDefFormat::Sudachi,
            ..Metadata::default()
        };
        let json = serde_json::to_string(&metadata).unwrap();
        assert!(json.contains("\"char_def_format\":\"sudachi\""), "{json}");
        let parsed = Metadata::load(json.as_bytes()).unwrap();
        assert_eq!(parsed.char_def_format, CharDefFormat::Sudachi);

        let explicit = without.replacen('{', "{\"char_def_format\":\"mecab\",", 1);
        let parsed = Metadata::load(explicit.as_bytes()).unwrap();
        assert_eq!(parsed.char_def_format, CharDefFormat::Mecab);

        let unknown = without.replacen('{', "{\"char_def_format\":\"juman\",", 1);
        assert!(Metadata::load(unknown.as_bytes()).is_err());
    }

    /// `lexicon_format` is MeCab's when absent, is not written for MeCab's,
    /// and round-trips as `"sudachi"` (#1389). An unknown format is an
    /// error, rather than silently MeCab's.
    #[test]
    fn lexicon_format_is_optional_and_round_trips() {
        let without = serde_json::to_string(&Metadata::default()).unwrap();
        assert!(!without.contains("lexicon_format"), "{without}");
        let parsed = Metadata::load(without.as_bytes()).unwrap();
        assert_eq!(parsed.lexicon_format, LexiconFormat::Mecab);

        let metadata = Metadata {
            lexicon_format: LexiconFormat::Sudachi,
            ..Metadata::default()
        };
        let json = serde_json::to_string(&metadata).unwrap();
        assert!(json.contains("\"lexicon_format\":\"sudachi\""), "{json}");
        let parsed = Metadata::load(json.as_bytes()).unwrap();
        assert_eq!(parsed.lexicon_format, LexiconFormat::Sudachi);

        let explicit = without.replacen('{', "{\"lexicon_format\":\"mecab\",", 1);
        let parsed = Metadata::load(explicit.as_bytes()).unwrap();
        assert_eq!(parsed.lexicon_format, LexiconFormat::Mecab);

        let unknown = without.replacen('{', "{\"lexicon_format\":\"juman\",", 1);
        assert!(Metadata::load(unknown.as_bytes()).is_err());
    }

    /// `lindera_version` is absent from source `metadata.json` files and from
    /// dictionaries built before v7.0.0: absent it reads as `None` and is not
    /// written back; present, it round-trips (#1303).
    #[test]
    fn lindera_version_is_optional_and_round_trips() {
        let without = serde_json::to_string(&Metadata::default()).unwrap();
        assert!(!without.contains("lindera_version"), "{without}");
        let parsed = Metadata::load(without.as_bytes()).unwrap();
        assert_eq!(parsed.lindera_version, None);

        let metadata = Metadata {
            lindera_version: Some("7.0.0".to_string()),
            ..Metadata::default()
        };
        let json = serde_json::to_string(&metadata).unwrap();
        assert!(json.contains("\"lindera_version\":\"7.0.0\""), "{json}");
        let parsed = Metadata::load(json.as_bytes()).unwrap();
        assert_eq!(parsed.lindera_version.as_deref(), Some("7.0.0"));
    }

    /// A source `metadata.json` -- the hand-written kind checked into each
    /// dictionary crate -- carries no `format_version` and must keep parsing.
    #[test]
    fn metadata_without_format_version_reads_as_legacy() {
        let json = serde_json::to_value(Metadata::default()).unwrap();
        let mut object = json.as_object().unwrap().clone();
        object.remove("format_version");
        let without = serde_json::to_vec(&object).unwrap();

        let metadata = Metadata::load(&without).unwrap();
        assert_eq!(metadata.format_version, LEGACY_FORMAT_VERSION);
    }

    /// v5.x shipped the format that is now version 1, so a dictionary built
    /// before the field existed must still load. If this fails after a bump of
    /// [`DICTIONARY_FORMAT_VERSION`], that is correct and expected -- the test
    /// documents the boundary rather than pinning it.
    #[test]
    fn legacy_version_is_the_first_format_version() {
        assert_eq!(LEGACY_FORMAT_VERSION, 1);
    }

    #[test]
    fn validate_format_version_accepts_the_current_version() {
        let metadata = Metadata::default();
        assert_eq!(metadata.format_version, DICTIONARY_FORMAT_VERSION);
        assert!(metadata.validate_format_version().is_ok());
    }

    #[test]
    fn validate_format_version_rejects_an_older_dictionary() {
        let metadata = Metadata {
            name: "ipadic".to_string(),
            format_version: DICTIONARY_FORMAT_VERSION - 1,
            ..Metadata::default()
        };

        let err = metadata.validate_format_version().unwrap_err().to_string();
        assert!(err.contains("ipadic"), "{err}");
        assert!(err.contains("lindera dictionary build"), "{err}");
    }

    #[test]
    fn validate_format_version_rejects_a_newer_dictionary() {
        let metadata = Metadata {
            format_version: DICTIONARY_FORMAT_VERSION + 1,
            ..Metadata::default()
        };

        let err = metadata.validate_format_version().unwrap_err().to_string();
        assert!(err.contains("upgrade Lindera"), "{err}");
    }

    /// A `model_info` object emitted by the current exporter carries no
    /// `updated_at`; the struct must accept it (#981).
    ///
    /// Before #981 `updated_at` was a required field, so removing it from the
    /// writer alone would have broken loading of every newly exported
    /// `metadata.json`.
    #[test]
    fn model_info_without_updated_at_parses() {
        let json = serde_json::json!({
            "feature_count": 4,
            "label_count": 1,
            "max_left_context_id": 63,
            "max_right_context_id": 63,
            "connection_matrix_size": "64x64",
            "version": "1.0.0",
            "training_iterations": 10,
            "regularization": 0.01,
        });
        let info: ModelInfo = serde_json::from_value(json).unwrap();
        assert_eq!(info.feature_count, 4);
        assert_eq!(info.version, "1.0.0");
    }

    /// A legacy `model_info` that still carries `updated_at` must keep
    /// parsing: serde tolerates unknown fields here, which is what protects
    /// dictionaries built before #981.
    #[test]
    fn model_info_with_legacy_updated_at_still_parses() {
        let json = serde_json::json!({
            "feature_count": 4,
            "label_count": 1,
            "max_left_context_id": 63,
            "max_right_context_id": 63,
            "connection_matrix_size": "64x64",
            "version": "1.0.0",
            "training_iterations": 10,
            "regularization": 0.01,
            "updated_at": 1773881523u64,
        });
        let info: ModelInfo = serde_json::from_value(json).unwrap();
        assert_eq!(info.training_iterations, 10);
    }

    /// A `model_info` written before the regularization type was recorded
    /// still parses, and writing it back does not add the new fields, so the
    /// `metadata.json` of a dictionary built from it stays as it was (#1272).
    #[test]
    fn model_info_without_the_regularization_type_parses_and_stays_without_it() {
        let json = serde_json::json!({
            "feature_count": 4,
            "label_count": 1,
            "max_left_context_id": 63,
            "max_right_context_id": 63,
            "connection_matrix_size": "64x64",
            "version": "2.0.0",
            "training_iterations": 10,
            "regularization": 0.01,
        });
        let info: ModelInfo = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(info.regularization_type, None);
        assert_eq!(info.elastic_net_l1_ratio, None);
        assert_eq!(serde_json::to_value(&info).unwrap(), json);
    }

    /// A `model_info` that records the regularization type, and the Elastic
    /// Net ratio, keeps both through a JSON round trip (#1272).
    #[test]
    fn model_info_keeps_the_regularization_type_and_the_ratio() {
        let json = serde_json::json!({
            "feature_count": 4,
            "label_count": 1,
            "max_left_context_id": 63,
            "max_right_context_id": 63,
            "connection_matrix_size": "64x64",
            "version": "3.0.0",
            "training_iterations": 10,
            "regularization": 1.0,
            "regularization_type": "elasticnet",
            "elastic_net_l1_ratio": 0.3,
        });
        let info: ModelInfo = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(info.regularization_type.as_deref(), Some("elasticnet"));
        assert_eq!(info.elastic_net_l1_ratio, Some(0.3));
        assert_eq!(serde_json::to_value(&info).unwrap(), json);
    }

    /// The version must survive a JSON round trip; a `skip_serializing_if`
    /// added by accident would make every built dictionary claim to be legacy.
    #[test]
    fn format_version_round_trips_through_json() {
        let metadata = Metadata {
            format_version: 7,
            ..Metadata::default()
        };

        let json = serde_json::to_vec(&metadata).unwrap();
        assert_eq!(Metadata::load(&json).unwrap().format_version, 7);
    }

    /// A `metadata.json` written before 7.0.0 still carries
    /// `normalize_details`, which was removed (#1106). Every way Lindera and
    /// its bindings read the file ignores the field: `Metadata::load` (built
    /// dictionaries, WASM), `serde_json::from_str` (the bindings'
    /// `from_json_file`) and `serde_json::from_reader` (`lindera dictionary build`).
    /// Writing the metadata back drops the field.
    #[test]
    fn metadata_json_with_the_removed_normalize_details_field_loads() {
        let json = r#"{
            "name": "ipadic",
            "encoding": "UTF-8",
            "default_word_cost": -10000,
            "default_left_context_id": 1288,
            "default_right_context_id": 1288,
            "default_field_value": "*",
            "flexible_csv": true,
            "skip_invalid_cost_or_id": false,
            "normalize_details": true,
            "dictionary_schema": {"fields": ["surface", "left_context_id", "right_context_id", "cost", "part_of_speech"]},
            "user_dictionary_schema": {"fields": ["surface", "part_of_speech", "reading"]}
        }"#;

        let loaded = [
            Metadata::load(json.as_bytes()).unwrap(),
            serde_json::from_str::<Metadata>(json).unwrap(),
            serde_json::from_reader::<_, Metadata>(json.as_bytes()).unwrap(),
        ];

        for metadata in loaded {
            assert_eq!(metadata.name, "ipadic");
            assert!(metadata.flexible_csv);
            assert_eq!(metadata.dictionary_schema.field_count(), 5);
            let written = serde_json::to_value(&metadata).unwrap();
            assert!(written.get("normalize_details").is_none());
        }
    }

    #[test]
    fn test_metadata_new() {
        let schema = Schema::default();
        let metadata = Metadata::new(
            "TestDict".to_string(),
            "UTF-8".to_string(),
            -10000,
            0,
            0,
            "*".to_string(),
            false,
            false,
            schema.clone(),
            Schema::new(vec!["surface".to_string(), "reading".to_string()]),
        );
        assert_eq!(metadata.name, "TestDict");
        // Schema no longer has name field
    }

    #[test]
    fn test_metadata_serialization() {
        let metadata = Metadata::default();

        // Test serialization
        let serialized = serde_json::to_string(&metadata).unwrap();
        assert!(serialized.contains("default"));
        assert!(serialized.contains("schema"));
        assert!(serialized.contains("name"));

        // Test deserialization
        let deserialized: Metadata = serde_json::from_str(&serialized).unwrap();
        assert_eq!(deserialized.name, "default");
        // Schema no longer has name field
    }
}
