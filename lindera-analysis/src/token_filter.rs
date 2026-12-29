mod case;
mod compound;
/// This module defines various token filters and provides functionality to load them.
///
/// # Modules
/// - `japanese_base_form`: Contains the Japanese base form token filter.
/// - `japanese_compound_word`: Contains the Japanese compound word token filter.
/// - `japanese_dependency`: Contains the Japanese dependency token filter (feature `dependency`).
/// - `japanese_dependency_pair`: Contains the Japanese dependency pair token filter.
/// - `japanese_kana`: Contains the Japanese kana token filter.
/// - `japanese_katakana_stem`: Contains the Japanese katakana stem token filter.
/// - `japanese_keep_tags`: Contains the Japanese keep tags token filter.
/// - `japanese_number`: Contains the Japanese number token filter.
/// - `japanese_reading_form`: Contains the Japanese reading form token filter.
/// - `japanese_stop_tags`: Contains the Japanese stop tags token filter.
/// - `keep_words`: Contains the keep words token filter.
/// - `korean_compound_word`: Contains the Korean compound word token filter.
/// - `korean_decompound`: Contains the Korean decompound token filter.
/// - `korean_keep_tags`: Contains the Korean keep tags token filter.
/// - `korean_number`: Contains the Korean number token filter.
/// - `korean_reading_form`: Contains the Korean reading form token filter.
/// - `korean_stop_tags`: Contains the Korean stop tags token filter.
/// - `length`: Contains the length token filter.
/// - `lowercase`: Contains the lowercase token filter.
/// - `mapping`: Contains the mapping token filter.
/// - `remove_diacritical_mark`: Contains the remove diacritical mark token filter.
/// - `stop_words`: Contains the stop words token filter.
/// - `uppercase`: Contains the uppercase token filter.
///
/// # Traits
/// - `TokenFilter`: A trait for token filters that can be applied to a vector of tokens.
/// - `TokenFilterClone`: A trait for cloning boxed token filters.
///
/// # Structs
/// - `BoxTokenFilter`: A boxed token filter that implements `TokenFilter`.
/// - `TokenFilterLoader`: A loader for creating token filters from configuration values.
///
/// # Usage
/// The `TokenFilterLoader` struct provides methods to load token filters from configuration values
/// or command-line flags. The `TokenFilter` trait defines the interface for token filters, and
/// `BoxTokenFilter` is a boxed implementation of a token filter.
pub mod japanese_base_form;
pub mod japanese_compound_word;
#[cfg(feature = "dependency")]
pub mod japanese_dependency;
pub mod japanese_dependency_pair;
pub mod japanese_kana;
pub mod japanese_katakana_stem;
pub mod japanese_keep_tags;
pub mod japanese_number;
pub mod japanese_reading_form;
pub mod japanese_stop_tags;
pub mod keep_words;
pub mod korean_compound_word;
pub mod korean_decompound;
pub mod korean_keep_tags;
pub mod korean_number;
pub mod korean_reading_form;
pub mod korean_stop_tags;
pub mod length;
pub mod lowercase;
pub mod mapping;
mod numeral;
pub mod remove_diacritical_mark;
pub mod stop_words;
mod tags;
pub mod uppercase;

use serde_json::Value;
use std::ops::Deref;

use crate::parse_cli_flag;
use crate::token_filter::japanese_base_form::{
    JAPANESE_BASE_FORM_TOKEN_FILTER_NAME, JapaneseBaseFormTokenFilter,
};
use crate::token_filter::japanese_compound_word::{
    JAPANESE_COMPOUND_WORD_TOKEN_FILTER_NAME, JapaneseCompoundWordTokenFilter,
};
#[cfg(feature = "dependency")]
use crate::token_filter::japanese_dependency::{
    JAPANESE_DEPENDENCY_TOKEN_FILTER_NAME, JapaneseDependencyTokenFilter,
};
use crate::token_filter::japanese_dependency_pair::{
    JAPANESE_DEPENDENCY_PAIR_TOKEN_FILTER_NAME, JapaneseDependencyPairTokenFilter,
};
use crate::token_filter::japanese_kana::{
    JAPANESE_KANA_TOKEN_FILTER_NAME, JapaneseKanaTokenFilter,
};
use crate::token_filter::japanese_katakana_stem::{
    JAPANESE_KATAKANA_STEM_TOKEN_FILTER_NAME, JapaneseKatakanaStemTokenFilter,
};
use crate::token_filter::japanese_keep_tags::{
    JAPANESE_KEEP_TAGS_TOKEN_FILTER_NAME, JapaneseKeepTagsTokenFilter,
};
use crate::token_filter::japanese_number::{
    JAPANESE_NUMBER_TOKEN_FILTER_NAME, JapaneseNumberTokenFilter,
};
use crate::token_filter::japanese_reading_form::{
    JAPANESE_READING_FORM_TOKEN_FILTER_NAME, JapaneseReadingFormTokenFilter,
};
use crate::token_filter::japanese_stop_tags::{
    JAPANESE_STOP_TAGS_TOKEN_FILTER_NAME, JapaneseStopTagsTokenFilter,
};
use crate::token_filter::keep_words::{KEEP_WORDS_TOKEN_FILTER_NAME, KeepWordsTokenFilter};
use crate::token_filter::korean_compound_word::{
    KOREAN_COMPOUND_WORD_TOKEN_FILTER_NAME, KoreanCompoundWordTokenFilter,
};
use crate::token_filter::korean_decompound::{
    KOREAN_DECOMPOUND_TOKEN_FILTER_NAME, KoreanDecompoundTokenFilter,
};
use crate::token_filter::korean_keep_tags::{
    KOREAN_KEEP_TAGS_TOKEN_FILTER_NAME, KoreanKeepTagsTokenFilter,
};
use crate::token_filter::korean_number::{
    KOREAN_NUMBER_TOKEN_FILTER_NAME, KoreanNumberTokenFilter,
};
use crate::token_filter::korean_reading_form::{
    KOREAN_READING_FORM_TOKEN_FILTER_NAME, KoreanReadingFormTokenFilter,
};
use crate::token_filter::korean_stop_tags::{
    KOREAN_STOP_TAGS_TOKEN_FILTER_NAME, KoreanStopTagsTokenFilter,
};
use crate::token_filter::length::{LENGTH_TOKEN_FILTER_NAME, LengthTokenFilter};
use crate::token_filter::lowercase::{LOWERCASE_TOKEN_FILTER_NAME, LowercaseTokenFilter};
use crate::token_filter::mapping::{MAPPING_TOKEN_FILTER_NAME, MappingTokenFilter};
use crate::token_filter::remove_diacritical_mark::{
    REMOVE_DIACRITICAL_TOKEN_FILTER_NAME, RemoveDiacriticalMarkTokenFilter,
};
use crate::token_filter::stop_words::{STOP_WORDS_TOKEN_FILTER_NAME, StopWordsTokenFilter};
use crate::token_filter::uppercase::{UPPERCASE_TOKEN_FILTER_NAME, UppercaseTokenFilter};
use crate::{LinderaErrorKind, LinderaResult};
use lindera_segmenter::token::Token;

/// A trait for token filters that can be applied to a vector of tokens.
///
/// This trait requires the implementor to be `'static`, `Send`, `Sync`, and
/// implement the `TokenFilterClone` trait. It provides methods to get the
/// name of the filter and to apply the filter to a mutable vector of tokens.
///
/// # Required Methods
///
/// - `name`: Returns the name of the token filter as a static string slice.
/// - `apply`: Applies the token filter to a mutable vector of tokens, returning
///   a `LinderaResult<()>`.
pub trait TokenFilter: 'static + Send + Sync + TokenFilterClone {
    fn name(&self) -> &'static str;
    fn apply(&self, tokens: &mut Vec<Token<'_>>) -> LinderaResult<()>;
}

/// A `BoxTokenFilter` is a wrapper around a boxed trait object that implements
/// the `TokenFilter` trait. This allows for dynamic dispatch of different
/// `TokenFilter` implementations at runtime. The `BoxTokenFilter` ensures that
/// the contained `TokenFilter` is thread-safe (`Send` and `Sync`) and has a
/// static lifetime.
pub struct BoxTokenFilter(Box<dyn TokenFilter + 'static + Send + Sync>);

impl Deref for BoxTokenFilter {
    type Target = dyn TokenFilter;

    fn deref(&self) -> &dyn TokenFilter {
        &*self.0
    }
}

impl<T: TokenFilter> From<T> for BoxTokenFilter {
    fn from(token_filter: T) -> BoxTokenFilter {
        BoxTokenFilter(Box::new(token_filter))
    }
}

/// A trait for cloning token filters.
///
/// This trait provides a method `box_clone` which allows for cloning
/// a token filter and returning it as a boxed trait object.
pub trait TokenFilterClone {
    fn box_clone(&self) -> BoxTokenFilter;
}

impl<T: TokenFilter + Clone + 'static> TokenFilterClone for T {
    fn box_clone(&self) -> BoxTokenFilter {
        BoxTokenFilter::from(self.clone())
    }
}

pub struct TokenFilterLoader {}

impl TokenFilterLoader {
    pub fn load_from_value(kind: &str, value: &Value) -> LinderaResult<BoxTokenFilter> {
        // Creates a `BoxTokenFilter` based on the provided `kind` and `value`.
        //
        // The function matches the `kind` against various predefined token filter names
        // and constructs the corresponding token filter using the configuration derived
        // from `value`. If the `kind` does not match any of the predefined names, an error
        // is returned.
        //
        // # Parameters
        // - `kind`: A string slice that specifies the type of token filter to create.
        // - `value`: A `serde_json::Value` that contains the configuration for the token filter.
        //
        // # Returns
        // - `Result<BoxTokenFilter, LinderaError>`: A boxed token filter if the `kind` is recognized,
        //   otherwise an error indicating that the token filter is unsupported.
        //
        // # Errors
        // - Returns `LinderaErrorKind::Deserialize` if the `kind` is not supported or if there is an
        //   error in creating the token filter from the provided `value`.
        let token_filter = match kind {
            JAPANESE_BASE_FORM_TOKEN_FILTER_NAME => {
                BoxTokenFilter::from(JapaneseBaseFormTokenFilter::from_config(value)?)
            }
            JAPANESE_COMPOUND_WORD_TOKEN_FILTER_NAME => {
                BoxTokenFilter::from(JapaneseCompoundWordTokenFilter::from_config(value)?)
            }
            #[cfg(feature = "dependency")]
            JAPANESE_DEPENDENCY_TOKEN_FILTER_NAME => {
                BoxTokenFilter::from(JapaneseDependencyTokenFilter::from_config(value)?)
            }
            #[cfg(not(feature = "dependency"))]
            "japanese_dependency" => {
                return Err(LinderaErrorKind::FeatureDisabled.with_error(anyhow::anyhow!(
                    "the token filter japanese_dependency needs a build with the feature `dependency`"
                )));
            }
            JAPANESE_DEPENDENCY_PAIR_TOKEN_FILTER_NAME => {
                BoxTokenFilter::from(JapaneseDependencyPairTokenFilter::from_config(value)?)
            }
            JAPANESE_KANA_TOKEN_FILTER_NAME => {
                BoxTokenFilter::from(JapaneseKanaTokenFilter::from_config(value)?)
            }
            JAPANESE_KATAKANA_STEM_TOKEN_FILTER_NAME => {
                BoxTokenFilter::from(JapaneseKatakanaStemTokenFilter::from_config(value)?)
            }
            JAPANESE_KEEP_TAGS_TOKEN_FILTER_NAME => {
                BoxTokenFilter::from(JapaneseKeepTagsTokenFilter::from_config(value)?)
            }
            JAPANESE_NUMBER_TOKEN_FILTER_NAME => {
                BoxTokenFilter::from(JapaneseNumberTokenFilter::from_config(value)?)
            }
            JAPANESE_READING_FORM_TOKEN_FILTER_NAME => {
                BoxTokenFilter::from(JapaneseReadingFormTokenFilter::from_config(value)?)
            }
            JAPANESE_STOP_TAGS_TOKEN_FILTER_NAME => {
                BoxTokenFilter::from(JapaneseStopTagsTokenFilter::from_config(value)?)
            }
            KEEP_WORDS_TOKEN_FILTER_NAME => {
                BoxTokenFilter::from(KeepWordsTokenFilter::from_config(value)?)
            }
            KOREAN_COMPOUND_WORD_TOKEN_FILTER_NAME => {
                BoxTokenFilter::from(KoreanCompoundWordTokenFilter::from_config(value)?)
            }
            KOREAN_DECOMPOUND_TOKEN_FILTER_NAME => {
                BoxTokenFilter::from(KoreanDecompoundTokenFilter::from_config(value)?)
            }
            KOREAN_KEEP_TAGS_TOKEN_FILTER_NAME => {
                BoxTokenFilter::from(KoreanKeepTagsTokenFilter::from_config(value)?)
            }
            KOREAN_NUMBER_TOKEN_FILTER_NAME => {
                BoxTokenFilter::from(KoreanNumberTokenFilter::from_config(value)?)
            }
            KOREAN_READING_FORM_TOKEN_FILTER_NAME => {
                BoxTokenFilter::from(KoreanReadingFormTokenFilter::from_config(value)?)
            }
            KOREAN_STOP_TAGS_TOKEN_FILTER_NAME => {
                BoxTokenFilter::from(KoreanStopTagsTokenFilter::from_config(value)?)
            }
            LENGTH_TOKEN_FILTER_NAME => {
                BoxTokenFilter::from(LengthTokenFilter::from_config(value)?)
            }
            LOWERCASE_TOKEN_FILTER_NAME => {
                BoxTokenFilter::from(LowercaseTokenFilter::from_config(value)?)
            }
            MAPPING_TOKEN_FILTER_NAME => {
                BoxTokenFilter::from(MappingTokenFilter::from_config(value)?)
            }
            REMOVE_DIACRITICAL_TOKEN_FILTER_NAME => {
                BoxTokenFilter::from(RemoveDiacriticalMarkTokenFilter::from_config(value)?)
            }
            STOP_WORDS_TOKEN_FILTER_NAME => {
                BoxTokenFilter::from(StopWordsTokenFilter::from_config(value)?)
            }
            UPPERCASE_TOKEN_FILTER_NAME => {
                BoxTokenFilter::from(UppercaseTokenFilter::from_config(value)?)
            }
            _ => {
                return Err(LinderaErrorKind::Deserialize
                    .with_error(anyhow::anyhow!("unsupported token filter: {kind}")));
            }
        };

        Ok(token_filter)
    }

    /// Loads a token filter based on a CLI flag string.
    ///
    /// # Arguments
    ///
    /// * `cli_flag` - A string slice representing the command-line interface (CLI) flag used to specify the token filter. The flag typically contains both the filter kind and its arguments.
    ///
    /// # Returns
    ///
    /// Returns a `LinderaResult<BoxTokenFilter>`, which is a boxed token filter, or an error if the CLI flag is invalid or the filter configuration cannot be loaded.
    ///
    /// # Process
    ///
    /// 1. **Parse CLI flag**:
    ///    - The `parse_cli_flag` function is called to extract the filter kind and its arguments from the `cli_flag` string.
    /// 2. **Load filter from parsed values**:
    ///    - The filter kind and arguments are passed to `load_from_value`, which constructs the appropriate token filter based on the parsed values.
    ///
    /// # Errors
    ///
    /// - If the CLI flag cannot be parsed, an error is returned: a flag is `<name>`, for a filter
    ///   with no arguments, or `<name>:<JSON of the arguments>`.
    /// - If the filter kind is not supported, or the filter cannot work with its configuration, an error is returned during the filter loading process. Some mistakes, such as an argument that the filter does not know, are ignored with a warning in v7, and will be errors in v8.0.0.
    ///
    /// # Details
    ///
    /// - The CLI flag is parsed into a filter kind and arguments. These are then used to load the appropriate token filter using the `load_from_value` function.
    pub fn load_from_cli_flag(cli_flag: &str) -> LinderaResult<BoxTokenFilter> {
        let (kind, args) = parse_cli_flag("token", cli_flag)?;

        let character_filter = Self::load_from_value(kind, &args)?;

        Ok(character_filter)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_kind_that_is_not_a_token_filter_is_unsupported() {
        let error = TokenFilterLoader::load_from_value("no_such_filter", &json!({}))
            .err()
            .unwrap();
        assert_eq!(error.kind(), LinderaErrorKind::Deserialize);
        assert!(
            error
                .to_string()
                .contains("unsupported token filter: no_such_filter")
        );
    }

    /// The filters that have no argument, or a default for each.
    const WITHOUT_ARGUMENTS: [&str; 11] = [
        "japanese_base_form",
        "japanese_dependency_pair",
        "japanese_number",
        "japanese_reading_form",
        "korean_decompound",
        "korean_number",
        "korean_reading_form",
        "length",
        "lowercase",
        "remove_diacritical_mark",
        "uppercase",
    ];

    #[test]
    fn a_flag_with_the_name_alone_loads_a_filter_without_arguments() {
        for kind in WITHOUT_ARGUMENTS {
            let filter = TokenFilterLoader::load_from_cli_flag(kind)
                .unwrap_or_else(|error| panic!("{kind}: {error}"));
            assert_eq!(filter.name(), kind);
            // As the empty object does.
            let with_object = TokenFilterLoader::load_from_cli_flag(&format!("{kind}:{{}}"))
                .unwrap_or_else(|error| panic!("{kind}:{{}}: {error}"));
            assert_eq!(with_object.name(), kind);
        }
    }

    #[test]
    fn a_flag_with_the_name_alone_of_a_filter_that_requires_an_argument_gives_its_error() {
        for (kind, message) in [
            ("japanese_keep_tags", "tags is required"),
            ("japanese_kana", "missing kind config."),
            ("stop_words", "words is required"),
            ("mapping", "mapping must be an object."),
        ] {
            let error = TokenFilterLoader::load_from_cli_flag(kind).err().unwrap();
            assert!(error.to_string().contains(message), "{kind}: {error}");
            // The same error as with the empty object.
            let with_object = TokenFilterLoader::load_from_cli_flag(&format!("{kind}:{{}}"))
                .err()
                .unwrap();
            assert_eq!(error.to_string(), with_object.to_string(), "{kind}");
        }
        let error = TokenFilterLoader::load_from_cli_flag("no_such_filter")
            .err()
            .unwrap();
        assert!(
            error
                .to_string()
                .contains("unsupported token filter: no_such_filter"),
            "{error}"
        );
    }

    #[test]
    fn a_flag_that_cannot_be_read_names_the_token_filter() {
        let error = TokenFilterLoader::load_from_cli_flag("lowercase:")
            .err()
            .unwrap();
        assert_eq!(error.kind(), LinderaErrorKind::Args);
        assert!(
            error.to_string().contains(
                "token filter `lowercase:`: nothing follows the `:` of the filter lowercase"
            ),
            "{error}"
        );
        let error = TokenFilterLoader::load_from_cli_flag("length:{min}")
            .err()
            .unwrap();
        assert_eq!(error.kind(), LinderaErrorKind::Args);
        assert!(
            error.to_string().contains(
                "token filter `length:{min}`: the arguments of the filter length are not JSON"
            ),
            "{error}"
        );
        // With arguments, as before.
        let filter = TokenFilterLoader::load_from_cli_flag(r#"length:{"min": 2}"#).unwrap();
        assert_eq!(filter.name(), "length");
    }
}
