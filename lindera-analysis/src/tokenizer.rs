use std::borrow::Cow;
use std::env;
use std::ffi::OsString;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use crate::character_filter::{BoxCharacterFilter, CharacterFilterLoader, OffsetMapping};
use crate::token_filter::{BoxTokenFilter, TokenFilterLoader};
use lindera_segmenter::LinderaResult;
use lindera_segmenter::config::{Key, Takes, check_keys, report, shown, warn_once};
use lindera_segmenter::dictionary::{Dictionary, Lattice, UserDictionary};
use lindera_segmenter::error::LinderaErrorKind;
use lindera_segmenter::mode::Mode;
use lindera_segmenter::segmenter::Segmenter;
use lindera_segmenter::space_penalty::SpacePenaltyConfig;
use lindera_segmenter::token::Token;

pub type TokenizerConfig = Value;

/// The keys of a [`TokenizerConfig`].
const TOKENIZER_KEYS: [Key; 3] = [
    ("segmenter", Takes::CheckedByReader),
    ("character_filters", Takes::List),
    ("token_filters", Takes::List),
];

/// The keys of a filter in the lists of a [`TokenizerConfig`]. The filter
/// checks its `args`.
const FILTER_KEYS: [Key; 2] = [("kind", Takes::String), ("args", Takes::CheckedByReader)];

/// Reports the mistakes in a configuration that its readers in this module
/// ignore: a key they do not read, filters that are not in a list, and a
/// filter without `kind` (#1728). The segmenter and the filters report the
/// ones in their parts.
///
/// # Arguments
///
/// * `config` - The configuration.
///
/// # Returns
///
/// As [`check_keys`].
fn check_config(config: &Map<String, Value>) -> LinderaResult<()> {
    check_keys("the tokenizer configuration", config, &TOKENIZER_KEYS)?;
    for list in ["character_filters", "token_filters"] {
        let filters = config.get(list).and_then(Value::as_array);
        for (index, filter) in filters.into_iter().flatten().enumerate() {
            let place = format!("`{list}[{index}]`");
            let Value::Object(filter) = filter else {
                report(format_args!(
                    "{place} must be a mapping with `kind`, got {}",
                    shown(filter)
                ))?;
                continue;
            };
            check_keys(&place, filter, &FILTER_KEYS)?;
            if filter.get("kind").is_none_or(Value::is_null) {
                report(format_args!("{place} has no `kind`"))?;
            }
        }
    }
    Ok(())
}

fn yaml_to_config(file_path: &Path) -> LinderaResult<TokenizerConfig> {
    let mut input_read = File::open(file_path).map_err(|err| {
        LinderaErrorKind::Io.with_error(err).add_context(format!(
            "Failed to open tokenizer config file: {}",
            file_path.display()
        ))
    })?;

    let mut buffer = Vec::new();
    input_read.read_to_end(&mut buffer).map_err(|err| {
        LinderaErrorKind::Io.with_error(err).add_context(format!(
            "Failed to read tokenizer config file: {}",
            file_path.display()
        ))
    })?;

    match serde_yaml_ng::from_slice::<serde_yaml_ng::Value>(&buffer) {
        Ok(value) => {
            // Check if the value is a mapping.
            match value {
                serde_yaml_ng::Value::Mapping(_) => {
                    Ok(serde_json::to_value(value).map_err(|err| {
                        LinderaErrorKind::Deserialize
                            .with_error(err)
                            .add_context(format!(
                                "Failed to convert YAML to JSON for config file: {}",
                                file_path.display()
                            ))
                    })?)
                }
                _ => Err(LinderaErrorKind::Deserialize
                    .with_error(anyhow::anyhow!("Invalid YAML"))
                    .add_context(format!(
                        "Config file must contain a YAML mapping: {}",
                        file_path.display()
                    ))),
            }
        }
        Err(err) => Err(LinderaErrorKind::Deserialize
            .with_error(err)
            .add_context(format!(
                "Failed to parse YAML config file: {}",
                file_path.display()
            ))),
    }
}

/// Returns the default configuration as a `serde_json::Value`.
fn empty_config() -> Value {
    json!({
        "segmenter": {},
        "character_filters": [],
        "token_filters": []
    })
}

/// Makes the configuration one that the builder can write its settings into:
/// a mapping with a mapping `segmenter` and the two lists of filters.
///
/// A list of filters that is not a list is taken as an empty one: a key
/// without a value (`character_filters:` alone) is `null` in YAML, and a
/// filter appended to it would be dropped without a word (#1699). Another
/// value than `null` is reported before it is replaced.
///
/// # Arguments
///
/// * `config` - The configuration. `null` is an empty one, for `segmenter`
///   too.
///
/// # Returns
///
/// The configuration, or an error when it or its `segmenter` is another
/// value than a mapping, into which a setter cannot write (#1721).
fn ensure_keys(config: Value) -> LinderaResult<Value> {
    let mut config = mapping_or_empty(config, "the tokenizer configuration")?;
    check_config(&config)?;
    let segmenter = config.remove("segmenter").unwrap_or_default();
    let segmenter = mapping_or_empty(segmenter, "`segmenter` of the tokenizer configuration")?;
    config.insert("segmenter".to_string(), Value::Object(segmenter));

    for filters in ["character_filters", "token_filters"] {
        let list = config.entry(filters).or_insert_with(|| json!([]));
        if !list.is_array() {
            *list = json!([]);
        }
    }

    Ok(Value::Object(config))
}

/// Reads a value of the configuration that must be a mapping.
///
/// # Arguments
///
/// * `value` - The value.
/// * `name` - What the value is, for the error.
///
/// # Returns
///
/// The mapping, which is empty for `null`, or an error that says what the
/// value is and what it is of.
fn mapping_or_empty(value: Value, name: &str) -> LinderaResult<Map<String, Value>> {
    let got = match value {
        Value::Object(mapping) => return Ok(mapping),
        Value::Null => return Ok(Map::new()),
        Value::Bool(_) => "a boolean",
        Value::Number(_) => "a number",
        Value::String(_) => "a string",
        Value::Array(_) => "a list",
    };
    Err(LinderaErrorKind::Deserialize
        .with_error(anyhow::anyhow!("{name} must be a mapping, got {got}")))
}

/// Environment variable naming the YAML configuration file that
/// [`TokenizerBuilder::new`] reads.
const CONFIG_FILE_ENV: &str = "LINDERA_CONFIG_FILE";

/// The former name of [`CONFIG_FILE_ENV`], read with a deprecation warning
/// when that is not set, until v8.0.0 (#1304).
const DEPRECATED_CONFIG_PATH_ENV: &str = "LINDERA_CONFIG_PATH";

/// The warning for a configuration file named by
/// [`DEPRECATED_CONFIG_PATH_ENV`] alone.
const CONFIG_PATH_DEPRECATED_WARNING: &str = "Warning: LINDERA_CONFIG_PATH is deprecated and will be removed in v8.0.0; set LINDERA_CONFIG_FILE instead";

/// The warning for [`DEPRECATED_CONFIG_PATH_ENV`] set next to
/// [`CONFIG_FILE_ENV`].
const CONFIG_PATH_IGNORED_WARNING: &str = "Warning: LINDERA_CONFIG_PATH is ignored because LINDERA_CONFIG_FILE is set; LINDERA_CONFIG_PATH is deprecated and will be removed in v8.0.0";

/// The configuration file [`TokenizerBuilder::new`] reads, and the warning
/// it writes about [`DEPRECATED_CONFIG_PATH_ENV`].
#[derive(Debug, PartialEq, Eq)]
struct ConfigFileChoice {
    /// The configuration file to read, or `None` for an empty configuration.
    path: Option<PathBuf>,
    /// The warning to write, if the deprecated variable is set.
    warning: Option<&'static str>,
}

/// Chooses the configuration file from the values of [`CONFIG_FILE_ENV`]
/// and [`DEPRECATED_CONFIG_PATH_ENV`]. The caller reads the environment, so
/// that every combination can be tested without changing it.
///
/// # Arguments
///
/// * `config_file` - The value of `LINDERA_CONFIG_FILE`, if set.
/// * `config_path` - The value of `LINDERA_CONFIG_PATH`, if set.
///
/// # Returns
///
/// `LINDERA_CONFIG_FILE` when it is set, with a warning that
/// `LINDERA_CONFIG_PATH` is ignored if that is set too; otherwise
/// `LINDERA_CONFIG_PATH`, with a deprecation warning; and no file when
/// neither is set.
fn choose_config_file(
    config_file: Option<OsString>,
    config_path: Option<OsString>,
) -> ConfigFileChoice {
    match (config_file, config_path) {
        (Some(file), path) => ConfigFileChoice {
            path: Some(PathBuf::from(file)),
            warning: path.map(|_| CONFIG_PATH_IGNORED_WARNING),
        },
        (None, Some(path)) => ConfigFileChoice {
            path: Some(PathBuf::from(path)),
            warning: Some(CONFIG_PATH_DEPRECATED_WARNING),
        },
        (None, None) => ConfigFileChoice {
            path: None,
            warning: None,
        },
    }
}

#[derive(Debug)]
pub struct TokenizerBuilder {
    config: TokenizerConfig,
}

impl TokenizerBuilder {
    /// Creates a builder from the YAML configuration file named by the
    /// `LINDERA_CONFIG_FILE` environment variable, or with an empty
    /// configuration when it is not set.
    ///
    /// The former name, `LINDERA_CONFIG_PATH`, is read when
    /// `LINDERA_CONFIG_FILE` is not set, with a deprecation warning on
    /// stderr; it will be removed in v8.0.0. When both are set,
    /// `LINDERA_CONFIG_FILE` is read, and the warning says that
    /// `LINDERA_CONFIG_PATH` is ignored. The warning is written at most once
    /// per process.
    ///
    /// A library should make its builder with [`Self::from_config`] instead,
    /// so that its tokens do not depend on the environment.
    ///
    /// # Returns
    ///
    /// The builder, or an error if the configuration file cannot be read or
    /// is not a YAML mapping.
    pub fn new() -> LinderaResult<Self> {
        let choice = choose_config_file(
            env::var_os(CONFIG_FILE_ENV),
            env::var_os(DEPRECATED_CONFIG_PATH_ENV),
        );
        if let Some(warning) = choice.warning {
            warn_once(warning);
        }
        match choice.path {
            Some(path) => Self::from_file(&path),
            None => Ok(Self {
                config: empty_config(),
            }),
        }
    }

    /// Creates a builder from a YAML configuration file. It does not read the
    /// environment, as [`Self::new`] does.
    ///
    /// # Arguments
    ///
    /// * `file_path` - The configuration file.
    ///
    /// # Returns
    ///
    /// The builder, or an error if the file cannot be read or is not a YAML
    /// mapping, or if its `segmenter` is not a mapping.
    pub fn from_file(file_path: &Path) -> LinderaResult<Self> {
        // The file is a mapping, so the error is about its `segmenter`.
        let config = ensure_keys(yaml_to_config(file_path)?).map_err(|err| {
            err.add_context(format!(
                "`segmenter` of the config file must be a YAML mapping: {}",
                file_path.display()
            ))
        })?;

        Ok(TokenizerBuilder { config })
    }

    /// Creates a builder from a configuration: what a configuration file
    /// holds, as a value.
    ///
    /// It does not read the environment, as [`Self::new`] does, so a library
    /// that makes a tokenizer with settings of its own should use it: with an
    /// empty configuration, `json!({})`, the builder has no settings but the
    /// ones set on it, whatever `LINDERA_CONFIG_FILE` names (#1721).
    ///
    /// # Arguments
    ///
    /// * `config` - The configuration, a mapping whose keys `segmenter`,
    ///   `character_filters` and `token_filters` can each be left out. `null`
    ///   is an empty configuration.
    ///
    /// # Returns
    ///
    /// The builder, or an error if the configuration or its `segmenter` is not
    /// a mapping. [`Self::build`] reports a dictionary, a mode or a filter
    /// that is invalid. What is ignored, such as a key it does not know or
    /// filters that are not in a list, is reported in a warning on stderr, as
    /// for a file, once per process; in v8.0.0 it will be an error.
    pub fn from_config(config: TokenizerConfig) -> LinderaResult<Self> {
        Ok(TokenizerBuilder {
            config: ensure_keys(config)?,
        })
    }

    /// Sets the segmentation mode. The mode is written in the form a
    /// configuration file uses, `"normal"` or `{"decompose": {...}}`, so the
    /// penalty of a [`Mode::Decompose`] reaches the segmenter (#1215).
    ///
    /// # Arguments
    ///
    /// * `mode` - The mode, with its penalty for decompose mode.
    ///
    /// # Returns
    ///
    /// The builder, for chaining.
    pub fn set_segmenter_mode(&mut self, mode: &Mode) -> &mut Self {
        self.config["segmenter"]["mode"] = json!(mode);
        self
    }

    pub fn set_segmenter_dictionary(&mut self, uri: &str) -> &mut Self {
        self.config["segmenter"]["dictionary"] = json!(uri);
        self
    }

    pub fn set_segmenter_user_dictionary(&mut self, uri: &str) -> &mut Self {
        self.config["segmenter"]["user_dictionary"] = json!(uri);
        self
    }

    /// Sets whether whitespace tokens are kept in the output (see
    /// `Segmenter::keep_whitespace`). Kept whitespace also stays in the
    /// lattice, so the other tokens can differ from those of the default
    /// output, which skips whitespace as MeCab does.
    ///
    /// # Arguments
    ///
    /// * `keep_whitespace` - `true` to output whitespace tokens.
    ///
    /// # Returns
    ///
    /// The builder, for chaining.
    pub fn set_segmenter_keep_whitespace(&mut self, keep_whitespace: bool) -> &mut Self {
        self.config["segmenter"]["keep_whitespace"] = json!(keep_whitespace);
        self
    }

    /// Sets whether whitespace is skipped in the lattice when whitespace
    /// tokens are not kept (see `Segmenter::skip_whitespace`), overriding
    /// the dictionary's default (skip, except for SudachiDict): `true`
    /// connects the words on either side of whitespace directly, as MeCab
    /// does; `false` keeps whitespace in the lattice as a node of its own
    /// (a whitespace dictionary entry or the `SPACE` unknown word).
    ///
    /// # Arguments
    ///
    /// * `skip_whitespace` - `false` to keep whitespace nodes in the lattice.
    ///
    /// # Returns
    ///
    /// The builder, for chaining.
    pub fn set_segmenter_skip_whitespace(&mut self, skip_whitespace: bool) -> &mut Self {
        self.config["segmenter"]["skip_whitespace"] = json!(skip_whitespace);
        self
    }

    /// Removes any whitespace-skipping setting, so the Segmenter falls back
    /// to the dictionary's default. This undoes
    /// [`Self::set_segmenter_skip_whitespace`].
    ///
    /// # Returns
    ///
    /// A mutable reference to `self`, for chaining.
    pub fn reset_segmenter_skip_whitespace(&mut self) -> &mut Self {
        if let Some(segmenter) = self.config["segmenter"].as_object_mut() {
            segmenter.remove("skip_whitespace");
        }
        self
    }

    /// Caps unknown-word grouping (MeCab's `max-grouping-size` semantics);
    /// `0` or an absent key means unbounded grouping, the default.
    ///
    /// # Arguments
    ///
    /// * `max_grouping_len` - Maximum grouped characters beyond the first.
    ///
    /// # Returns
    ///
    /// A mutable reference to `self`, for chaining.
    pub fn set_segmenter_max_grouping_len(&mut self, max_grouping_len: usize) -> &mut Self {
        self.config["segmenter"]["max_grouping_len"] = json!(max_grouping_len);
        self
    }

    /// Enables/disables the unknown-word length ladder (see
    /// `Segmenter::unknown_word_ladder`; defaults to `true`).
    ///
    /// # Arguments
    ///
    /// * `unknown_word_ladder` - Whether to emit the length ladder.
    ///
    /// # Returns
    ///
    /// A mutable reference to `self`, for chaining.
    pub fn set_segmenter_unknown_word_ladder(&mut self, unknown_word_ladder: bool) -> &mut Self {
        self.config["segmenter"]["unknown_word_ladder"] = json!(unknown_word_ladder);
        self
    }

    /// Sets the break characters (see `Segmenter::break_characters`): no
    /// unknown word, nor, in Decompose mode, any system-dictionary word,
    /// crosses a boundary between a break character and a character that
    /// is not one.
    ///
    /// # Arguments
    ///
    /// * `break_characters` - The break characters, each character of the
    ///   string, where an empty string turns the rule off (MeCab's
    ///   segmentation); or `None` to remove the setting, so the Segmenter
    ///   uses its default, `・`.
    ///
    /// # Returns
    ///
    /// A mutable reference to `self`, for chaining.
    pub fn set_segmenter_break_characters(&mut self, break_characters: Option<&str>) -> &mut Self {
        match break_characters {
            Some(chars) => self.config["segmenter"]["break_characters"] = json!(chars),
            None => {
                if let Some(segmenter) = self.config["segmenter"].as_object_mut() {
                    segmenter.remove("break_characters");
                }
            }
        }
        self
    }

    /// Sets the left-space penalty rules (see `Segmenter::space_penalty`).
    /// Pass `None` to turn the penalty off (`space_penalty: false`), which
    /// also overrides the rules the dictionary ships and applies by default;
    /// leave the key unset to keep those.
    ///
    /// # Arguments
    ///
    /// * `space_penalty` - The rules, or `None` to disable the penalty.
    ///
    /// # Returns
    ///
    /// A mutable reference to `self`, for chaining.
    pub fn set_segmenter_space_penalty(
        &mut self,
        space_penalty: Option<&SpacePenaltyConfig>,
    ) -> &mut Self {
        self.config["segmenter"]["space_penalty"] = match space_penalty {
            Some(config) => json!(config),
            None => json!(false),
        };
        self
    }

    /// Enables the left-space penalty with the rules the dictionary ships in
    /// its `metadata.json` (see `Segmenter::space_penalty_from_dictionary`),
    /// i.e. `space_penalty: true` in the config; `false` turns it off. The
    /// shipped rules are already the default when the key is absent, so
    /// `true` mainly makes a dictionary that ships none fail loudly.
    ///
    /// # Arguments
    ///
    /// * `enabled` - Whether to use the dictionary's rules.
    ///
    /// # Returns
    ///
    /// A mutable reference to `self`, for chaining.
    pub fn set_segmenter_space_penalty_from_dictionary(&mut self, enabled: bool) -> &mut Self {
        self.config["segmenter"]["space_penalty"] = json!(enabled);
        self
    }

    /// Removes any left-space penalty setting, so the Segmenter falls back to
    /// its default: the rules the dictionary ships, if any. This undoes
    /// [`Self::set_segmenter_space_penalty`] and
    /// [`Self::set_segmenter_space_penalty_from_dictionary`].
    ///
    /// # Returns
    ///
    /// A mutable reference to `self`, for chaining.
    pub fn reset_segmenter_space_penalty(&mut self) -> &mut Self {
        if let Some(segmenter) = self.config["segmenter"].as_object_mut() {
            segmenter.remove("space_penalty");
        }
        self
    }

    /// Set whether to route filesystem-loaded dictionaries through
    /// memory-mapped reads. Ignored for `embedded://` dictionaries.
    ///
    /// # Arguments
    ///
    /// * `use_mmap` - Whether to request memory-mapped dictionary loading.
    ///
    /// # Returns
    ///
    /// A mutable reference to `self`, for chaining.
    pub fn set_segmenter_use_mmap(&mut self, use_mmap: bool) -> &mut Self {
        self.config["segmenter"]["use_mmap"] = json!(use_mmap);
        self
    }

    pub fn append_character_filter(&mut self, kind: &str, args: &Value) -> &mut Self {
        if let Some(array) = self.config["character_filters"].as_array_mut() {
            array.push(json!({ "kind": kind, "args": args }));
        }
        self
    }

    pub fn append_token_filter(&mut self, kind: &str, args: &Value) -> &mut Self {
        if let Some(array) = self.config["token_filters"].as_array_mut() {
            array.push(json!({ "kind": kind, "args": args }));
        }
        self
    }

    /// Builds a [`Tokenizer`] from the configuration, loading the
    /// dictionaries it names.
    ///
    /// # Returns
    ///
    /// The tokenizer, or an error when the configuration names no dictionary,
    /// a dictionary cannot be loaded, a setting or filter is invalid, or the
    /// user dictionary has a context ID outside the system dictionary's
    /// connection matrix (see [`Segmenter::try_new`]).
    pub fn build(&self) -> LinderaResult<Tokenizer> {
        self.build_with_dictionaries(None, None)
    }

    /// Builds a [`Tokenizer`] from the configuration, as [`Self::build`]
    /// does, but with already-loaded dictionaries in place of the ones the
    /// configuration names (see [`Segmenter::from_config_with_dictionaries`]).
    /// Every other setting, filters included, applies as with
    /// [`Self::build`].
    ///
    /// # Arguments
    ///
    /// * `dictionary` - The system dictionary to use instead of the
    ///   configured one; `None` loads the configured one.
    /// * `user_dictionary` - The user dictionary to use instead of the
    ///   configured one; `None` loads the configured one, if any.
    ///
    /// # Returns
    ///
    /// The tokenizer, or an error as [`Self::build`] reports it.
    pub fn build_with_dictionaries(
        &self,
        dictionary: Option<Dictionary>,
        user_dictionary: Option<UserDictionary>,
    ) -> LinderaResult<Tokenizer> {
        Tokenizer::from_config_with_dictionaries(&self.config, dictionary, user_dictionary).map_err(
            |err| {
                LinderaErrorKind::Parse
                    .with_error(anyhow::anyhow!("failed to build tokenizer: {err}"))
            },
        )
    }
}

pub struct Tokenizer {
    /// Segmenter
    /// The `segmenter` field is an instance of the `Segmenter` struct, which is responsible for
    /// segmenting text into tokens. This is a core component of the tokenizer, enabling it to
    /// break down input text into manageable and meaningful units for further processing.
    pub segmenter: Segmenter,

    /// Character filters
    /// A vector of boxed character filters that will be applied to the input text
    /// before tokenization. Each character filter is responsible for transforming
    /// the input text in a specific way, such as normalizing characters or removing
    /// unwanted characters.
    pub character_filters: Vec<BoxCharacterFilter>,

    /// Token filters
    /// A vector of boxed token filters that will be applied to the tokens during tokenization.
    /// Each token filter is a boxed trait object implementing the `TokenFilter` trait, allowing
    /// for various transformations and processing steps to be applied to the tokens.
    pub token_filters: Vec<BoxTokenFilter>,
}

impl Tokenizer {
    /// Creates a new `Tokenizer` instance from a provided `Segmenter`.
    ///
    /// # Arguments
    ///
    /// * `segmenter` - An instance of the `Segmenter` struct, which is responsible for the core tokenization process.
    ///
    /// # Returns
    ///
    /// Returns a new `Tokenizer` instance that uses the provided `segmenter` for tokenization, with empty character and token filters.
    ///
    /// # Details
    ///
    /// - `segmenter`: The segmenter is responsible for handling the actual segmentation and tokenization of text. It is passed into the `Tokenizer` during initialization.
    /// - `character_filters`: This is initialized as an empty vector and can be modified later to include character filters.
    /// - `token_filters`: This is also initialized as an empty vector and can be modified later to include token filters.
    pub fn new(segmenter: Segmenter) -> Self {
        Self {
            segmenter,
            character_filters: Vec::new(),
            token_filters: Vec::new(),
        }
    }

    /// Creates a `Tokenizer` from a configuration, loading the dictionaries
    /// its `segmenter` section names.
    ///
    /// # Arguments
    ///
    /// * `config` - The tokenizer configuration: a `segmenter` section and
    ///   optional `character_filters` and `token_filters` lists.
    ///
    /// # Returns
    ///
    /// The tokenizer, or an error when the `segmenter` section is missing or
    /// invalid, a dictionary cannot be loaded, a filter is invalid, or the
    /// user dictionary has a context ID outside the system dictionary's
    /// connection matrix (see [`Segmenter::try_new`]).
    pub fn from_config(config: &TokenizerConfig) -> LinderaResult<Self> {
        Self::from_config_with_dictionaries(config, None, None)
    }

    /// Creates a `Tokenizer` from a configuration, as [`Self::from_config`]
    /// does, but with already-loaded dictionaries in place of the ones the
    /// `segmenter` section names (see
    /// [`Segmenter::from_config_with_dictionaries`]).
    ///
    /// # Arguments
    ///
    /// * `config` - The tokenizer configuration, as for [`Self::from_config`].
    /// * `dictionary` - The system dictionary to use instead of the
    ///   configured one; `None` loads the configured one.
    /// * `user_dictionary` - The user dictionary to use instead of the
    ///   configured one; `None` loads the configured one, if any.
    ///
    /// # Returns
    ///
    /// The tokenizer, or an error as [`Self::from_config`] reports it.
    pub fn from_config_with_dictionaries(
        config: &TokenizerConfig,
        dictionary: Option<Dictionary>,
        user_dictionary: Option<UserDictionary>,
    ) -> LinderaResult<Self> {
        if let Some(config) = config.as_object() {
            check_config(config)?;
        }
        let segmenter_config = config.get("segmenter").ok_or_else(|| {
            LinderaErrorKind::Deserialize.with_error(anyhow::anyhow!("missing segmenter config."))
        })?;
        let segmenter = Segmenter::from_config_with_dictionaries(
            segmenter_config,
            dictionary,
            user_dictionary,
        )?;

        // Create a tokenizer from the segmenter.
        let mut tokenizer = Tokenizer::new(segmenter);

        // Load character filter settings from the tokenizer config if it is not empty.
        if let Some(character_filter_settings) = config["character_filters"].as_array() {
            for character_filter_setting in character_filter_settings {
                let character_filter_name = character_filter_setting["kind"].as_str();
                if let Some(character_filter_name) = character_filter_name {
                    // Append a character filter to the tokenizer.
                    tokenizer.append_character_filter(CharacterFilterLoader::load_from_value(
                        character_filter_name,
                        &character_filter_setting["args"],
                    )?);
                }
            }
        }

        // Load token filter settings from the tokenizer config if it is not empty.
        if let Some(token_filter_settings) = config["token_filters"].as_array() {
            for token_filter_setting in token_filter_settings {
                let token_filter_name = token_filter_setting["kind"].as_str();
                if let Some(token_filter_name) = token_filter_name {
                    // Append a token filter to the tokenizer.
                    tokenizer.append_token_filter(TokenFilterLoader::load_from_value(
                        token_filter_name,
                        &token_filter_setting["args"],
                    )?);
                }
            }
        }

        Ok(tokenizer)
    }

    /// Appends a character filter to the tokenizer.
    ///
    /// # Arguments
    ///
    /// * `character_filter` - A `BoxCharacterFilter` that will be added to the tokenizer. This filter will be applied to the text during the tokenization process.
    ///
    /// # Returns
    ///
    /// Returns a mutable reference to `Self`, allowing for method chaining.
    ///
    /// # Details
    ///
    /// - This method adds a new character filter to the `Tokenizer`'s `character_filters` vector.
    /// - It returns a mutable reference to `self`, allowing multiple character filters to be appended in a chain of method calls.
    pub fn append_character_filter(&mut self, character_filter: BoxCharacterFilter) -> &mut Self {
        self.character_filters.push(character_filter);

        self
    }

    /// Appends a token filter to the tokenizer.
    ///
    /// # Arguments
    ///
    /// * `token_filter` - A `BoxTokenFilter` that will be added to the tokenizer. This filter will be applied to the tokens after they are segmented.
    ///
    /// # Returns
    ///
    /// Returns a mutable reference to `Self`, allowing for method chaining.
    ///
    /// # Details
    ///
    /// - This method adds a new token filter to the `Tokenizer`'s `token_filters` vector.
    /// - It returns a mutable reference to `self`, allowing multiple token filters to be appended in a chain of method calls.
    pub fn append_token_filter(&mut self, token_filter: BoxTokenFilter) -> &mut Self {
        self.token_filters.push(token_filter);

        self
    }

    /// Tokenizes the input text using the tokenizer's segmenter, character filters, and token filters.
    ///
    /// # Arguments
    ///
    /// * `text` - A reference to the input text (`&str`) that will be tokenized.
    ///
    /// # Returns
    ///
    /// Returns a `LinderaResult` containing a vector of `Token`s, where each `Token` represents a segment of the tokenized text.
    ///
    /// # Process
    ///
    /// 1. **Apply character filters**:
    ///    - If any character filters are defined, they are applied to the input text before tokenization.
    ///    - The `offsets`, `diffs`, and `text_len` are recorded for each character filter.
    /// 2. **Segment the text**:
    ///    - The `segmenter` divides the (potentially filtered) text into tokens.
    /// 3. **Apply token filters**:
    ///    - If any token filters are defined, they are applied to the segmented tokens.
    /// 4. **Correct token offsets**:
    ///    - If character filters were applied, the byte offsets of each token are corrected to account for changes introduced by those filters.
    ///
    /// # Errors
    ///
    /// - Returns an error if any of the character or token filters fail during processing.
    /// - Returns an error if the segmentation process fails.
    ///
    /// # Details
    ///
    /// - `Cow<'a, str>` is used for the `normalized_text`, allowing the function to either borrow the original text or create an owned version if the text needs modification.
    /// - If no character filters are applied, the original `text` is used as-is for segmentation.
    /// - Token offsets are adjusted after the tokenization process if character filters were applied to ensure the byte positions of each token are accurate relative to the original text.
    pub fn tokenize<'a>(&'a self, text: &'a str) -> LinderaResult<Vec<Token<'a>>> {
        let mut lattice = Lattice::default();
        self.tokenize_with_lattice(text, &mut lattice)
    }

    /// Tokenizes the input text using the tokenizer's segmenter, character filters, and token filters.
    ///
    /// # Arguments
    ///
    /// * `text` - A reference to the input text (`&str`) that will be tokenized.
    /// * `lattice` - A mutable reference to a `Lattice` structure. This allows reusing the lattice across multiple calls to avoid memory allocation.
    ///
    /// # Returns
    ///
    /// Returns a `LinderaResult` containing a vector of `Token`s, where each `Token` represents a segment of the tokenized text.
    ///
    /// # Process
    ///
    /// 1. **Apply character filters**:
    ///    - If any character filters are defined, they are applied to the input text before tokenization.
    ///    - The `offsets`, `diffs`, and `text_len` are recorded for each character filter.
    /// 2. **Segment the text**:
    ///    - The `segmenter` divides the (potentially filtered) text into tokens.
    /// 3. **Apply token filters**:
    ///    - If any token filters are defined, they are applied to the segmented tokens.
    /// 4. **Correct token offsets**:
    ///    - If character filters were applied, the byte offsets of each token are corrected to account for changes introduced by those filters.
    ///
    /// # Errors
    ///
    /// - Returns an error if any of the character or token filters fail during processing.
    /// - Returns an error if the segmentation process fails.
    ///
    /// # Details
    ///
    /// - `Cow<'a, str>` is used for the `normalized_text`, allowing the function to either borrow the original text or create an owned version if the text needs modification.
    /// - If no character filters are applied, the original `text` is used as-is for segmentation.
    /// - Token offsets are adjusted after the tokenization process if character filters were applied to ensure the byte positions of each token are accurate relative to the original text.
    pub fn tokenize_with_lattice<'a>(
        &'a self,
        text: &'a str,
        lattice: &mut Lattice,
    ) -> LinderaResult<Vec<Token<'a>>> {
        let mut normalized_text: Cow<'a, str> = Cow::Borrowed(text);

        let mut offset_mappings: Vec<OffsetMapping> =
            Vec::with_capacity(self.character_filters.len());

        // Apply character filters to the text if it is not empty.
        // Optimize: Only convert to mutable when we have filters to apply
        if !self.character_filters.is_empty() {
            // Convert to owned string once for all filters
            let text_mut = normalized_text.to_mut();

            for character_filter in &self.character_filters {
                let mapping = character_filter.apply(text_mut)?;

                if !mapping.is_empty() {
                    // Record the offset mapping of each character filter in reverse order
                    // since we need to apply corrections in reverse order
                    offset_mappings.push(mapping);
                }
            }
        }

        // Store the final text length for offset correction
        let final_text_len = normalized_text.len();

        // Segment a text.
        // Segment a text.
        let mut tokens = self
            .segmenter
            .segment_with_lattice(normalized_text, lattice)?;

        // Apply token filters to the tokens if they are not empty.
        for token_filter in &self.token_filters {
            token_filter.apply(&mut tokens)?;
        }

        // Correct token offsets if character filters are applied.
        correct_offsets(&mut tokens, &offset_mappings, final_text_len);

        Ok(tokens)
    }

    /// Tokenizes the input text and returns the top-N results.
    ///
    /// Each result is a `Vec<Token>` with character/token filters applied.
    /// Results are ordered by cost (best first).
    /// Every result covers the whole (filtered) input; see
    /// [`Tokenizer::tokenize_nbest_with_lattice`].
    pub fn tokenize_nbest<'a>(
        &'a self,
        text: &'a str,
        n: usize,
        unique: bool,
        cost_threshold: Option<i64>,
    ) -> LinderaResult<Vec<(Vec<Token<'a>>, i64)>> {
        let mut lattice = Lattice::default();
        self.tokenize_nbest_with_lattice(text, &mut lattice, n, unique, cost_threshold)
    }

    /// Tokenizes the input text and returns the top-N results with costs.
    /// Each result is a (tokens, cost) pair.
    /// If `unique` is true, results with the same word boundaries are deduplicated.
    /// If `cost_threshold` is Some(t), paths whose cost exceeds best_cost + t
    /// are discarded.
    ///
    /// The segmentation comes from
    /// [`Segmenter::segment_nbest_with_lattice`]: the text is split into
    /// segments at `\n` and `\t` (within a segment, the context is carried
    /// across `、`, `。` and forced cuts), and the results are the `n`
    /// cheapest combinations of one path per segment. `best_cost` is the cost
    /// of the first result, so the threshold applies to the whole input.
    pub fn tokenize_nbest_with_lattice<'a>(
        &'a self,
        text: &'a str,
        lattice: &mut Lattice,
        n: usize,
        unique: bool,
        cost_threshold: Option<i64>,
    ) -> LinderaResult<Vec<(Vec<Token<'a>>, i64)>> {
        let mut normalized_text: Cow<'a, str> = Cow::Borrowed(text);

        let mut offset_mappings: Vec<OffsetMapping> =
            Vec::with_capacity(self.character_filters.len());

        if !self.character_filters.is_empty() {
            let text_mut = normalized_text.to_mut();
            for character_filter in &self.character_filters {
                let mapping = character_filter.apply(text_mut)?;
                if !mapping.is_empty() {
                    offset_mappings.push(mapping);
                }
            }
        }

        let final_text_len = normalized_text.len();

        let mut all_results = self.segmenter.segment_nbest_with_lattice(
            normalized_text,
            lattice,
            n,
            unique,
            cost_threshold,
        )?;

        // Apply token filters and offset corrections to each result
        for (tokens, _cost) in &mut all_results {
            for token_filter in &self.token_filters {
                token_filter.apply(tokens)?;
            }

            correct_offsets(tokens, &offset_mappings, final_text_len);
        }

        Ok(all_results)
    }
}

/// Corrects token byte offsets back to the original (pre-filter) text by
/// applying the character filters' offset mappings in reverse order (last
/// filter first). A no-op when `offset_mappings` is empty.
///
/// The range of a token does not have the characters a filter deleted before
/// or after it (#1722).
///
/// Shared by `tokenize_with_lattice`, `tokenize_nbest_with_lattice`, and
/// `AnalysisWorker`.
///
/// # Arguments
///
/// * `tokens` - The tokens whose `byte_start`/`byte_end` are corrected in
///   place.
/// * `offset_mappings` - Non-empty mappings recorded by the character
///   filters, in application order.
/// * `final_text_len` - Length in bytes of the fully filtered text.
pub(crate) fn correct_offsets(
    tokens: &mut [Token<'_>],
    offset_mappings: &[OffsetMapping],
    final_text_len: usize,
) {
    if offset_mappings.is_empty() {
        return;
    }
    // Apply corrections in reverse order to undo the transformations. The
    // offsets a mapping corrects are positions in the text its own filter
    // wrote, so its length is what bounds them: the fully filtered text for
    // the last filter only, and for each one before it the text that the
    // next filter read (#1697).
    let mut text_len = final_text_len;
    for mapping in offset_mappings.iter().rev() {
        for token in tokens.iter_mut() {
            (token.byte_start, token.byte_end) =
                mapping.correct_range(token.byte_start, token.byte_end, text_len);
        }
        text_len = mapping.original_len(text_len);
    }
}

impl Clone for Tokenizer {
    /// Creates a deep clone of the `Tokenizer` instance, including all character filters, token filters, and the segmenter.
    ///
    /// # Returns
    ///
    /// Returns a new `Tokenizer` instance that is a deep clone of the current instance. All internal filters and the segmenter are cloned.
    ///
    /// # Details
    ///
    /// - **Character Filters**: Each character filter is cloned by calling its `box_clone` method, which ensures that any dynamically dispatched filters are properly cloned.
    /// - **Token Filters**: Similarly, each token filter is cloned using the `box_clone` method to handle dynamic dispatch.
    /// - **Segmenter**: The segmenter is cloned using its `clone` method.
    ///
    /// # Notes
    ///
    /// - This method performs deep cloning, meaning that all internal filters and segmenter instances are fully duplicated.
    /// - The `box_clone` method is used to clone the dynamically dispatched filter objects (`BoxCharacterFilter` and `BoxTokenFilter`).
    fn clone(&self) -> Self {
        let character_filters: Vec<BoxCharacterFilter> = self
            .character_filters
            .iter()
            .map(|filter| filter.box_clone())
            .collect();

        let token_filters: Vec<BoxTokenFilter> = self
            .token_filters
            .iter()
            .map(|filter| filter.box_clone())
            .collect();

        Tokenizer {
            character_filters,
            segmenter: self.segmenter.clone(),
            token_filters,
        }
    }
}

#[cfg(test)]
mod tests {
    use lindera_segmenter::error::LinderaErrorKind;
    use lindera_segmenter::mode::{Mode, Penalty};
    use lindera_segmenter::space_penalty::{SpacePenaltyConfig, SpacePenaltyRule};
    use serde_json::{Value, json};

    use super::TokenizerBuilder;

    /// A configuration whose list of filters is missing, without a value or
    /// not a list takes the filters appended to it (#1699).
    #[test]
    fn a_configuration_without_filters_takes_the_appended_ones() {
        for config in [
            json!({}),
            json!({"character_filters": null, "token_filters": null}),
            json!({"character_filters": [], "token_filters": []}),
            json!({"character_filters": {}, "token_filters": "lowercase"}),
        ] {
            let mut builder = TokenizerBuilder::from_config(config.clone()).unwrap();
            builder
                .append_character_filter("unicode_normalize", &json!({"kind": "nfkc"}))
                .append_token_filter("lowercase", &json!({}));
            for (filters, kind) in [
                ("character_filters", "unicode_normalize"),
                ("token_filters", "lowercase"),
            ] {
                let list = builder.config[filters].as_array().unwrap();
                assert_eq!(list.len(), 1, "{config}");
                assert_eq!(list[0]["kind"], kind, "{config}");
            }
        }
    }

    /// The configurations whose value of `segmenter`, or the configuration
    /// itself, is no mapping, and what the error calls it.
    const NO_MAPPINGS: [(&str, &str); 4] = [
        ("[]", "a list"),
        ("\"normal\"", "a string"),
        ("5", "a number"),
        ("true", "a boolean"),
    ];

    /// A configuration that is not a mapping, or whose `segmenter` is not
    /// one, is an error. The setters panicked, as they write into it (#1721).
    #[test]
    fn a_configuration_that_is_no_mapping_is_an_error() {
        for (value, got) in NO_MAPPINGS {
            let value: Value = serde_json::from_str(value).unwrap();
            for (config, name) in [
                (value.clone(), "the tokenizer configuration"),
                (
                    json!({ "segmenter": value }),
                    "`segmenter` of the tokenizer configuration",
                ),
            ] {
                let err = TokenizerBuilder::from_config(config.clone()).unwrap_err();
                assert_eq!(err.kind(), LinderaErrorKind::Deserialize, "{config}");
                let message = format!("{name} must be a mapping, got {got}");
                assert!(err.to_string().contains(&message), "{config}: {err}");
            }
        }
    }

    /// `null` is an empty configuration, and an empty `segmenter`, as a key
    /// without a value is `null` in YAML.
    #[test]
    fn a_configuration_of_null_is_an_empty_one() {
        for config in [json!(null), json!({"segmenter": null}), json!({})] {
            let mut builder = TokenizerBuilder::from_config(config.clone()).unwrap();
            assert_eq!(builder.config, super::empty_config(), "{config}");
            builder.set_segmenter_dictionary("embedded://ipadic");
            assert_eq!(
                builder.config["segmenter"],
                json!({"dictionary": "embedded://ipadic"}),
                "{config}"
            );
        }
    }

    /// A configuration keeps its settings, and the keys the builder does not
    /// know.
    #[test]
    fn a_configuration_keeps_its_settings() {
        let config = json!({
            "segmenter": {"mode": "normal", "dictionary": "embedded://ipadic"},
            "character_filters": [{"kind": "unicode_normalize", "args": {"kind": "nfkc"}}],
            "token_filters": [{"kind": "lowercase"}],
            "comment": "kept",
        });
        let builder = TokenizerBuilder::from_config(config.clone()).unwrap();
        assert_eq!(builder.config, config);
    }

    /// The `segmenter` of a configuration file is checked as that of
    /// [`TokenizerBuilder::from_config`], and the error names the file.
    #[test]
    fn a_configuration_file_whose_segmenter_is_no_mapping_is_an_error() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("lindera.yml");
        for (value, got) in NO_MAPPINGS {
            std::fs::write(&path, format!("segmenter: {value}\n")).unwrap();
            let err = TokenizerBuilder::from_file(&path).unwrap_err();
            assert_eq!(err.kind(), LinderaErrorKind::Deserialize, "{value}");
            let message = err.to_string();
            assert!(
                message.contains("`segmenter` of the config file must be a YAML mapping")
                    && message.contains("lindera.yml"),
                "{value}: {message}"
            );
            assert!(format!("{err:?}").contains(got), "{value}: {err:?}");
        }

        std::fs::write(&path, "segmenter:\n").unwrap();
        let builder = TokenizerBuilder::from_file(&path).unwrap();
        assert_eq!(builder.config, super::empty_config());
    }

    /// `LINDERA_CONFIG_FILE` names the configuration file, without a
    /// warning (#1304).
    #[test]
    fn the_config_file_variable_names_the_file() {
        let choice = super::choose_config_file(Some("new.yml".into()), None);
        assert_eq!(choice.path, Some(std::path::PathBuf::from("new.yml")));
        assert_eq!(choice.warning, None);
    }

    /// The deprecated `LINDERA_CONFIG_PATH` alone still names the file, with
    /// a deprecation warning (#1304).
    #[test]
    fn the_deprecated_config_path_variable_names_the_file_with_a_warning() {
        let choice = super::choose_config_file(None, Some("old.yml".into()));
        assert_eq!(choice.path, Some(std::path::PathBuf::from("old.yml")));
        assert_eq!(choice.warning, Some(super::CONFIG_PATH_DEPRECATED_WARNING));
    }

    /// When both are set, `LINDERA_CONFIG_FILE` wins, and the warning says
    /// that `LINDERA_CONFIG_PATH` is ignored (#1304).
    #[test]
    fn the_config_file_variable_wins_over_the_deprecated_one() {
        let choice = super::choose_config_file(Some("new.yml".into()), Some("old.yml".into()));
        assert_eq!(choice.path, Some(std::path::PathBuf::from("new.yml")));
        assert_eq!(choice.warning, Some(super::CONFIG_PATH_IGNORED_WARNING));
    }

    /// Without either variable, there is no file and no warning.
    #[test]
    fn no_config_variable_means_no_file_and_no_warning() {
        let choice = super::choose_config_file(None, None);
        assert_eq!(choice.path, None);
        assert_eq!(choice.warning, None);
    }

    /// The mode is written in the form a configuration file uses, so the
    /// penalty of decompose mode is kept (#1215).
    #[test]
    fn test_set_segmenter_mode_writes_the_penalty() {
        let mut builder = TokenizerBuilder::new().unwrap();
        builder.set_segmenter_mode(&Mode::Normal);
        assert_eq!(builder.config["segmenter"]["mode"], "normal");

        builder.set_segmenter_mode(&Mode::Decompose(Penalty {
            kanji_penalty_length_threshold: 3,
            kanji_penalty_length_penalty: 4000,
            other_penalty_length_threshold: 8,
            other_penalty_length_penalty: 0,
        }));
        assert_eq!(
            builder.config["segmenter"]["mode"],
            json!({"decompose": {
                "kanji_penalty_length_threshold": 3,
                "kanji_penalty_length_penalty": 4000,
                "other_penalty_length_threshold": 8,
                "other_penalty_length_penalty": 0
            }})
        );
    }

    /// A tokenizer built with a decompose penalty uses it: without length
    /// penalties, decompose mode keeps `関西国際空港` whole (#1215).
    #[test]
    #[cfg(feature = "embed-ipadic")]
    fn test_set_segmenter_mode_decompose_penalty_reaches_the_segmenter() {
        fn surfaces(mode: &Mode) -> Vec<String> {
            let mut builder = TokenizerBuilder::new().unwrap();
            builder
                .set_segmenter_dictionary("embedded://ipadic")
                .set_segmenter_mode(mode);
            let tokenizer = builder.build().unwrap();
            tokenizer
                .tokenize("関西国際空港限定トートバッグ")
                .unwrap()
                .iter()
                .map(|token| token.surface.to_string())
                .collect()
        }

        assert_eq!(
            surfaces(&Mode::Decompose(Penalty::default())),
            ["関西", "国際", "空港", "限定", "トートバッグ"]
        );
        assert_eq!(
            surfaces(&Mode::Decompose(Penalty {
                kanji_penalty_length_penalty: 0,
                other_penalty_length_penalty: 0,
                ..Penalty::default()
            })),
            ["関西国際空港", "限定", "トートバッグ"]
        );
    }

    #[test]
    fn test_set_segmenter_use_mmap_writes_flat_key_under_segmenter() {
        let mut builder = TokenizerBuilder::new().unwrap();
        builder.set_segmenter_use_mmap(true);

        assert_eq!(builder.config["segmenter"]["use_mmap"], true);
    }

    /// Opting out must write `false`: an absent or `null` key means "keep the
    /// rules the dictionary ships", which is the default since 6.1.
    #[test]
    fn test_set_segmenter_space_penalty_writes_false_true_or_rules() {
        let mut builder = TokenizerBuilder::new().unwrap();
        assert!(builder.config["segmenter"].get("space_penalty").is_none());

        builder.set_segmenter_space_penalty(None);
        assert_eq!(builder.config["segmenter"]["space_penalty"], false);

        builder.set_segmenter_space_penalty_from_dictionary(true);
        assert_eq!(builder.config["segmenter"]["space_penalty"], true);

        let rules = SpacePenaltyConfig::new(vec![SpacePenaltyRule::new(["JKS"], 6000)]);
        builder.set_segmenter_space_penalty(Some(&rules));
        assert_eq!(
            builder.config["segmenter"]["space_penalty"]["rules"][0]["cost"],
            6000
        );
    }

    /// Resetting removes the key again, so the dictionary default applies.
    #[test]
    fn test_reset_segmenter_space_penalty_removes_the_key() {
        let mut builder = TokenizerBuilder::new().unwrap();
        // Resetting an unset key is a no-op.
        builder.reset_segmenter_space_penalty();
        assert!(builder.config["segmenter"].get("space_penalty").is_none());

        builder.set_segmenter_space_penalty(None);
        builder.reset_segmenter_space_penalty();
        assert!(builder.config["segmenter"].get("space_penalty").is_none());
        // Other segmenter keys are untouched.
        builder.set_segmenter_keep_whitespace(true);
        builder.set_segmenter_space_penalty_from_dictionary(true);
        builder.reset_segmenter_space_penalty();
        assert_eq!(builder.config["segmenter"]["keep_whitespace"], true);
    }

    /// The whitespace-skipping setter writes the `skip_whitespace` key.
    #[test]
    fn test_set_segmenter_skip_whitespace() {
        let mut builder = TokenizerBuilder::new().unwrap();
        assert!(builder.config["segmenter"].get("skip_whitespace").is_none());
        builder.set_segmenter_skip_whitespace(false);
        assert_eq!(builder.config["segmenter"]["skip_whitespace"], false);
        builder.set_segmenter_skip_whitespace(true);
        assert_eq!(builder.config["segmenter"]["skip_whitespace"], true);
        builder.reset_segmenter_skip_whitespace();
        assert!(builder.config["segmenter"].get("skip_whitespace").is_none());
    }

    #[cfg(feature = "embed-ipadic")]
    #[test]
    fn test_tokenizer_config_from_slice() {
        use std::path::PathBuf;

        use crate::tokenizer::yaml_to_config;

        let config_file = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../resources")
            .join("config")
            .join("lindera.yml");

        let result = yaml_to_config(&config_file);

        assert!(result.is_ok());
    }

    #[test]
    #[cfg(feature = "embed-ipadic")]
    fn test_tokenizer_config_clone() {
        use std::path::PathBuf;

        use crate::tokenizer::yaml_to_config;

        let config_file = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../resources")
            .join("config")
            .join("lindera.yml");

        let tokenizer_config = yaml_to_config(&config_file).unwrap();

        let cloned_tokenizer_config = tokenizer_config.clone();

        assert_eq!(tokenizer_config, cloned_tokenizer_config);
    }

    /// Returns the surfaces `tokenizer` gives `text`.
    #[cfg(feature = "embed-ipadic")]
    fn surfaces(tokenizer: &super::Tokenizer, text: &str) -> Vec<String> {
        tokenizer
            .tokenize(text)
            .unwrap()
            .iter()
            .map(|token| token.surface.to_string())
            .collect()
    }

    /// Returns a builder, independent of `LINDERA_CONFIG_FILE` and
    /// `LINDERA_CONFIG_PATH`, that keeps whitespace and has an NFKC
    /// character filter and a lowercase token filter, but no dictionary.
    #[cfg(feature = "embed-ipadic")]
    fn builder_with_filters() -> TokenizerBuilder {
        let mut builder = TokenizerBuilder::from_config(serde_json::json!({})).unwrap();
        builder
            .set_segmenter_keep_whitespace(true)
            .append_character_filter("unicode_normalize", &serde_json::json!({ "kind": "nfkc" }))
            .append_token_filter("lowercase", &serde_json::json!({}));
        builder
    }

    /// A given dictionary takes every other setting of the builder, the
    /// filters included, as the configured dictionary does.
    #[test]
    #[cfg(feature = "embed-ipadic")]
    fn test_build_with_dictionaries_applies_the_settings_and_filters() {
        use lindera_segmenter::dictionary::load_dictionary;

        let text = "Ｌｉｎｄｅｒａ 東京";
        let mut by_uri = builder_with_filters();
        by_uri.set_segmenter_dictionary("embedded://ipadic");
        let expected = surfaces(&by_uri.build().unwrap(), text);
        assert_eq!(expected, ["lindera", " ", "東京"]);

        let given = builder_with_filters()
            .build_with_dictionaries(Some(load_dictionary("embedded://ipadic").unwrap()), None)
            .unwrap();
        assert_eq!(surfaces(&given, text), expected);
    }

    /// A given user dictionary applies to the dictionary the configuration
    /// names.
    #[test]
    #[cfg(feature = "embed-ipadic")]
    fn test_build_with_dictionaries_adds_a_user_dictionary_to_the_configured_dictionary() {
        use std::path::PathBuf;

        use lindera_segmenter::dictionary::{load_dictionary, load_user_dictionary};

        let mut builder = TokenizerBuilder::from_config(serde_json::json!({})).unwrap();
        builder.set_segmenter_dictionary("embedded://ipadic");
        let baseline = surfaces(&builder.build().unwrap(), "東京スカイツリー");
        assert!(baseline.len() > 1, "fixture assumption: {baseline:?}");

        let dictionary = load_dictionary("embedded://ipadic").unwrap();
        let csv = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../resources/user_dict/ipadic_simple_userdic.csv");
        let user_dictionary =
            load_user_dictionary(csv.to_str().unwrap(), &dictionary.metadata).unwrap();
        let tokenizer = builder
            .build_with_dictionaries(None, Some(user_dictionary))
            .unwrap();
        assert_eq!(
            surfaces(&tokenizer, "東京スカイツリー"),
            ["東京スカイツリー"]
        );
    }

    /// Without a configured or a given dictionary, building fails as
    /// `build()` does.
    #[test]
    fn test_build_with_dictionaries_without_a_dictionary_fails() {
        let builder = TokenizerBuilder::from_config(serde_json::json!({})).unwrap();
        let message = match builder.build_with_dictionaries(None, None) {
            Ok(_) => panic!("built without a dictionary"),
            Err(err) => err.to_string(),
        };
        assert!(message.contains("failed to build tokenizer"), "{message}");
        assert!(message.contains("dictionary field is missing"), "{message}");
    }

    /// The Python and Node.js docs link their `resources/lindera.yml` as a complete example, so
    /// both have to stay equal to the shipped configuration, which `test_tokenize_ipadic` loads
    /// and checks. Comments are not part of the parsed configuration and may differ.
    #[test]
    fn test_binding_sample_configs_match_shipped_config() {
        use std::path::PathBuf;

        use crate::tokenizer::yaml_to_config;

        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
        let shipped = yaml_to_config(&root.join("resources/config/lindera.yml")).unwrap();

        for sample in [
            "lindera-python/resources/lindera.yml",
            "lindera-nodejs/resources/lindera.yml",
        ] {
            let config = yaml_to_config(&root.join(sample)).unwrap();
            assert_eq!(
                config, shipped,
                "{sample} differs from the shipped configuration"
            );
        }
    }

    #[test]
    #[cfg(feature = "embed-ipadic")]
    fn test_tokenize_ipadic() {
        use std::borrow::Cow;
        use std::path::PathBuf;

        use crate::tokenizer::TokenizerBuilder;

        let config_file = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../resources")
            .join("config")
            .join("lindera.yml");

        let builder = TokenizerBuilder::from_file(&config_file).unwrap();

        let tokenizer = builder.build().unwrap();

        {
            let text = "ﾘﾝﾃﾞﾗは形態素解析ｴﾝｼﾞﾝです。";
            let mut tokens = tokenizer.tokenize(text).unwrap();
            let mut tokens_iter = tokens.iter_mut();
            {
                let token = tokens_iter.next().unwrap();
                assert_eq!(token.surface, Cow::Borrowed("Lindera"));
                assert_eq!(token.byte_start, 0);
                assert_eq!(token.byte_end, 15);
                assert_eq!(token.position, 0);
                assert_eq!(token.position_length, 1);
                assert!(token.word_id.is_unknown());
                assert_eq!(
                    token.details(),
                    vec!["名詞", "固有名詞", "組織", "*", "*", "*", "*", "*", "*",]
                );
            }
            {
                let token = tokens_iter.next().unwrap();
                assert_eq!(token.surface, Cow::Borrowed("形態素"));
                assert_eq!(token.byte_start, 18);
                assert_eq!(token.byte_end, 27);
                assert_eq!(token.position, 2);
                assert_eq!(token.position_length, 1);
                assert_eq!(
                    token.details(),
                    vec![
                        "名詞",
                        "一般",
                        "*",
                        "*",
                        "*",
                        "*",
                        "形態素",
                        "ケイタイソ",
                        "ケイタイソ",
                    ]
                );
            }
            {
                let token = tokens_iter.next().unwrap();
                assert_eq!(token.surface, Cow::Borrowed("解析"));
                assert_eq!(token.byte_start, 27);
                assert_eq!(token.byte_end, 33);
                assert_eq!(token.position, 3);
                assert_eq!(token.position_length, 1);
                assert_eq!(
                    token.details(),
                    vec![
                        "名詞",
                        "サ変接続",
                        "*",
                        "*",
                        "*",
                        "*",
                        "解析",
                        "カイセキ",
                        "カイセキ",
                    ]
                );
            }
            {
                let token = tokens_iter.next().unwrap();
                assert_eq!(token.surface, Cow::Borrowed("エンジン"));
                assert_eq!(token.byte_start, 33);
                assert_eq!(token.byte_end, 48);
                assert_eq!(token.position, 4);
                assert_eq!(token.position_length, 1);
                assert_eq!(
                    token.details(),
                    vec![
                        "名詞",
                        "一般",
                        "*",
                        "*",
                        "*",
                        "*",
                        "エンジン",
                        "エンジン",
                        "エンジン",
                    ]
                );
            }

            let mut tokens_iter = tokens.iter();
            {
                let token = tokens_iter.next().unwrap();
                let start = token.byte_start;
                let end = token.byte_end;
                assert_eq!(token.surface, Cow::Borrowed("Lindera"));
                assert_eq!(&text[start..end], "ﾘﾝﾃﾞﾗ");
            }
        }

        {
            let text = "１０㌎のｶﾞｿﾘﾝ";
            let mut tokens = tokenizer.tokenize(text).unwrap();
            let mut tokens_iter = tokens.iter_mut();
            {
                // "10" (unknown NUMERIC) is converted by japanese_number; the counter
                // "ガロン" (名詞,接尾,助数詞) is not merged into it by the shipped configuration.
                let token = tokens_iter.next().unwrap();
                assert_eq!(token.surface, Cow::Owned::<str>("10".into()));
                assert_eq!(token.byte_start, 0);
                assert_eq!(token.byte_end, 6);
                assert_eq!(token.position, 0);
                assert_eq!(token.position_length, 1);
            }
            {
                let token = tokens_iter.next().unwrap();
                assert_eq!(token.surface, Cow::Borrowed("ガロン"));
                assert_eq!(token.byte_start, 6);
                assert_eq!(token.byte_end, 9);
                assert_eq!(token.position, 1);
                assert_eq!(token.position_length, 1);
                assert_eq!(&token.details()[0..3], ["名詞", "接尾", "助数詞"]);
            }
            {
                let token = tokens_iter.next().unwrap();
                assert_eq!(token.surface, Cow::Borrowed("ガソリン"));
                assert_eq!(token.byte_start, 12);
                assert_eq!(token.byte_end, 27);
                assert_eq!(token.position, 3);
                assert_eq!(token.position_length, 1);
                assert_eq!(
                    token.details(),
                    vec![
                        "名詞",
                        "一般",
                        "*",
                        "*",
                        "*",
                        "*",
                        "ガソリン",
                        "ガソリン",
                        "ガソリン",
                    ]
                );
            }

            let mut tokens_iter = tokens.iter();
            {
                let token = tokens_iter.next().unwrap();
                let start = token.byte_start;
                let end = token.byte_end;
                assert_eq!(token.surface, Cow::Owned::<str>("10".into()));
                assert_eq!(&text[start..end], "１０");
            }
            {
                let token = tokens_iter.next().unwrap();
                let start = token.byte_start;
                let end = token.byte_end;
                assert_eq!(token.surface, Cow::Borrowed("ガロン"));
                assert_eq!(&text[start..end], "㌎");
            }
            {
                let token = tokens_iter.next().unwrap();
                let start = token.byte_start;
                let end = token.byte_end;
                assert_eq!(token.surface, Cow::Borrowed("ガソリン"));
                assert_eq!(&text[start..end], "ｶﾞｿﾘﾝ");
            }
        }

        {
            let text = "お釣りは百三十四円です。";
            let mut tokens = tokenizer.tokenize(text).unwrap();
            let mut tokens_iter = tokens.iter_mut();
            {
                let token = tokens_iter.next().unwrap();
                assert_eq!(token.surface, Cow::Borrowed("お釣り"));
                assert_eq!(token.byte_start, 0);
                assert_eq!(token.byte_end, 9);
                assert_eq!(token.position, 0);
                assert_eq!(token.position_length, 1);
                assert_eq!(
                    token.details(),
                    vec![
                        "名詞",
                        "一般",
                        "*",
                        "*",
                        "*",
                        "*",
                        "お釣り",
                        "オツリ",
                        "オツリ",
                    ]
                );
            }
            {
                // The shipped configuration merges the numeral tokens only, so the counter
                // stays a separate token and the number is converted correctly.
                let token = tokens_iter.next().unwrap();
                assert_eq!(token.surface, Cow::Borrowed("134"));
                assert_eq!(token.byte_start, 12);
                assert_eq!(token.byte_end, 24);
                assert_eq!(token.position, 2);
                assert_eq!(token.position_length, 4);
                assert_eq!(
                    token.details(),
                    vec!["名詞", "数", "*", "*", "*", "*", "*", "*", "*",]
                );
            }
            {
                let token = tokens_iter.next().unwrap();
                assert_eq!(token.surface, Cow::Borrowed("円"));
                assert_eq!(token.byte_start, 24);
                assert_eq!(token.byte_end, 27);
                assert_eq!(token.position, 6);
                assert_eq!(token.position_length, 1);
                assert_eq!(
                    token.details(),
                    vec![
                        "名詞",
                        "接尾",
                        "助数詞",
                        "*",
                        "*",
                        "*",
                        "円",
                        "エン",
                        "エン",
                    ]
                );
            }
        }

        {
            // The counter stays a separate token. Merged into the number token it would make the
            // token something other than a numeral, and `一万円` would be left unconverted.
            let text = "一万円";
            let tokens = tokenizer.tokenize(text).unwrap();
            let surfaces: Vec<&str> = tokens.iter().map(|token| token.surface.as_ref()).collect();
            assert_eq!(surfaces, ["10000", "円"]);
        }

        {
            let text = "ここは騒々しい";
            let mut tokens = tokenizer.tokenize(text).unwrap();
            let mut tokens_iter = tokens.iter_mut();
            {
                let token = tokens_iter.next().unwrap();
                assert_eq!(token.surface, Cow::Borrowed("ここ"));
                assert_eq!(token.byte_start, 0);
                assert_eq!(token.byte_end, 6);
                assert_eq!(token.position, 0);
                assert_eq!(token.position_length, 1);
                assert_eq!(
                    token.details(),
                    vec![
                        "名詞",
                        "代名詞",
                        "一般",
                        "*",
                        "*",
                        "*",
                        "ここ",
                        "ココ",
                        "ココ",
                    ]
                );
            }
            {
                let token = tokens_iter.next().unwrap();
                assert_eq!(token.surface, Cow::Borrowed("騒騒しい"));
                assert_eq!(token.byte_start, 9);
                assert_eq!(token.byte_end, 21);
                assert_eq!(token.position, 2);
                assert_eq!(token.position_length, 1);
                assert_eq!(
                    token.details(),
                    vec![
                        "形容詞",
                        "自立",
                        "*",
                        "*",
                        "形容詞・イ段",
                        "基本形",
                        "騒騒しい",
                        "ソウゾウシイ",
                        "ソーゾーシイ",
                    ]
                );
            }
        }
    }

    #[test]
    #[cfg(not(windows))]
    #[should_panic(expected = "No such file or directory")]
    fn test_create_tokenizer_builder_from_non_existent_file() {
        use std::path::PathBuf;

        use crate::tokenizer::TokenizerBuilder;

        let config_file = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../resources")
            .join("config")
            .join("non_existent_file.yml");

        TokenizerBuilder::from_file(&config_file).unwrap();
    }

    #[test]
    #[cfg(windows)]
    #[should_panic(expected = "The system cannot find the file specified.")]
    fn test_create_tokenizer_builder_from_non_existent_file() {
        use std::path::PathBuf;

        use crate::tokenizer::TokenizerBuilder;

        let config_file = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../resources")
            .join("config")
            .join("non_existent_file.yml");

        TokenizerBuilder::from_file(&config_file).unwrap();
    }

    #[test]
    #[should_panic(expected = "Invalid YAML")]
    fn test_create_tokenizer_builder_from_invalid_file() {
        use std::path::PathBuf;

        use crate::tokenizer::TokenizerBuilder;

        let config_file = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../resources")
            .join("config")
            .join("invalid.yml");

        TokenizerBuilder::from_file(&config_file).unwrap();
    }

    #[test]
    #[cfg(feature = "embed-ipadic")]
    fn test_tokenize_nbest_1best_matches_tokenize() {
        use crate::tokenizer::TokenizerBuilder;

        let mut builder = TokenizerBuilder::new().unwrap();
        builder.set_segmenter_dictionary("embedded://ipadic");

        let tokenizer = builder.build().unwrap();

        let text = "すもももももももものうち";
        let normal_tokens = tokenizer.tokenize(text).unwrap();
        let nbest_results = tokenizer.tokenize_nbest(text, 1, false, None).unwrap();

        assert_eq!(nbest_results.len(), 1);
        let (nbest_tokens, _cost) = &nbest_results[0];
        assert_eq!(normal_tokens.len(), nbest_tokens.len());
        for (normal, nbest) in normal_tokens.iter().zip(nbest_tokens.iter()) {
            assert_eq!(normal.surface.as_ref(), nbest.surface.as_ref());
        }
    }

    #[test]
    #[cfg(feature = "embed-ipadic")]
    fn test_tokenize_nbest_multiple_results() {
        use crate::tokenizer::TokenizerBuilder;

        let mut builder = TokenizerBuilder::new().unwrap();
        builder.set_segmenter_dictionary("embedded://ipadic");

        let tokenizer = builder.build().unwrap();

        let text = "すもももももももものうち";
        let results = tokenizer.tokenize_nbest(text, 5, false, None).unwrap();

        // Should return multiple results for ambiguous text
        assert!(results.len() >= 2);

        // All results should cover the full text
        for (tokens, _cost) in &results {
            assert!(!tokens.is_empty());
        }
    }

    #[test]
    #[cfg(feature = "embed-ipadic")]
    fn test_tokenize_nbest_empty_input() {
        use crate::tokenizer::TokenizerBuilder;

        let mut builder = TokenizerBuilder::new().unwrap();
        builder.set_segmenter_dictionary("embedded://ipadic");
        let tokenizer = builder.build().unwrap();

        // An empty input gets one result without tokens, as an input of
        // skipped whitespace does (#1147), through the tokenizer and its
        // reusable worker alike.
        let spaces = tokenizer.tokenize_nbest("   ", 3, false, None).unwrap();
        assert_eq!(spaces.len(), 1);
        let results = tokenizer.tokenize_nbest("", 3, false, None).unwrap();
        assert_eq!(results.len(), 1);
        assert!(results[0].0.is_empty());
        assert_eq!(results[0].1, spaces[0].1);

        let mut worker = tokenizer.new_worker();
        let results = worker.tokenize_nbest("", 3, false, None).unwrap();
        assert_eq!(results.len(), 1);
        assert!(results[0].0.is_empty());
        assert_eq!(results[0].1, spaces[0].1);
    }
}
