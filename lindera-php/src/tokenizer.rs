//! Tokenizer implementation for morphological analysis in PHP.
//!
//! This module provides a builder pattern for creating tokenizers and the tokenizer itself.
//! The build-flow orchestration is delegated to
//! [`lindera_binding::CoreTokenizerBuilder`] / [`lindera_binding::CoreTokenizer`];
//! this module only adds the ext-php-rs wrappers and the Zval conversion.

use std::num::NonZeroUsize;
use std::path::Path;

use ext_php_rs::prelude::*;
use ext_php_rs::types::{ZendClassObject, ZendHashTable, Zval};

use lindera_binding::argument::Positive;
use lindera_binding::{CoreTokenizer, CoreTokenizerBuilder};

use crate::character_filter::PhpCharacterFilter;
use crate::convert::{ConvertError, NameOr, config_arg, int_arg, nullable_int_arg, zval_to_value};
use crate::dictionary::{PhpDictionary, PhpUserDictionary};
use crate::error::{lindera_type_err, lindera_value_err};
use crate::mode::PhpMode;
use crate::token::PhpToken;
use crate::token_filter::PhpTokenFilter;

/// Converts a left-space penalty setting from PHP to JSON.
///
/// # Arguments
///
/// * `value` - `null`, a boolean, or an associative array with a `rules`
///   key.
///
/// # Returns
///
/// The JSON value to hand to the core, or a `ValueError`. The shared
/// converter throws a plain `Exception` for objects and NAN/INF; this reports
/// them as a `ValueError` that names the setting, like every other rejected
/// value, and keeps the reason for a value that nests too deeply.
fn space_penalty_value(value: &Zval) -> PhpResult<serde_json::Value> {
    zval_to_value(value).map_err(|error| match error {
        ConvertError::Unsupported(_) => lindera_value_err(
            "space_penalty must be null, a boolean or an array with a \"rules\" key \
             (objects and non-finite floats are not supported)",
        ),
        ConvertError::TooDeep => PhpException::from(error),
    })
}

/// Converts a break-characters setting from PHP.
///
/// The setter takes the raw value rather than an `Option<String>`, so that
/// the argument stays required (see [`skip_whitespace_value`]) and a value of
/// another type is rejected instead of being taken as `null`.
///
/// # Arguments
///
/// * `value` - `null` or a string.
///
/// # Returns
///
/// `None` for `null`, the string otherwise, or a `TypeError` for a value of
/// any other type.
fn break_characters_value(value: &Zval) -> PhpResult<Option<String>> {
    if value.is_null() {
        return Ok(None);
    }
    value
        .string()
        .map(Some)
        .ok_or_else(|| lindera_type_err("break_characters must be null or a string"))
}

/// Converts a whitespace-skipping setting from PHP.
///
/// The setter takes the raw value rather than an `Option<bool>` to keep its
/// argument required, as in the other bindings and as for `setSpacePenalty`:
/// ext-php-rs makes a trailing parameter whose type accepts `null` optional,
/// with a `null` default, so `setSkipWhitespace()` would silently restore the
/// dictionary's default.
///
/// # Arguments
///
/// * `value` - `null` or a boolean.
///
/// # Returns
///
/// `None` for `null`, the boolean otherwise, or a `TypeError` for a value of
/// any other type.
fn skip_whitespace_value(value: &Zval) -> PhpResult<Option<bool>> {
    if value.is_null() {
        return Ok(None);
    }
    value
        .bool()
        .map(Some)
        .ok_or_else(|| lindera_type_err("skip_whitespace must be null or a boolean"))
}

/// Converts the `args` that a builder method takes next to the name of a
/// filter.
///
/// # Arguments
///
/// * `args` - The argument: an associative array, `null`, or omitted.
///
/// # Returns
///
/// The JSON value, or the exception of a [`ConvertError`].
fn named_filter_args(args: Option<&Zval>) -> PhpResult<serde_json::Value> {
    match args {
        Some(args) => Ok(zval_to_value(args)?),
        None => Ok(serde_json::Value::Object(serde_json::Map::new())),
    }
}

/// Checks that no `args` are given next to a filter object, which has its
/// own.
///
/// # Arguments
///
/// * `args` - The argument, which may be `null` or omitted.
///
/// # Returns
///
/// Nothing, or a `ValueError`.
fn no_filter_args(args: Option<&Zval>) -> PhpResult<()> {
    if args.is_some_and(|args| !args.is_null()) {
        return Err(lindera_value_err(
            "args cannot be given with a filter object, which has its own",
        ));
    }
    Ok(())
}

/// Builder for creating a Tokenizer with custom configuration.
///
/// The builder allows configuration of dictionaries, modes, and filter
/// pipelines. The methods that change the configuration return the builder
/// itself, so the calls can be chained; call `build()` to create the
/// Tokenizer.
#[php_class]
#[php(name = "Lindera\\TokenizerBuilder")]
pub struct PhpTokenizerBuilder {
    /// The inner lindera-binding builder.
    inner: CoreTokenizerBuilder,
}

/// The PHP object of a builder. A method that returns the one it is called on
/// returns `$this`.
type Builder = ZendClassObject<PhpTokenizerBuilder>;

#[php_impl]
impl PhpTokenizerBuilder {
    /// Creates a new TokenizerBuilder with the default configuration, or with that of
    /// the file that the environment variable `LINDERA_CONFIG_FILE` names. A
    /// library should use `fromConfig`, which does not read the environment.
    ///
    /// # Returns
    ///
    /// A new TokenizerBuilder instance.
    pub fn __construct() -> PhpResult<Self> {
        let inner = CoreTokenizerBuilder::new().map_err(lindera_value_err)?;
        Ok(Self { inner })
    }

    /// Creates a TokenizerBuilder with the configuration of a file. Exposed
    /// to PHP as the static method `fromFile`.
    ///
    /// # Arguments
    ///
    /// * `file_path` - Path to the configuration file.
    ///
    /// # Returns
    ///
    /// A new TokenizerBuilder instance, or a `ValueError` for a file that
    /// cannot be read. A call on a builder (`$builder->fromFile()`) leaves
    /// that builder as it is.
    pub fn from_file(file_path: String) -> PhpResult<Self> {
        let inner =
            CoreTokenizerBuilder::from_file(Path::new(&file_path)).map_err(lindera_value_err)?;
        Ok(Self { inner })
    }

    /// Creates a TokenizerBuilder from a configuration, without reading the
    /// environment. Exposed to PHP as the static method `fromConfig`.
    ///
    /// # Arguments
    ///
    /// * `config` - An associative array with what a configuration file
    ///   holds: `segmenter`, `character_filters` and `token_filters`, each of
    ///   which can be left out. `[]` is a builder without settings.
    ///
    /// # Returns
    ///
    /// A new TokenizerBuilder instance, a `TypeError` for another value than
    /// an array and for something inside it that has no JSON form, or a
    /// `ValueError` for a list, for a `segmenter` that is not an associative
    /// array, and for an array that nests too deeply.
    pub fn from_config(config: &ZendHashTable) -> PhpResult<Self> {
        let inner =
            CoreTokenizerBuilder::from_config(config_arg(config)?).map_err(lindera_value_err)?;
        Ok(Self { inner })
    }

    /// Sets the tokenization mode.
    ///
    /// # Arguments
    ///
    /// * `mode` - The `Lindera\Mode`, with its penalty for decompose mode.
    ///   A value of another type throws a `TypeError`.
    ///
    /// # Returns
    ///
    /// The builder.
    pub fn set_mode<'a>(self_: &'a Builder, mode: &PhpMode) -> PhpResult<&'a Builder> {
        self_.try_borrow_mut()?.inner.set_mode(mode.as_lindera());
        Ok(self_)
    }

    /// Sets the dictionary: a path, or a loaded `Lindera\Dictionary`.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the dictionary directory, embedded dictionary
    ///   name, or `Lindera\Dictionary`.
    ///
    /// # Returns
    ///
    /// The builder, or a `TypeError` for a value of another type.
    pub fn set_dictionary<'a>(self_: &'a Builder, path: &Zval) -> PhpResult<&'a Builder> {
        let dictionary = NameOr::<PhpDictionary>::from_argument(path)?;
        let builder = &mut self_.try_borrow_mut()?.inner;
        match dictionary {
            NameOr::Name(path) => builder.set_dictionary(path),
            NameOr::Object(dictionary) => builder.set_dictionary_instance(dictionary.inner.clone()),
        };
        Ok(self_)
    }

    /// Sets the user dictionary: a URI, or a loaded
    /// `Lindera\UserDictionary`.
    ///
    /// # Arguments
    ///
    /// * `uri` - URI to the user dictionary, or `Lindera\UserDictionary`.
    ///
    /// # Returns
    ///
    /// The builder, or a `TypeError` for a value of another type.
    pub fn set_user_dictionary<'a>(self_: &'a Builder, uri: &Zval) -> PhpResult<&'a Builder> {
        let dictionary = NameOr::<PhpUserDictionary>::from_argument(uri)?;
        let builder = &mut self_.try_borrow_mut()?.inner;
        match dictionary {
            NameOr::Name(uri) => builder.set_user_dictionary(uri),
            NameOr::Object(dictionary) => {
                builder.set_user_dictionary_instance(dictionary.inner.clone())
            }
        };
        Ok(self_)
    }

    /// Sets whether to keep whitespace in tokenization results.
    ///
    /// Kept whitespace also stays in the lattice, so the other tokens can
    /// differ from those of the default output, which skips whitespace as
    /// MeCab does.
    ///
    /// # Arguments
    ///
    /// * `keep_whitespace` - If true, whitespace tokens will be included.
    ///
    /// # Returns
    ///
    /// The builder.
    pub fn set_keep_whitespace(self_: &Builder, keep_whitespace: bool) -> PhpResult<&Builder> {
        self_
            .try_borrow_mut()?
            .inner
            .set_keep_whitespace(keep_whitespace);
        Ok(self_)
    }

    /// Sets whether whitespace is skipped in the lattice, with the same
    /// meaning as `segmenter.skip_whitespace` in a config file. Exposed to
    /// PHP as `setSkipWhitespace(mixed $skip_whitespace)`.
    ///
    /// `true` skips whitespace, so the words on either side connect directly,
    /// as MeCab does; `false` keeps whitespace in the lattice as a node of
    /// its own, as before v7 (it is still dropped from the output); `null`
    /// goes back to the default of the dictionary's `metadata.json`
    /// (skipping, except with SudachiDict). No effect while whitespace tokens
    /// are kept (`setKeepWhitespace(true)`).
    ///
    /// # Arguments
    ///
    /// * `skip_whitespace` - The setting: a boolean, or `null` for the
    ///   dictionary's default. The argument is required.
    ///
    /// # Returns
    ///
    /// The builder, or a `TypeError` for a value of any other type.
    pub fn set_skip_whitespace<'a>(
        self_: &'a Builder,
        skip_whitespace: &Zval,
    ) -> PhpResult<&'a Builder> {
        let skip_whitespace = skip_whitespace_value(skip_whitespace)?;
        self_
            .try_borrow_mut()?
            .inner
            .set_skip_whitespace(skip_whitespace);
        Ok(self_)
    }

    /// Sets the break characters, with the same meaning as
    /// `segmenter.break_characters` in a config file. Exposed to PHP as
    /// `setBreakCharacters(mixed $break_characters)`.
    ///
    /// Each character of the string is a break character: no unknown word,
    /// nor, in decompose mode, any system-dictionary word, crosses a
    /// boundary between a break character and another character. An empty
    /// string turns the rule off, which gives MeCab's segmentation; `null`
    /// goes back to the default, `・`.
    ///
    /// # Arguments
    ///
    /// * `break_characters` - The setting: a string, or `null` for the
    ///   default. The argument is required.
    ///
    /// # Returns
    ///
    /// The builder, or a `TypeError` for a value of any other type.
    pub fn set_break_characters<'a>(
        self_: &'a Builder,
        break_characters: &Zval,
    ) -> PhpResult<&'a Builder> {
        let break_characters = break_characters_value(break_characters)?;
        self_
            .try_borrow_mut()?
            .inner
            .set_break_characters(break_characters.as_deref());
        Ok(self_)
    }

    /// Sets the left-space penalty (Korean), with the same meaning as
    /// `segmenter.space_penalty` in a config file. Exposed to PHP as
    /// `setSpacePenalty(mixed $value)`.
    ///
    /// - `null` restores the default: the rules the dictionary ships, if any
    ///   (ko-dic ships mecab-ko-dic's rules, so they apply unless turned off);
    /// - `false` turns the penalty off;
    /// - `true` requires the dictionary's rules (`build()` fails if it ships
    ///   none);
    /// - an associative array such as
    ///   `['rules' => [['pos' => ['JKS'], 'cost' => 6000]]]` applies those
    ///   rules instead.
    ///
    /// # Arguments
    ///
    /// * `value` - The setting: `null`, a boolean, or an associative array
    ///   with a `rules` key.
    ///
    /// # Returns
    ///
    /// The builder, or a `ValueError` when `value` is not one of the forms
    /// above, including when it holds an object or a non-finite float
    /// anywhere inside, or when it nests arrays more than 128 levels deep.
    pub fn set_space_penalty<'a>(self_: &'a Builder, value: &Zval) -> PhpResult<&'a Builder> {
        let value = space_penalty_value(value)?;
        self_
            .try_borrow_mut()?
            .inner
            .set_space_penalty(&value)
            .map_err(lindera_value_err)?;
        Ok(self_)
    }

    /// Appends a character filter to the filter pipeline.
    ///
    /// # Arguments
    ///
    /// * `kind` - Type of character filter to add, or a
    ///   `Lindera\CharacterFilter`.
    /// * `args` - Optional associative array of filter arguments, only with a
    ///   type.
    ///
    /// # Returns
    ///
    /// The builder, a `TypeError` for a `kind` of another type, or a
    /// `ValueError` for `args` next to a `Lindera\CharacterFilter`.
    pub fn append_character_filter<'a>(
        self_: &'a Builder,
        kind: &Zval,
        args: Option<&Zval>,
    ) -> PhpResult<&'a Builder> {
        match NameOr::<PhpCharacterFilter>::from_argument(kind)? {
            NameOr::Name(kind) => {
                let args = named_filter_args(args)?;
                self_
                    .try_borrow_mut()?
                    .inner
                    .append_character_filter(kind, &args);
            }
            NameOr::Object(filter) => {
                no_filter_args(args)?;
                self_
                    .try_borrow_mut()?
                    .inner
                    .append_character_filter_instance(filter.inner.instance());
            }
        }
        Ok(self_)
    }

    /// Appends a token filter to the filter pipeline.
    ///
    /// # Arguments
    ///
    /// * `kind` - Type of token filter to add, or a `Lindera\TokenFilter`.
    /// * `args` - Optional associative array of filter arguments, only with a
    ///   type.
    ///
    /// # Returns
    ///
    /// The builder, a `TypeError` for a `kind` of another type, or a
    /// `ValueError` for `args` next to a `Lindera\TokenFilter`.
    pub fn append_token_filter<'a>(
        self_: &'a Builder,
        kind: &Zval,
        args: Option<&Zval>,
    ) -> PhpResult<&'a Builder> {
        match NameOr::<PhpTokenFilter>::from_argument(kind)? {
            NameOr::Name(kind) => {
                let args = named_filter_args(args)?;
                self_
                    .try_borrow_mut()?
                    .inner
                    .append_token_filter(kind, &args);
            }
            NameOr::Object(filter) => {
                no_filter_args(args)?;
                self_
                    .try_borrow_mut()?
                    .inner
                    .append_token_filter_instance(filter.inner.instance());
            }
        }
        Ok(self_)
    }

    /// Builds the tokenizer with the configured settings.
    ///
    /// # Returns
    ///
    /// A configured Tokenizer instance ready for use.
    pub fn build(&self) -> PhpResult<PhpTokenizer> {
        let inner = self.inner.build().map_err(lindera_value_err)?;
        Ok(PhpTokenizer { inner })
    }
}

/// Tokenizer for performing morphological analysis.
///
/// The tokenizer processes text and returns tokens with their morphological features.
#[php_class]
#[php(name = "Lindera\\Tokenizer")]
pub struct PhpTokenizer {
    /// The inner lindera-binding tokenizer.
    inner: CoreTokenizer,
}

#[php_impl]
impl PhpTokenizer {
    /// Creates a new tokenizer with the given dictionary and mode.
    ///
    /// # Arguments
    ///
    /// * `dictionary` - Dictionary to use for tokenization.
    /// * `mode` - The `Lindera\Mode`, as `TokenizerBuilder::setMode()` takes
    ///   it. `null` (the default) is normal mode.
    /// * `user_dictionary` - Optional user dictionary for custom words.
    /// * `space_penalty` - The left-space penalty, in the forms
    ///   `TokenizerBuilder::setSpacePenalty()` accepts. `null` (the default)
    ///   keeps the rules the dictionary ships.
    ///
    /// A value of another type for `mode` or `user_dictionary` throws instead
    /// of selecting the default.
    ///
    /// # Returns
    ///
    /// A new Tokenizer instance, or a `ValueError` for an invalid
    /// space-penalty setting, as `setSpacePenalty()` and `build()` throw it,
    /// or for a user dictionary with a context ID outside the dictionary's
    /// connection matrix.
    pub fn __construct(
        dictionary: &PhpDictionary,
        mode: Option<&PhpMode>,
        user_dictionary: Option<&PhpUserDictionary>,
        space_penalty: Option<&Zval>,
    ) -> PhpResult<Self> {
        let mode = mode.map_or(lindera::mode::Mode::Normal, |mode| {
            mode.as_lindera().clone()
        });
        let space_penalty = match space_penalty {
            Some(value) => space_penalty_value(value)?,
            None => serde_json::Value::Null,
        };

        let dict = dictionary.inner.clone();
        let user_dict = user_dictionary.map(|d| d.inner.clone());

        let inner =
            CoreTokenizer::from_segmenter_with_space_penalty(mode, dict, user_dict, &space_penalty)
                .map_err(lindera_value_err)?;

        Ok(Self { inner })
    }

    /// Tokenizes the given text.
    ///
    /// # Arguments
    ///
    /// * `text` - Text to tokenize.
    ///
    /// # Returns
    ///
    /// A list of Token objects containing morphological features.
    pub fn tokenize(&self, text: String) -> PhpResult<Vec<PhpToken>> {
        let views = self.inner.tokenize(&text).map_err(lindera_value_err)?;
        Ok(views.into_iter().map(PhpToken::from_view).collect())
    }

    /// Tokenizes the given text and returns only the token surfaces.
    ///
    /// This is the fast path for wakati-style use: no Token objects are
    /// created and no morphological details are loaded, so it is
    /// significantly faster than `tokenize` when only the surface strings
    /// are needed. Exposed to PHP as `tokenizeSurfaces` (ext-php-rs
    /// converts snake_case method names to camelCase).
    ///
    /// # Arguments
    ///
    /// * `text` - Text to tokenize.
    ///
    /// # Returns
    ///
    /// An array of surface strings, in reading order.
    pub fn tokenize_surfaces(&self, text: String) -> PhpResult<Vec<String>> {
        let views = self
            .inner
            .tokenize_surfaces(&text)
            .map_err(lindera_value_err)?;
        Ok(views.into_iter().map(|view| view.surface).collect())
    }

    /// Tokenizes the given text and returns N-best results.
    ///
    /// Returns an array of associative arrays, each containing:
    /// - "tokens": array of Token objects
    /// - "cost": integer cost value
    ///
    /// # Arguments
    ///
    /// * `text` - Text to tokenize.
    /// * `n` - Number of N-best results to return, 0 or more.
    /// * `unique` - If true, only return unique segmentations. Default: false.
    /// * `cost_threshold` - Optional cost threshold for filtering results.
    ///
    /// A value of another type for `unique` or `cost_threshold` throws
    /// instead of selecting the default.
    ///
    /// # Returns
    ///
    /// A list of NbestResult entries, or a `ValueError` for a negative `n`.
    pub fn tokenize_nbest(
        &self,
        text: String,
        n: i64,
        unique: Option<bool>,
        cost_threshold: Option<i64>,
    ) -> PhpResult<Vec<PhpNbestResult>> {
        let n = int_arg("n", n)?;
        let unique_flag = unique.unwrap_or(false);
        let results = self
            .inner
            .tokenize_nbest(&text, n, unique_flag, cost_threshold)
            .map_err(lindera_value_err)?;

        let php_results: Vec<PhpNbestResult> = results
            .into_iter()
            .map(|(views, cost)| {
                let php_tokens = views.into_iter().map(PhpToken::from_view).collect();
                PhpNbestResult {
                    tokens: php_tokens,
                    cost,
                }
            })
            .collect();

        Ok(php_results)
    }

    /// Tokenizes every text of `texts`, each as `tokenize` does, on up to
    /// `max_threads` threads, and returns their tokens in the order of
    /// `texts`. Exposed to PHP as `tokenizeBatch`.
    ///
    /// The call waits until every text is tokenized, while the
    /// tokenization runs on several threads. The results are the same for
    /// every number of threads.
    ///
    /// # Arguments
    ///
    /// * `texts` - An array of texts.
    /// * `max_threads` - The most threads, 1 or more; `null` (the default)
    ///   is the number of CPUs.
    ///
    /// # Returns
    ///
    /// An array with the Token objects of each text, or a `ValueError` for
    /// a `max_threads` below 1.
    pub fn tokenize_batch(
        &self,
        texts: Vec<String>,
        max_threads: Option<i64>,
    ) -> PhpResult<Vec<Vec<PhpToken>>> {
        let max_threads = batch_threads(max_threads)?;
        let batch = self
            .inner
            .tokenize_batch(&texts, max_threads)
            .map_err(lindera_value_err)?;
        Ok(batch
            .into_iter()
            .map(|views| views.into_iter().map(PhpToken::from_view).collect())
            .collect())
    }

    /// Tokenizes every text of `texts` as `tokenizeSurfaces` does, on up to
    /// `max_threads` threads, as `tokenizeBatch` does. Exposed to PHP as
    /// `tokenizeSurfacesBatch`.
    ///
    /// # Arguments
    ///
    /// * `texts` - An array of texts.
    /// * `max_threads` - The most threads, 1 or more; `null` (the default)
    ///   is the number of CPUs.
    ///
    /// # Returns
    ///
    /// An array with the surface strings of each text, or a `ValueError`
    /// for a `max_threads` below 1.
    pub fn tokenize_surfaces_batch(
        &self,
        texts: Vec<String>,
        max_threads: Option<i64>,
    ) -> PhpResult<Vec<Vec<String>>> {
        let max_threads = batch_threads(max_threads)?;
        let batch = self
            .inner
            .tokenize_surfaces_batch(&texts, max_threads)
            .map_err(lindera_value_err)?;
        Ok(batch
            .into_iter()
            .map(|views| views.into_iter().map(|view| view.surface).collect())
            .collect())
    }

    /// Tokenizes every text of `texts` as `tokenizeNbest` does, on up to
    /// `max_threads` threads, as `tokenizeBatch` does. Exposed to PHP as
    /// `tokenizeNbestBatch`.
    ///
    /// # Arguments
    ///
    /// * `texts` - An array of texts.
    /// * `n` - Number of N-best results per text, 0 or more.
    /// * `unique` - If true, only return unique segmentations. Default: false.
    /// * `cost_threshold` - Optional cost threshold for filtering the results
    ///   of each text.
    /// * `max_threads` - The most threads, 1 or more; `null` (the default)
    ///   is the number of CPUs.
    ///
    /// # Returns
    ///
    /// An array with the NbestResult entries of each text, or a
    /// `ValueError` for a negative `n` or a `max_threads` below 1.
    pub fn tokenize_nbest_batch(
        &self,
        texts: Vec<String>,
        n: i64,
        unique: Option<bool>,
        cost_threshold: Option<i64>,
        max_threads: Option<i64>,
    ) -> PhpResult<Vec<Vec<PhpNbestResult>>> {
        let n = int_arg("n", n)?;
        let max_threads = batch_threads(max_threads)?;
        let batch = self
            .inner
            .tokenize_nbest_batch(
                &texts,
                n,
                unique.unwrap_or(false),
                cost_threshold,
                max_threads,
            )
            .map_err(lindera_value_err)?;
        Ok(batch
            .into_iter()
            .map(|results| {
                results
                    .into_iter()
                    .map(|(views, cost)| PhpNbestResult {
                        tokens: views.into_iter().map(PhpToken::from_view).collect(),
                        cost,
                    })
                    .collect()
            })
            .collect())
    }
}

/// Converts the `max_threads` argument of the batch methods, as `train`
/// checks its own.
///
/// # Arguments
///
/// * `max_threads` - The argument: `null`, omitted, or an `int`.
///
/// # Returns
///
/// The thread count, `None` for the default, or a `ValueError` for a value
/// below 1.
fn batch_threads(max_threads: Option<i64>) -> PhpResult<Option<NonZeroUsize>> {
    Ok(
        nullable_int_arg::<Positive<usize>>("max_threads", max_threads)?
            .and_then(|Positive(n)| NonZeroUsize::new(n)),
    )
}

/// N-best tokenization result containing tokens and their cost.
#[php_class]
#[php(name = "Lindera\\NbestResult")]
pub struct PhpNbestResult {
    /// The tokens in this result.
    tokens: Vec<PhpToken>,
    /// The total cost of this segmentation.
    cost: i64,
}

#[php_impl]
impl PhpNbestResult {
    /// Returns the tokens for this N-best result.
    ///
    /// # Returns
    ///
    /// A list of Token objects.
    #[php(getter, change_case = "snake_case")]
    pub fn tokens(&self) -> Vec<PhpToken> {
        self.tokens.clone()
    }

    /// Returns the cost of this segmentation.
    ///
    /// # Returns
    ///
    /// The cost value.
    #[php(getter, change_case = "snake_case")]
    pub fn cost(&self) -> i64 {
        self.cost
    }

    /// Returns a string representation.
    ///
    /// # Returns
    ///
    /// A string describing the N-best result.
    pub fn __to_string(&self) -> String {
        format!(
            "NbestResult(tokens={}, cost={})",
            self.tokens.len(),
            self.cost
        )
    }
}
