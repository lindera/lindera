//! Shared dictionary-metadata defaults and schema wiring for the bindings.
//!
//! The Python/PHP/Ruby/Node.js `Metadata` wrappers each hard-coded the same
//! default values (name `"default"`, encoding `"UTF-8"`, word cost `-10000`,
//! context ids `1288`, field value `"*"`, two `false` flags) and the same
//! default user-dictionary schema (`surface`/`reading`/`pronunciation`). This
//! module collects that into a single [`CoreMetadata`] the bindings can wrap.

use lindera::dictionary::Metadata;
use lindera::dictionary::core::character_definition::CharDefFormat;
use lindera::dictionary::core::lexicon_format::LexiconFormat;
use lindera::space_penalty::SpacePenaltyConfig;

use crate::schema::CoreSchema;

/// Default dictionary name.
const DEFAULT_NAME: &str = "default";
/// Default character encoding.
const DEFAULT_ENCODING: &str = "UTF-8";
/// Default cost assigned to simple user-dictionary entries.
const DEFAULT_WORD_COST: i16 = -10000;
/// Default left context id for simple user-dictionary entries.
const DEFAULT_LEFT_CONTEXT_ID: u16 = 1288;
/// Default right context id for simple user-dictionary entries.
const DEFAULT_RIGHT_CONTEXT_ID: u16 = 1288;
/// Default value substituted for missing fields.
const DEFAULT_FIELD_VALUE: &str = "*";

/// Returns the default user-dictionary schema (`surface`/`reading`/`pronunciation`).
fn default_user_dictionary_schema() -> CoreSchema {
    CoreSchema::new(vec![
        "surface".to_string(),
        "reading".to_string(),
        "pronunciation".to_string(),
    ])
}

/// Dictionary metadata shared by the bindings.
///
/// Mirrors the binding `Metadata` wrappers as a pure-Rust type (using
/// [`CoreSchema`] for the two schema fields) so each binding can wrap a
/// `CoreMetadata` instead of re-declaring the same defaults and conversions.
/// Converts to and from [`lindera::dictionary::Metadata`]; the optional
/// `model_info` carried by the lindera type is not retained (the bindings do
/// not expose it), nor is `lindera_version`, which the dictionary builder
/// stamps when it writes a dictionary (#1303), nor `context_id_map`, which
/// the builder writes into a dictionary it relabels. `space_penalty`,
/// `skip_whitespace`, `connection_id_mapping`, `char_def_format`,
/// `lexicon_format` and `skip_invalid_encoding` are retained, so a
/// dictionary built from a
/// `metadata.json` that ships left-space penalty rules (ko-dic), turns
/// whitespace skipping off (SudachiDict), enables the relabelling of context
/// IDs (ko-dic, UniDic), selects Sudachi's `char.def` format (SudachiDict,
/// #1388) or Sudachi's lexicon format (SudachiDict, #1389), or skips the
/// rows that are not text in its encoding (the JUMAN dictionary, #1466)
/// keeps them, and so does a user dictionary built with that metadata.
#[derive(Debug, Clone)]
pub struct CoreMetadata {
    /// Dictionary name.
    pub name: String,
    /// Character encoding.
    pub encoding: String,
    /// Default word cost for simple user-dictionary entries.
    pub default_word_cost: i16,
    /// Default left context id for simple user-dictionary entries.
    pub default_left_context_id: u16,
    /// Default right context id for simple user-dictionary entries.
    pub default_right_context_id: u16,
    /// Default value substituted for missing fields.
    pub default_field_value: String,
    /// Whether CSV columns are handled flexibly.
    pub flexible_csv: bool,
    /// Whether entries with invalid cost or id are skipped.
    pub skip_invalid_cost_or_id: bool,
    /// Schema for the main dictionary.
    pub dictionary_schema: CoreSchema,
    /// Schema for the user dictionary.
    pub user_dictionary_schema: CoreSchema,
    /// Left-space penalty rules the dictionary ships (ko-dic carries
    /// mecab-ko-dic's `left-space-penalty-factor`); `None` when it ships none.
    pub space_penalty: Option<SpacePenaltyConfig>,
    /// The dictionary's whitespace-skipping default (`false` for
    /// SudachiDict); `None` when it sets none, which means skipping.
    pub skip_whitespace: Option<bool>,
    /// Whether a system dictionary build relabels the connection matrix's
    /// context IDs by access frequency (`true` for ko-dic and UniDic); see
    /// `DictionaryBuilder::with_context_id_freq`.
    pub connection_id_mapping: bool,
    /// Whether a system dictionary build skips the rows of the lexicons
    /// that are not text in the encoding, instead of failing (`true` for
    /// the JUMAN dictionary, #1466).
    pub skip_invalid_encoding: bool,
    /// The format of the dictionary's `char.def` (#1388): MeCab's, the
    /// default, or Sudachi's (SudachiDict).
    pub char_def_format: CharDefFormat,
    /// The format of the dictionary's lexicons (#1389): MeCab's, the
    /// default, or Sudachi's (SudachiDict), whose escapes the builder
    /// decodes, in the user dictionaries built with this metadata too.
    pub lexicon_format: LexiconFormat,
}

impl CoreMetadata {
    /// Creates metadata, falling back to the binding defaults for any `None`.
    ///
    /// # Arguments
    ///
    /// * `name` - Dictionary name (default: `"default"`).
    /// * `encoding` - Character encoding (default: `"UTF-8"`).
    /// * `default_word_cost` - Word cost for simple user-dictionary entries (default: `-10000`).
    /// * `default_left_context_id` - Left context id for simple user-dictionary entries (default: `1288`).
    /// * `default_right_context_id` - Right context id for simple user-dictionary entries (default: `1288`).
    /// * `default_field_value` - Value substituted for missing fields (default: `"*"`).
    /// * `flexible_csv` - Whether CSV columns are handled flexibly (default: `false`).
    /// * `skip_invalid_cost_or_id` - Whether entries with invalid cost or id are skipped (default: `false`).
    /// * `dictionary_schema` - Schema for the main dictionary (default: [`CoreSchema::create_default`]).
    /// * `user_dictionary_schema` - Schema for the user dictionary (default: `surface`/`reading`/`pronunciation`).
    ///
    /// # Returns
    ///
    /// The new `CoreMetadata`, with no `space_penalty` and no `skip_whitespace`
    /// setting, `connection_id_mapping` and `skip_invalid_encoding` off, and
    /// MeCab's `char.def` and lexicon formats.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        name: Option<String>,
        encoding: Option<String>,
        default_word_cost: Option<i16>,
        default_left_context_id: Option<u16>,
        default_right_context_id: Option<u16>,
        default_field_value: Option<String>,
        flexible_csv: Option<bool>,
        skip_invalid_cost_or_id: Option<bool>,
        dictionary_schema: Option<CoreSchema>,
        user_dictionary_schema: Option<CoreSchema>,
    ) -> Self {
        Self {
            name: name.unwrap_or_else(|| DEFAULT_NAME.to_string()),
            encoding: encoding.unwrap_or_else(|| DEFAULT_ENCODING.to_string()),
            default_word_cost: default_word_cost.unwrap_or(DEFAULT_WORD_COST),
            default_left_context_id: default_left_context_id.unwrap_or(DEFAULT_LEFT_CONTEXT_ID),
            default_right_context_id: default_right_context_id.unwrap_or(DEFAULT_RIGHT_CONTEXT_ID),
            default_field_value: default_field_value
                .unwrap_or_else(|| DEFAULT_FIELD_VALUE.to_string()),
            flexible_csv: flexible_csv.unwrap_or(false),
            skip_invalid_cost_or_id: skip_invalid_cost_or_id.unwrap_or(false),
            dictionary_schema: dictionary_schema.unwrap_or_else(CoreSchema::create_default),
            user_dictionary_schema: user_dictionary_schema
                .unwrap_or_else(default_user_dictionary_schema),
            space_penalty: None,
            skip_whitespace: None,
            connection_id_mapping: false,
            skip_invalid_encoding: false,
            char_def_format: CharDefFormat::Mecab,
            lexicon_format: LexiconFormat::Mecab,
        }
    }

    /// Creates metadata with all binding defaults.
    pub fn create_default() -> Self {
        Self::new(None, None, None, None, None, None, None, None, None, None)
    }
}

impl CoreMetadata {
    /// Returns the left-space penalty rules as a JSON string, for the
    /// bindings' string-valued `to_dict` / `to_hash` / `to_array` /
    /// `to_object` maps.
    ///
    /// # Returns
    ///
    /// The rules serialized as JSON (e.g. `{"rules":[...]}`), or `None` when
    /// the dictionary ships none.
    pub fn space_penalty_json(&self) -> Option<String> {
        self.space_penalty
            .as_ref()
            .and_then(|config| serde_json::to_string(config).ok())
    }
}

impl Default for CoreMetadata {
    /// Returns [`CoreMetadata::create_default`].
    fn default() -> Self {
        Self::create_default()
    }
}

impl From<Metadata> for CoreMetadata {
    /// Converts a lindera [`Metadata`] into a [`CoreMetadata`] (dropping
    /// `model_info`, `lindera_version` and `context_id_map`, keeping
    /// `space_penalty`, `skip_whitespace`, `connection_id_mapping`,
    /// `skip_invalid_encoding`, `char_def_format` and `lexicon_format`).
    fn from(metadata: Metadata) -> Self {
        Self {
            name: metadata.name,
            encoding: metadata.encoding,
            default_word_cost: metadata.default_word_cost,
            default_left_context_id: metadata.default_left_context_id,
            default_right_context_id: metadata.default_right_context_id,
            default_field_value: metadata.default_field_value,
            flexible_csv: metadata.flexible_csv,
            skip_invalid_cost_or_id: metadata.skip_invalid_cost_or_id,
            dictionary_schema: metadata.dictionary_schema.into(),
            user_dictionary_schema: metadata.user_dictionary_schema.into(),
            space_penalty: metadata.space_penalty,
            skip_whitespace: metadata.skip_whitespace,
            connection_id_mapping: metadata.connection_id_mapping,
            skip_invalid_encoding: metadata.skip_invalid_encoding,
            char_def_format: metadata.char_def_format,
            lexicon_format: metadata.lexicon_format,
        }
    }
}

impl From<CoreMetadata> for Metadata {
    /// Converts a [`CoreMetadata`] into a lindera [`Metadata`] (`model_info`,
    /// `lindera_version` and `context_id_map` are `None`; `space_penalty`,
    /// `skip_whitespace`, `connection_id_mapping`, `skip_invalid_encoding`,
    /// `char_def_format` and `lexicon_format` are carried over).
    fn from(metadata: CoreMetadata) -> Self {
        let space_penalty = metadata.space_penalty;
        let skip_whitespace = metadata.skip_whitespace;
        let connection_id_mapping = metadata.connection_id_mapping;
        let skip_invalid_encoding = metadata.skip_invalid_encoding;
        let char_def_format = metadata.char_def_format;
        let lexicon_format = metadata.lexicon_format;
        let mut converted = Metadata::new(
            metadata.name,
            metadata.encoding,
            metadata.default_word_cost,
            metadata.default_left_context_id,
            metadata.default_right_context_id,
            metadata.default_field_value,
            metadata.flexible_csv,
            metadata.skip_invalid_cost_or_id,
            metadata.dictionary_schema.into(),
            metadata.user_dictionary_schema.into(),
        );
        converted.space_penalty = space_penalty;
        converted.skip_whitespace = skip_whitespace;
        converted.connection_id_mapping = connection_id_mapping;
        converted.skip_invalid_encoding = skip_invalid_encoding;
        converted.char_def_format = char_def_format;
        converted.lexicon_format = lexicon_format;
        converted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_default_uses_binding_defaults() {
        let m = CoreMetadata::create_default();
        assert_eq!(m.name, "default");
        assert_eq!(m.encoding, "UTF-8");
        assert_eq!(m.default_word_cost, -10000);
        assert_eq!(m.default_left_context_id, 1288);
        assert_eq!(m.default_right_context_id, 1288);
        assert_eq!(m.default_field_value, "*");
        assert!(!m.flexible_csv);
        assert!(!m.skip_invalid_cost_or_id);
        // The default dictionary schema uses the unified `pos_detail_*` names.
        assert_eq!(m.dictionary_schema.field_count(), 13);
        assert_eq!(m.dictionary_schema.fields()[5], "pos_detail_1");
        assert_eq!(m.user_dictionary_schema.fields().len(), 3);
        assert_eq!(m.user_dictionary_schema.fields()[1], "reading");
    }

    #[test]
    fn new_applies_overrides() {
        let m = CoreMetadata::new(
            Some("custom".to_string()),
            Some("EUC-JP".to_string()),
            Some(-5000),
            Some(100),
            Some(200),
            Some("N/A".to_string()),
            Some(true),
            Some(true),
            None,
            None,
        );
        assert_eq!(m.name, "custom");
        assert_eq!(m.encoding, "EUC-JP");
        assert_eq!(m.default_word_cost, -5000);
        assert_eq!(m.default_left_context_id, 100);
        assert_eq!(m.default_right_context_id, 200);
        assert_eq!(m.default_field_value, "N/A");
        assert!(m.flexible_csv && m.skip_invalid_cost_or_id);
    }

    #[test]
    fn converts_to_and_from_lindera() {
        let m = CoreMetadata::create_default();
        let lindera: Metadata = m.into();
        assert_eq!(lindera.name, "default");
        assert_eq!(lindera.default_left_context_id, 1288);
        assert_eq!(lindera.user_dictionary_schema.field_count(), 3);
        assert!(!lindera.connection_id_mapping);

        let back: CoreMetadata = lindera.into();
        assert_eq!(back.name, "default");
        assert_eq!(back.dictionary_schema.fields()[5], "pos_detail_1");
        assert!(back.space_penalty.is_none());
        assert!(back.space_penalty_json().is_none());
        assert!(back.skip_whitespace.is_none());
        assert!(!back.connection_id_mapping);
        assert_eq!(back.char_def_format, CharDefFormat::Mecab);
        assert_eq!(back.lexicon_format, LexiconFormat::Mecab);
    }

    /// ko-dic's `metadata.json` ships left-space penalty rules; loading it the
    /// way the bindings' `Metadata.from_json_file` does and converting back
    /// for a dictionary build must keep them (#1052).
    #[test]
    fn keeps_space_penalty_from_ko_dic_metadata() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../lindera-ko-dic/metadata.json");
        let json = std::fs::read_to_string(&path).unwrap();
        let metadata: Metadata = serde_json::from_str(&json).unwrap();
        let shipped = metadata.space_penalty.clone().unwrap();
        assert!(!shipped.rules.is_empty());

        let core = CoreMetadata::from(metadata);
        assert_eq!(core.space_penalty.as_ref(), Some(&shipped));
        let as_json = core.space_penalty_json().unwrap();
        assert!(as_json.contains("\"rules\""));
        assert!(as_json.contains("JKS"));

        let rebuilt: Metadata = core.into();
        assert_eq!(rebuilt.space_penalty, Some(shipped));
    }

    /// SudachiDict's `metadata.json` turns whitespace skipping off; the
    /// setting must survive the same round trip as `space_penalty`.
    #[test]
    fn keeps_skip_whitespace_from_sudachidict_metadata() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../lindera-sudachidict/metadata.json");
        let json = std::fs::read_to_string(&path).unwrap();
        let metadata: Metadata = serde_json::from_str(&json).unwrap();
        assert_eq!(metadata.skip_whitespace, Some(false));

        let core = CoreMetadata::from(metadata);
        assert_eq!(core.skip_whitespace, Some(false));
        let rebuilt: Metadata = core.into();
        assert_eq!(rebuilt.skip_whitespace, Some(false));
    }

    /// ko-dic's `metadata.json` enables `connection_id_mapping`; the setting
    /// must survive the same round trip, so that a dictionary the bindings
    /// build from it relabels its context IDs as `lindera dictionary build` does (#1309).
    #[test]
    fn keeps_connection_id_mapping_from_ko_dic_metadata() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../lindera-ko-dic/metadata.json");
        let json = std::fs::read_to_string(&path).unwrap();
        let metadata: Metadata = serde_json::from_str(&json).unwrap();
        assert!(metadata.connection_id_mapping);

        let rebuilt: Metadata = CoreMetadata::from(metadata).into();
        assert!(rebuilt.connection_id_mapping);
    }

    /// The `metadata.json` of the JUMAN dictionary skips the rows that are
    /// not text in its encoding; the setting must survive the same round
    /// trip, so that a dictionary the bindings build from it builds, as
    /// `lindera dictionary build` does: six rows of mecab-jumandic are not UTF-8
    /// (#1466).
    #[test]
    fn keeps_skip_invalid_encoding_from_jumandic_metadata() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../lindera-jumandic/metadata.json");
        let json = std::fs::read_to_string(&path).unwrap();
        let metadata: Metadata = serde_json::from_str(&json).unwrap();
        assert!(metadata.skip_invalid_encoding);

        let rebuilt: Metadata = CoreMetadata::from(metadata).into();
        assert!(rebuilt.skip_invalid_encoding);
        // A dictionary that does not set it keeps failing on such a row.
        assert!(
            !CoreMetadata::new(None, None, None, None, None, None, None, None, None, None)
                .skip_invalid_encoding
        );
        let plain: Metadata =
            CoreMetadata::new(None, None, None, None, None, None, None, None, None, None).into();
        assert!(!plain.skip_invalid_encoding);
    }

    /// SudachiDict's `metadata.json` selects Sudachi's `char.def` format;
    /// the setting must survive the same round trip, so that a dictionary
    /// the bindings build from it reads `char.def` as `lindera dictionary build` does
    /// (#1388).
    #[test]
    fn keeps_char_def_format_from_sudachidict_metadata() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../lindera-sudachidict/metadata.json");
        let json = std::fs::read_to_string(&path).unwrap();
        let metadata: Metadata = serde_json::from_str(&json).unwrap();
        assert_eq!(metadata.char_def_format, CharDefFormat::Sudachi);

        let core = CoreMetadata::from(metadata);
        assert_eq!(core.char_def_format, CharDefFormat::Sudachi);
        let rebuilt: Metadata = core.into();
        assert_eq!(rebuilt.char_def_format, CharDefFormat::Sudachi);
    }

    /// SudachiDict's `metadata.json` selects Sudachi's lexicon format, and
    /// the setting must survive the same round trip, so that a dictionary
    /// the bindings build from it, and a user dictionary built with its
    /// metadata, decode the escapes of the lexicon as `lindera dictionary build` does
    /// (#1389).
    #[test]
    fn keeps_lexicon_format_from_sudachidict_metadata() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../lindera-sudachidict/metadata.json");
        let json = std::fs::read_to_string(&path).unwrap();
        let metadata: Metadata = serde_json::from_str(&json).unwrap();
        assert_eq!(metadata.lexicon_format, LexiconFormat::Sudachi);

        let core = CoreMetadata::from(metadata);
        assert_eq!(core.lexicon_format, LexiconFormat::Sudachi);
        let rebuilt: Metadata = core.into();
        assert_eq!(rebuilt.lexicon_format, LexiconFormat::Sudachi);
    }
}
