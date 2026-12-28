//! Shared tokenizer build-flow orchestration for the bindings.
//!
//! Each binding's tokenizer wrapper reimplements the same flow: configure a
//! [`lindera::analysis::tokenizer::TokenizerBuilder`], build a
//! [`lindera::analysis::tokenizer::Tokenizer`], and convert the resulting tokens. This
//! module collects that orchestration into [`CoreTokenizerBuilder`] and
//! [`CoreTokenizer`], leaving each binding to do only its FFI-value conversion
//! (`serde_json::Value` ⇔ the host language's argument type) and a thin wrapper.

use std::error::Error as _;
use std::num::NonZeroUsize;
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use serde_json::Value;

use lindera::analysis::character_filter::BoxCharacterFilter;
use lindera::analysis::token_filter::BoxTokenFilter;
use lindera::analysis::tokenizer::{Tokenizer, TokenizerBuilder};
use lindera::analysis::worker::AnalysisWorker;
use lindera::analysis::worker_pool::AnalysisWorkerPool;
use lindera::dictionary::{Dictionary, UserDictionary};
use lindera::mode::Mode;
use lindera::segmenter::Segmenter;
use lindera::space_penalty::SpacePenaltyConfig;
use lindera::token::Token;

use crate::error::{CoreError, CoreResult};
#[cfg(feature = "dependency")]
use crate::filter::CoreTokenFilter;
use crate::token::{SurfaceView, TokenView};

/// A left-space penalty setting, parsed from the value the bindings pass
/// (same meaning as `segmenter.space_penalty` in a YAML config).
#[derive(Debug, Clone, PartialEq)]
enum SpacePenaltySetting {
    /// `null`: keep the default, i.e. the rules the dictionary ships, if any.
    Default,
    /// `false`: turn the penalty off.
    Off,
    /// `true`: require the rules the dictionary ships.
    FromDictionary,
    /// An object with `rules`: apply these rules instead.
    Rules(SpacePenaltyConfig),
}

impl SpacePenaltySetting {
    /// Parses a binding-supplied value.
    ///
    /// # Arguments
    ///
    /// * `value` - `null`, a boolean, or an object such as
    ///   `{"rules": [{"pos": ["JKS"], "cost": 6000}]}`.
    ///
    /// # Returns
    ///
    /// The setting, or an invalid-argument error for any other value.
    fn from_value(value: &Value) -> CoreResult<Self> {
        match value {
            Value::Null => Ok(Self::Default),
            Value::Bool(false) => Ok(Self::Off),
            Value::Bool(true) => Ok(Self::FromDictionary),
            Value::Object(_) => serde_json::from_value(value.clone())
                .map(Self::Rules)
                .map_err(|err| {
                    CoreError::invalid_argument(format!("invalid space_penalty rules: {err}"))
                }),
            other => Err(CoreError::invalid_argument(format!(
                "space_penalty must be null, a boolean or an object with \"rules\", got {other}"
            ))),
        }
    }

    /// Applies the setting to a segmenter built with [`Segmenter::new`],
    /// which already carries the dictionary's default rules.
    ///
    /// # Arguments
    ///
    /// * `segmenter` - The segmenter to configure.
    ///
    /// # Returns
    ///
    /// `Ok(())`, or an error when the dictionary ships no rules for
    /// [`Self::FromDictionary`] or the rules cannot be applied to it.
    fn apply(&self, segmenter: &mut Segmenter) -> CoreResult<()> {
        match self {
            Self::Default => {}
            Self::Off => segmenter.set_space_penalty(None)?,
            Self::FromDictionary => segmenter.set_space_penalty_from_dictionary()?,
            Self::Rules(config) => segmenter.set_space_penalty(Some(config.clone()))?,
        }
        Ok(())
    }
}

/// The filters of one kind (character or token) appended to a builder.
///
/// The builder of `lindera` holds those appended by name, as configuration.
/// This holds the ones appended as objects, and where each belongs among
/// the others.
struct Appended<F> {
    /// How many filters were appended by name.
    by_name: usize,
    /// The filters appended as objects, each with the number of filters
    /// appended by name before it.
    instances: Vec<(usize, F)>,
}

impl<F> Appended<F> {
    /// No filter yet.
    fn new() -> Self {
        Self {
            by_name: 0,
            instances: Vec::new(),
        }
    }

    /// Notes a filter appended as an object.
    ///
    /// # Arguments
    ///
    /// * `filter` - The filter.
    fn push(&mut self, filter: F) {
        self.instances.push((self.by_name, filter));
    }

    /// Puts copies of the objects among the filters made from the
    /// configuration, each where it was appended.
    ///
    /// # Arguments
    ///
    /// * `filters` - The filters of the configuration: those of a
    ///   configuration file, then the ones appended by name.
    /// * `copy` - Copies a filter.
    fn insert_into(&self, filters: &mut Vec<F>, copy: impl Fn(&F) -> F) {
        let first = filters.len().saturating_sub(self.by_name);
        for (inserted, (before, filter)) in self.instances.iter().enumerate() {
            filters.insert(first + before + inserted, copy(filter));
        }
    }
}

/// Builder that orchestrates tokenizer configuration on behalf of the bindings.
///
/// Wraps [`lindera::analysis::tokenizer::TokenizerBuilder`]; filter arguments are passed
/// as [`serde_json::Value`] so the FFI-specific value conversion stays in each
/// binding.
pub struct CoreTokenizerBuilder {
    /// The backing lindera builder.
    inner: TokenizerBuilder,
    /// The character filters appended to this builder.
    character_filters: Appended<BoxCharacterFilter>,
    /// The token filters appended to this builder.
    token_filters: Appended<BoxTokenFilter>,
    /// The loaded system dictionary, used instead of the configured one.
    dictionary: Option<Dictionary>,
    /// The loaded user dictionary, used instead of the configured one.
    user_dictionary: Option<UserDictionary>,
}

impl CoreTokenizerBuilder {
    /// Creates a builder with the configuration of the file that the
    /// environment variable `LINDERA_CONFIG_FILE` names, or with an empty one
    /// when it is not set (see [`TokenizerBuilder::new`]).
    /// [`Self::from_config`] does not read the environment.
    pub fn new() -> CoreResult<Self> {
        Ok(Self::from_inner(TokenizerBuilder::new()?))
    }

    /// Wraps a builder of `lindera` to which nothing was appended yet.
    fn from_inner(inner: TokenizerBuilder) -> Self {
        Self {
            inner,
            character_filters: Appended::new(),
            token_filters: Appended::new(),
            dictionary: None,
            user_dictionary: None,
        }
    }

    /// Creates a builder from a YAML configuration file.
    pub fn from_file(file_path: &Path) -> CoreResult<Self> {
        Ok(Self::from_inner(TokenizerBuilder::from_file(file_path)?))
    }

    /// Creates a builder from a configuration: what a configuration file
    /// holds, as a value. It does not read the environment, as [`Self::new`]
    /// does, so a library that makes a tokenizer with settings of its own
    /// should use it (#1721).
    ///
    /// # Arguments
    ///
    /// * `config` - The configuration, converted from the binding's native
    ///   value. An empty object is a builder without settings.
    ///
    /// # Returns
    ///
    /// The builder, or an invalid-argument error when the configuration or
    /// its `segmenter` is not an object. `null` is refused for the
    /// configuration, unlike by [`TokenizerBuilder::from_config`]: it is what
    /// a variable that was never set is in many languages. Building the
    /// tokenizer reports a dictionary, a mode or a filter that is invalid.
    pub fn from_config(config: Value) -> CoreResult<Self> {
        if config.is_null() {
            return Err(CoreError::invalid_argument(
                "the tokenizer configuration must be a mapping, got null",
            ));
        }
        TokenizerBuilder::from_config(config)
            .map(Self::from_inner)
            .map_err(|err| {
                // The sentence alone, without the name and the kind of the
                // error around it.
                let sentence = err
                    .source()
                    .map_or_else(|| err.to_string(), |s| s.to_string());
                CoreError::invalid_argument(sentence)
            })
    }

    /// Sets the segmenter mode, with its penalty for decompose mode, as
    /// [`TokenizerBuilder::set_segmenter_mode`] does.
    ///
    /// # Arguments
    ///
    /// * `mode` - The mode.
    ///
    /// # Returns
    ///
    /// The builder, for chaining.
    pub fn set_mode(&mut self, mode: &Mode) -> &mut Self {
        self.inner.set_segmenter_mode(mode);
        self
    }

    /// Sets the segmenter dictionary URI / path, in place of the dictionary
    /// set before, of either kind.
    pub fn set_dictionary(&mut self, uri: &str) -> &mut Self {
        self.inner.set_segmenter_dictionary(uri);
        self.dictionary = None;
        self
    }

    /// Sets a dictionary that is already loaded, in place of the dictionary
    /// set before, of either kind. Every other setting of the builder applies
    /// to it as to one that [`Self::set_dictionary`] names.
    ///
    /// # Arguments
    ///
    /// * `dictionary` - The dictionary. A copy is cheap, as the copies share
    ///   the data.
    ///
    /// # Returns
    ///
    /// The builder, for chaining.
    pub fn set_dictionary_instance(&mut self, dictionary: Dictionary) -> &mut Self {
        self.dictionary = Some(dictionary);
        self
    }

    /// Sets the segmenter user-dictionary URI / path, in place of the user
    /// dictionary set before, of either kind.
    pub fn set_user_dictionary(&mut self, uri: &str) -> &mut Self {
        self.inner.set_segmenter_user_dictionary(uri);
        self.user_dictionary = None;
        self
    }

    /// Sets a user dictionary that is already loaded, in place of the user
    /// dictionary set before, of either kind.
    ///
    /// # Arguments
    ///
    /// * `user_dictionary` - The user dictionary. Each tokenizer the builder
    ///   makes gets a copy of its own.
    ///
    /// # Returns
    ///
    /// The builder, for chaining.
    pub fn set_user_dictionary_instance(&mut self, user_dictionary: UserDictionary) -> &mut Self {
        self.user_dictionary = Some(user_dictionary);
        self
    }

    /// Sets whether whitespace tokens are kept in the output.
    ///
    /// Kept whitespace also stays in the lattice, so the other tokens can
    /// differ from those of the default output, which skips whitespace as
    /// MeCab does.
    ///
    /// # Arguments
    ///
    /// * `keep_whitespace` - `true` to output whitespace tokens.
    ///
    /// # Returns
    ///
    /// The builder, for chaining.
    pub fn set_keep_whitespace(&mut self, keep_whitespace: bool) -> &mut Self {
        self.inner.set_segmenter_keep_whitespace(keep_whitespace);
        self
    }

    /// Sets whether whitespace is skipped in the lattice (see
    /// `Segmenter::skip_whitespace`), with the same meaning as
    /// `segmenter.skip_whitespace` in a YAML config:
    ///
    /// - `Some(true)` skips whitespace, so the words on either side connect
    ///   directly, as MeCab does;
    /// - `Some(false)` keeps whitespace in the lattice as a node of its own,
    ///   as before v7; it is still dropped from the output;
    /// - `None` removes the setting, so the default of the dictionary's
    ///   `metadata.json` applies (skipping, except with SudachiDict).
    ///
    /// A value set here overrides the dictionary's default and a setting
    /// loaded from a configuration file. It has no effect while whitespace
    /// tokens are kept ([`Self::set_keep_whitespace`]), because kept
    /// whitespace always stays in the lattice.
    ///
    /// # Arguments
    ///
    /// * `skip_whitespace` - The setting, or `None` for the dictionary's
    ///   default.
    ///
    /// # Returns
    ///
    /// The builder, for chaining.
    pub fn set_skip_whitespace(&mut self, skip_whitespace: Option<bool>) -> &mut Self {
        match skip_whitespace {
            Some(skip_whitespace) => {
                self.inner.set_segmenter_skip_whitespace(skip_whitespace);
            }
            None => {
                self.inner.reset_segmenter_skip_whitespace();
            }
        }
        self
    }

    /// Sets the break characters (see `Segmenter::break_characters`), with
    /// the same meaning as `segmenter.break_characters` in a YAML config:
    ///
    /// - a string makes each of its characters a break character: no
    ///   unknown word, nor, in decompose mode, any system-dictionary word,
    ///   crosses a boundary between a break character and another
    ///   character;
    /// - an empty string turns the rule off, which gives MeCab's
    ///   segmentation;
    /// - `None` removes the setting, so the default, `・`, applies.
    ///
    /// A value set here overrides a setting loaded from a configuration
    /// file.
    ///
    /// # Arguments
    ///
    /// * `break_characters` - The break characters, or `None` for the
    ///   default.
    ///
    /// # Returns
    ///
    /// The builder, for chaining.
    pub fn set_break_characters(&mut self, break_characters: Option<&str>) -> &mut Self {
        self.inner.set_segmenter_break_characters(break_characters);
        self
    }

    /// Sets the left-space penalty (Korean; see `Segmenter::space_penalty`)
    /// from a value with the same meaning as `segmenter.space_penalty` in a
    /// YAML config:
    ///
    /// - `null` restores the default: the rules the dictionary ships, if any
    ///   (ko-dic ships mecab-ko-dic's rules, so they apply unless turned off);
    /// - `false` turns the penalty off;
    /// - `true` requires the dictionary's rules (building fails if it ships
    ///   none);
    /// - an object such as `{"rules": [{"pos": ["JKS"], "cost": 6000}]}`
    ///   applies those rules instead.
    ///
    /// # Arguments
    ///
    /// * `value` - The setting, converted from the binding's native value.
    ///
    /// # Returns
    ///
    /// A mutable reference to `self`, for chaining, or an invalid-argument
    /// error when `value` is not one of the forms above.
    pub fn set_space_penalty(&mut self, value: &Value) -> CoreResult<&mut Self> {
        match SpacePenaltySetting::from_value(value)? {
            SpacePenaltySetting::Default => {
                self.inner.reset_segmenter_space_penalty();
            }
            SpacePenaltySetting::Off => {
                self.inner.set_segmenter_space_penalty(None);
            }
            SpacePenaltySetting::FromDictionary => {
                self.inner.set_segmenter_space_penalty_from_dictionary(true);
            }
            SpacePenaltySetting::Rules(config) => {
                self.inner.set_segmenter_space_penalty(Some(&config));
            }
        }
        Ok(self)
    }

    /// Appends a character filter identified by `kind` with JSON `args`.
    pub fn append_character_filter(&mut self, kind: &str, args: &Value) -> &mut Self {
        self.inner.append_character_filter(kind, args);
        self.character_filters.by_name += 1;
        self
    }

    /// Appends a character filter that is already made
    /// ([`CoreCharacterFilter::instance`](crate::CoreCharacterFilter::instance)).
    /// It runs where it was appended: after the filters appended before it,
    /// by name or as an object, and before the ones appended after it.
    ///
    /// # Arguments
    ///
    /// * `filter` - The character filter.
    ///
    /// # Returns
    ///
    /// The builder, for chaining.
    pub fn append_character_filter_instance(&mut self, filter: BoxCharacterFilter) -> &mut Self {
        self.character_filters.push(filter);
        self
    }

    /// Appends a token filter identified by `kind` with JSON `args`.
    pub fn append_token_filter(&mut self, kind: &str, args: &Value) -> &mut Self {
        self.inner.append_token_filter(kind, args);
        self.token_filters.by_name += 1;
        self
    }

    /// Appends a token filter that is already made
    /// ([`CoreTokenFilter::instance`](crate::CoreTokenFilter::instance), or
    /// one made in Rust that JSON arguments cannot describe). It runs where
    /// it was appended: after the filters appended before it, by name or as
    /// an object, and before the ones appended after it.
    ///
    /// # Arguments
    ///
    /// * `filter` - The token filter.
    ///
    /// # Returns
    ///
    /// The builder.
    pub fn append_token_filter_instance(&mut self, filter: BoxTokenFilter) -> &mut Self {
        self.token_filters.push(filter);
        self
    }

    /// Appends the token filter `japanese_dependency` with a model given
    /// as bytes, where a path cannot be read (a browser) or the model does
    /// not come from a file.
    ///
    /// # Arguments
    ///
    /// * `model` - The bytes of a model file of `lindera-dependency`.
    ///
    /// # Returns
    ///
    /// The builder, or an error for bytes that are not a model with a
    /// chunker and a parser.
    #[cfg(feature = "dependency")]
    pub fn append_dependency_filter(&mut self, model: Vec<u8>) -> CoreResult<&mut Self> {
        let filter = CoreTokenFilter::from_dependency_model(model)?;
        Ok(self.append_token_filter_instance(filter.instance()))
    }

    /// Builds a [`CoreTokenizer`] from the current configuration.
    ///
    /// # Returns
    ///
    /// The tokenizer, or an error when no dictionary is configured, a
    /// dictionary cannot be loaded, a setting or filter is invalid, or the
    /// user dictionary has a context ID outside the system dictionary's
    /// connection matrix.
    pub fn build(&self) -> CoreResult<CoreTokenizer> {
        self.build_with_dictionaries(None, None)
    }

    /// Builds a [`CoreTokenizer`] from the current configuration with
    /// already-loaded dictionaries in place of the configured ones. This is
    /// how a binding that takes a dictionary instance (one loaded from bytes,
    /// for example) applies every other setting of the builder to it.
    ///
    /// # Arguments
    ///
    /// * `dictionary` - The system dictionary to use instead of the one the
    ///   builder has; `None` takes that one.
    /// * `user_dictionary` - The user dictionary to use instead of the one
    ///   the builder has; `None` takes that one, if any.
    ///
    /// # Returns
    ///
    /// The tokenizer, or an error as [`Self::build`] reports it.
    pub fn build_with_dictionaries(
        &self,
        dictionary: Option<Dictionary>,
        user_dictionary: Option<UserDictionary>,
    ) -> CoreResult<CoreTokenizer> {
        let mut tokenizer = self.inner.build_with_dictionaries(
            dictionary.or_else(|| self.dictionary.clone()),
            user_dictionary.or_else(|| self.user_dictionary.clone()),
        )?;
        self.character_filters
            .insert_into(&mut tokenizer.character_filters, |filter| {
                filter.box_clone()
            });
        self.token_filters
            .insert_into(&mut tokenizer.token_filters, |filter| filter.box_clone());
        Ok(CoreTokenizer::from_tokenizer(tokenizer))
    }
}

/// Tokenizer that orchestrates tokenization on behalf of the bindings.
///
/// Internally holds a reusable [`AnalysisWorker`] behind a [`Mutex`], so
/// every call reuses the Viterbi lattice and scratch buffers instead of
/// reallocating them (bindings keep one long-lived `CoreTokenizer`
/// instance, which makes this the natural reuse point). `Mutex` — rather
/// than `RefCell` — keeps `CoreTokenizer: Send + Sync`, which the Python
/// (pyo3) and Node.js (napi) class wrappers require. All binding runtimes
/// call tokenize while effectively single-threaded (GIL / one JS thread /
/// request scope), so the lock is uncontended in practice.
///
/// Returns owned [`TokenView`]s so the bindings never handle borrowed
/// `lindera` tokens directly. The methods with `_with`
/// ([`Self::tokenize_with`] and the others) hand the borrowed tokens to a
/// function instead, which turns them into owned data of its own: the C API
/// and the JNI layer of Java pack them so, on the threads of a batch, without
/// a `String` for each field of a view.
///
/// The batch methods ([`Self::tokenize_batch`] and the others) run on an
/// [`AnalysisWorkerPool`] of their own, made from the worker's configuration
/// on the first batch call, so a tokenizer that never runs a batch holds no
/// more than its one worker. While a batch runs, the pool holds a copy of
/// the user dictionary for each of its workers.
pub struct CoreTokenizer {
    /// The reusable analysis session (lattice + normalization buffer +
    /// scratch), locked per call.
    worker: Mutex<AnalysisWorker>,
    /// The workers of the batch methods, made on the first batch call
    /// (`None` before it), locked per batch. The pool's lock is always taken
    /// before the worker's, and the worker's only to copy its configuration,
    /// so the two locks cannot wait for each other.
    batch_workers: Mutex<Option<AnalysisWorkerPool>>,
}

/// A clone tokenizes as the tokenizer it was made from, with a worker of its
/// own: the two can tokenize at the same time, which calls on one tokenizer
/// cannot (they take turns on its worker). It is how a binding whose callers
/// tokenize in parallel (threads of C, goroutines) gives each of them a
/// tokenizer.
///
/// The clone is made from the worker's configuration
/// ([`AnalysisWorker::to_tokenizer`]): the dictionary is shared (`Arc`), a
/// user dictionary is deep-copied, and the filters are cloned. None of the
/// buffers are copied, and neither are the workers of the batch methods: the
/// clone makes its own on its first batch.
impl Clone for CoreTokenizer {
    fn clone(&self) -> Self {
        Self::from_tokenizer(lock_worker(&self.worker).to_tokenizer())
    }
}

/// Locks the worker mutex, recovering from poisoning.
///
/// A panic in a previous call may have left the worker's internal buffers
/// in an inconsistent intermediate state, so recovery resets them (the
/// dictionary and filter configuration are unaffected). Capacity built up
/// so far is lost, which is acceptable on this exceptional path.
///
/// # Arguments
///
/// * `mutex` - The worker mutex to lock.
///
/// # Returns
///
/// A guard for the (possibly reset) worker.
fn lock_worker(mutex: &Mutex<AnalysisWorker>) -> MutexGuard<'_, AnalysisWorker> {
    match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => {
            let mut guard = poisoned.into_inner();
            guard.reset();
            guard
        }
    }
}

/// Locks the batch pool mutex, recovering from poisoning as [`lock_worker`]
/// does: a poisoned guard is taken back and the pool's workers are reset.
///
/// # Arguments
///
/// * `mutex` - The mutex that guards the pool.
///
/// # Returns
///
/// A guard for the (possibly reset) pool, `None` before the first batch.
fn lock_pool(
    mutex: &Mutex<Option<AnalysisWorkerPool>>,
) -> MutexGuard<'_, Option<AnalysisWorkerPool>> {
    match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => {
            let mut guard = poisoned.into_inner();
            if let Some(pool) = guard.as_mut() {
                pool.reset();
            }
            guard
        }
    }
}

/// The N-best results of one text, as [`CoreTokenizer::tokenize_nbest`]
/// returns them: the tokens and the cost of every result, best first.
pub type NbestViews = Vec<(Vec<TokenView>, i64)>;

/// Returns the number of threads a batch runs on when the caller gives
/// none: the parallelism the system reports, or 1 where it reports none
/// (wasm).
///
/// # Returns
///
/// The number of threads.
fn default_max_threads() -> NonZeroUsize {
    std::thread::available_parallelism().unwrap_or(NonZeroUsize::MIN)
}

/// Makes the tokens of one text into [`TokenView`]s.
///
/// The single-text and the batch methods all convert through this function
/// (and [`surface_views`] and [`nbest_views`]), which is not generic, so the
/// loop over the tokens is compiled once, in this crate. A batch method is
/// generic and compiled in the binding's crate: a conversion written in it
/// was a second copy of the loop, and the compiler stopped inlining
/// [`TokenView::from_token`] into the loop of the single-text methods.
///
/// The methods with `_with` are generic too, but they do not convert: the
/// function they are given does, in the crate that gives it (lindera-c and
/// lindera-java pack their results with plain functions, for the same
/// reason). So this function
/// is compiled as before, whoever calls them.
///
/// # Arguments
///
/// * `tokens` - The tokens of the text.
///
/// # Returns
///
/// The views, in the order of the tokens.
fn token_views(tokens: Vec<Token<'_>>) -> Vec<TokenView> {
    tokens.into_iter().map(TokenView::from_token).collect()
}

/// Makes the tokens of one text into [`SurfaceView`]s, as [`token_views`]
/// makes them into [`TokenView`]s.
///
/// # Arguments
///
/// * `tokens` - The tokens of the text.
///
/// # Returns
///
/// The views, in the order of the tokens.
fn surface_views(tokens: Vec<Token<'_>>) -> Vec<SurfaceView> {
    tokens.into_iter().map(SurfaceView::from_token).collect()
}

/// Makes the N-best results of one text into [`TokenView`]s, as
/// [`token_views`] does for one result.
///
/// # Arguments
///
/// * `results` - The `(tokens, cost)` pairs of the text.
///
/// # Returns
///
/// The `(views, cost)` pairs, in the order of the results.
fn nbest_views(results: Vec<(Vec<Token<'_>>, i64)>) -> NbestViews {
    results
        .into_iter()
        .map(|(tokens, cost)| (token_views(tokens), cost))
        .collect()
}

impl CoreTokenizer {
    /// Builds a tokenizer from segmenter parts.
    ///
    /// The user dictionary is checked against the dictionary's connection
    /// matrix ([`Segmenter::try_new`]), so a user dictionary written for
    /// another dictionary is an error here rather than a panic at
    /// tokenization.
    ///
    /// # Arguments
    ///
    /// * `mode` - The mode, with its penalty for decompose mode.
    /// * `dictionary` - The system dictionary.
    /// * `user_dictionary` - An optional user dictionary.
    ///
    /// # Returns
    ///
    /// The tokenizer, or an error for a user dictionary with a context ID
    /// outside the dictionary's connection matrix.
    pub fn from_segmenter(
        mode: Mode,
        dictionary: Dictionary,
        user_dictionary: Option<UserDictionary>,
    ) -> CoreResult<Self> {
        let segmenter = Segmenter::try_new(mode, dictionary, user_dictionary)?;
        Ok(Self::from_tokenizer(Tokenizer::new(segmenter)))
    }

    /// Like [`Self::from_segmenter`], with a left-space penalty setting
    /// applied to the segmenter. The bindings' `Tokenizer` constructors,
    /// which take a dictionary instance and no builder, use this to accept
    /// the setting [`CoreTokenizerBuilder::set_space_penalty`] takes.
    ///
    /// # Arguments
    ///
    /// * `mode` - The mode, with its penalty for decompose mode.
    /// * `dictionary` - The system dictionary.
    /// * `user_dictionary` - An optional user dictionary, checked against
    ///   the dictionary's connection matrix as in [`Self::from_segmenter`].
    /// * `space_penalty` - The setting, in the forms
    ///   [`CoreTokenizerBuilder::set_space_penalty`] accepts (`null` keeps the
    ///   dictionary's default rules).
    ///
    /// # Returns
    ///
    /// The tokenizer, or an error for an invalid setting, for `true` with a
    /// dictionary that ships no rules, for rules that cannot be applied to
    /// the dictionary, or for a user dictionary with a context ID outside the
    /// dictionary's connection matrix.
    pub fn from_segmenter_with_space_penalty(
        mode: Mode,
        dictionary: Dictionary,
        user_dictionary: Option<UserDictionary>,
        space_penalty: &Value,
    ) -> CoreResult<Self> {
        let setting = SpacePenaltySetting::from_value(space_penalty)?;
        let mut segmenter = Segmenter::try_new(mode, dictionary, user_dictionary)?;
        setting.apply(&mut segmenter)?;
        Ok(Self::from_tokenizer(Tokenizer::new(segmenter)))
    }

    /// Wraps an already-built lindera [`Tokenizer`], consuming it into the
    /// internal reusable worker (no user-dictionary copy).
    pub fn from_tokenizer(tokenizer: Tokenizer) -> Self {
        Self {
            worker: Mutex::new(tokenizer.into_worker()),
            batch_workers: Mutex::new(None),
        }
    }

    /// Tokenizes `text`, returning owned [`TokenView`]s.
    ///
    /// Reuses the internal worker's buffers across calls; output is
    /// identical to tokenizing with a fresh lattice.
    pub fn tokenize(&self, text: &str) -> CoreResult<Vec<TokenView>> {
        let mut worker = lock_worker(&self.worker);
        let tokens = worker.tokenize(text)?;
        Ok(token_views(tokens))
    }

    /// Tokenizes `text`, returning surface-only views ([`SurfaceView`])
    /// without materializing any morphological details.
    ///
    /// This is the fast path for wakati-style callers: it skips the
    /// per-token details loading and copying that
    /// [`CoreTokenizer::tokenize`] pays (one allocation per token instead
    /// of two, and no details read), while reusing the internal worker's buffers like the
    /// other methods. Token filters configured on the tokenizer still run
    /// (some may load details internally); the saving on this path is the
    /// FFI-side materialization.
    pub fn tokenize_surfaces(&self, text: &str) -> CoreResult<Vec<SurfaceView>> {
        let mut worker = lock_worker(&self.worker);
        let tokens = worker.tokenize(text)?;
        Ok(surface_views(tokens))
    }

    /// Tokenizes `text` and returns the N-best results as `(tokens, cost)` pairs.
    ///
    /// Reuses the internal worker's buffers across calls, like
    /// [`CoreTokenizer::tokenize`].
    pub fn tokenize_nbest(
        &self,
        text: &str,
        n: usize,
        unique: bool,
        cost_threshold: Option<i64>,
    ) -> CoreResult<Vec<(Vec<TokenView>, i64)>> {
        let mut worker = lock_worker(&self.worker);
        let results = worker.tokenize_nbest(text, n, unique, cost_threshold)?;
        Ok(nbest_views(results))
    }

    /// Tokenizes every text of `texts` as [`Self::tokenize`] does, on up to
    /// `max_threads` threads, and returns the tokens of each text in the
    /// order of `texts` (see [`AnalysisWorkerPool::tokenize_batch`]). The
    /// tokens are made into [`TokenView`]s on the threads too.
    ///
    /// # Arguments
    ///
    /// * `texts` - The texts, each tokenized as a call of its own.
    /// * `max_threads` - The most threads to run on, or `None` for the
    ///   parallelism the system reports.
    ///
    /// # Returns
    ///
    /// The tokens of each text, or the error of the first text in input
    /// order that fails.
    pub fn tokenize_batch<S: AsRef<str> + Sync>(
        &self,
        texts: &[S],
        max_threads: Option<NonZeroUsize>,
    ) -> CoreResult<Vec<Vec<TokenView>>> {
        let max_threads = max_threads.unwrap_or_else(default_max_threads);
        self.with_pool(|pool| pool.tokenize_batch(texts, max_threads, token_views))
    }

    /// Tokenizes every text of `texts` as [`Self::tokenize_surfaces`] does,
    /// on up to `max_threads` threads, as [`Self::tokenize_batch`] does.
    ///
    /// # Arguments
    ///
    /// * `texts` - The texts, each tokenized as a call of its own.
    /// * `max_threads` - The most threads to run on, or `None` for the
    ///   parallelism the system reports.
    ///
    /// # Returns
    ///
    /// The surface-only views of each text, or the error of the first text
    /// in input order that fails.
    pub fn tokenize_surfaces_batch<S: AsRef<str> + Sync>(
        &self,
        texts: &[S],
        max_threads: Option<NonZeroUsize>,
    ) -> CoreResult<Vec<Vec<SurfaceView>>> {
        let max_threads = max_threads.unwrap_or_else(default_max_threads);
        self.with_pool(|pool| pool.tokenize_batch(texts, max_threads, surface_views))
    }

    /// Tokenizes every text of `texts` as [`Self::tokenize_nbest`] does, on
    /// up to `max_threads` threads, as [`Self::tokenize_batch`] does.
    ///
    /// # Arguments
    ///
    /// * `texts` - The texts, each tokenized as a call of its own.
    /// * `n` - Maximum number of tokenizations per text.
    /// * `unique` - Deduplicate results with identical word boundaries.
    /// * `cost_threshold` - Discard results costing more than the best
    ///   result of their text + threshold.
    /// * `max_threads` - The most threads to run on, or `None` for the
    ///   parallelism the system reports.
    ///
    /// # Returns
    ///
    /// The `(tokens, cost)` pairs of each text, or the error of the first
    /// text in input order that fails.
    pub fn tokenize_nbest_batch<S: AsRef<str> + Sync>(
        &self,
        texts: &[S],
        n: usize,
        unique: bool,
        cost_threshold: Option<i64>,
        max_threads: Option<NonZeroUsize>,
    ) -> CoreResult<Vec<NbestViews>> {
        let max_threads = max_threads.unwrap_or_else(default_max_threads);
        self.with_pool(|pool| {
            pool.tokenize_nbest_batch(texts, n, unique, cost_threshold, max_threads, nbest_views)
        })
    }

    /// Tokenizes `text` as [`Self::tokenize`] does, and hands its tokens to
    /// `f`, which turns them into the result, in place of [`TokenView`]s.
    ///
    /// The tokens borrow from the tokenizer, so `f` returns owned data. A
    /// binding whose values do not need owned strings for each field (the C
    /// API, which copies every string of a result into one block) packs the
    /// tokens in `f` and so allocates and copies each string once.
    ///
    /// # Arguments
    ///
    /// * `text` - The text to tokenize.
    /// * `f` - Turns the tokens of the text into its result. It runs with
    ///   the worker of the tokenizer locked.
    ///
    /// # Returns
    ///
    /// What `f` returns.
    pub fn tokenize_with<R>(
        &self,
        text: &str,
        f: impl for<'t> FnOnce(Vec<Token<'t>>) -> R,
    ) -> CoreResult<R> {
        let mut worker = lock_worker(&self.worker);
        let tokens = worker.tokenize(text)?;
        Ok(f(tokens))
    }

    /// Tokenizes `text` as [`Self::tokenize_nbest`] does, and hands its
    /// N-best results to `f`, as [`Self::tokenize_with`] does.
    ///
    /// # Arguments
    ///
    /// * `text` - The text to tokenize.
    /// * `n` - Maximum number of tokenizations.
    /// * `unique` - Deduplicate results with identical word boundaries.
    /// * `cost_threshold` - Discard results costing more than the best
    ///   result + threshold.
    /// * `f` - Turns the `(tokens, cost)` pairs of the text, best first,
    ///   into its result. It runs with the worker of the tokenizer locked.
    ///
    /// # Returns
    ///
    /// What `f` returns.
    pub fn tokenize_nbest_with<R>(
        &self,
        text: &str,
        n: usize,
        unique: bool,
        cost_threshold: Option<i64>,
        f: impl for<'t> FnOnce(Vec<(Vec<Token<'t>>, i64)>) -> R,
    ) -> CoreResult<R> {
        let mut worker = lock_worker(&self.worker);
        let results = worker.tokenize_nbest(text, n, unique, cost_threshold)?;
        Ok(f(results))
    }

    /// Tokenizes every text of `texts` as [`Self::tokenize_batch`] does, and
    /// hands each text, as given, with its tokens to `f`, as
    /// [`Self::tokenize_with`] hands the tokens. `f` runs on the thread that
    /// tokenized the text, so the work of turning the tokens into results is
    /// shared by the threads too. The byte offsets of the tokens are offsets
    /// in the text handed with them (see
    /// [`AnalysisWorkerPool::tokenize_batch_with_text`]).
    ///
    /// # Arguments
    ///
    /// * `texts` - The texts, each tokenized as a call of its own.
    /// * `max_threads` - The most threads to run on, or `None` for the
    ///   parallelism the system reports.
    /// * `f` - Turns one text and its tokens into its result.
    ///
    /// # Returns
    ///
    /// The results of `f`, in the order of `texts`, or the error of the
    /// first text in input order that fails.
    pub fn tokenize_batch_with<S, F, R>(
        &self,
        texts: &[S],
        max_threads: Option<NonZeroUsize>,
        f: F,
    ) -> CoreResult<Vec<R>>
    where
        S: AsRef<str> + Sync,
        F: for<'t> Fn(&str, Vec<Token<'t>>) -> R + Sync,
        R: Send,
    {
        let max_threads = max_threads.unwrap_or_else(default_max_threads);
        self.with_pool(|pool| pool.tokenize_batch_with_text(texts, max_threads, f))
    }

    /// Tokenizes every text of `texts` as [`Self::tokenize_nbest_batch`]
    /// does, and hands each text with its N-best results to `f` on the
    /// thread that tokenized it, as [`Self::tokenize_batch_with`] does.
    ///
    /// # Arguments
    ///
    /// * `texts` - The texts, each tokenized as a call of its own.
    /// * `n` - Maximum number of tokenizations per text.
    /// * `unique` - Deduplicate results with identical word boundaries.
    /// * `cost_threshold` - Discard results costing more than the best
    ///   result of their text + threshold.
    /// * `max_threads` - The most threads to run on, or `None` for the
    ///   parallelism the system reports.
    /// * `f` - Turns one text and the `(tokens, cost)` pairs of its results
    ///   into its result.
    ///
    /// # Returns
    ///
    /// The results of `f`, in the order of `texts`, or the error of the
    /// first text in input order that fails.
    pub fn tokenize_nbest_batch_with<S, F, R>(
        &self,
        texts: &[S],
        n: usize,
        unique: bool,
        cost_threshold: Option<i64>,
        max_threads: Option<NonZeroUsize>,
        f: F,
    ) -> CoreResult<Vec<R>>
    where
        S: AsRef<str> + Sync,
        F: for<'t> Fn(&str, Vec<(Vec<Token<'t>>, i64)>) -> R + Sync,
        R: Send,
    {
        let max_threads = max_threads.unwrap_or_else(default_max_threads);
        self.with_pool(|pool| {
            pool.tokenize_nbest_batch_with_text(texts, n, unique, cost_threshold, max_threads, f)
        })
    }

    /// Runs `batch` on the batch workers, making them from the worker's
    /// configuration on the first call.
    ///
    /// # Arguments
    ///
    /// * `batch` - Runs the batch on the pool.
    ///
    /// # Returns
    ///
    /// What `batch` returns, with its error made a [`CoreError`].
    fn with_pool<R>(
        &self,
        batch: impl FnOnce(&mut AnalysisWorkerPool) -> lindera::LinderaResult<R>,
    ) -> CoreResult<R> {
        let mut pool = lock_pool(&self.batch_workers);
        let pool =
            pool.get_or_insert_with(|| lock_worker(&self.worker).to_tokenizer().into_worker_pool());
        Ok(batch(pool)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_new_succeeds() {
        assert!(CoreTokenizerBuilder::new().is_ok());
    }

    /// A configuration that is no object is the caller's mistake, and so is
    /// `null`, which is what a variable that was never set is in many
    /// languages (#1721).
    #[test]
    fn from_config_refuses_what_is_no_object() {
        for (config, message) in [
            (
                serde_json::json!(null),
                "the tokenizer configuration must be a mapping, got null",
            ),
            (
                serde_json::json!([]),
                "the tokenizer configuration must be a mapping, got a list",
            ),
            (
                serde_json::json!("lindera.yml"),
                "the tokenizer configuration must be a mapping, got a string",
            ),
            (
                serde_json::json!({ "segmenter": "normal" }),
                "`segmenter` of the tokenizer configuration must be a mapping, got a string",
            ),
        ] {
            let err = match CoreTokenizerBuilder::from_config(config.clone()) {
                Ok(_) => panic!("accepted {config}"),
                Err(err) => err,
            };
            assert_eq!(err.kind(), crate::error::ErrorKind::InvalidArgument);
            assert_eq!(err.message(), message, "{config}");
        }
        assert!(CoreTokenizerBuilder::from_config(serde_json::json!({})).is_ok());
    }

    #[test]
    fn infallible_setters_chain() {
        let mut builder = CoreTokenizerBuilder::new().expect("builder");
        builder
            .set_dictionary("embedded://ipadic")
            .set_keep_whitespace(true)
            .set_skip_whitespace(Some(false))
            .append_token_filter("japanese_compound_word", &Value::Object(Default::default()));
        // Reaching here means the borrow-returning setters compose.
    }

    #[test]
    fn set_space_penalty_accepts_the_config_forms() {
        let mut builder = CoreTokenizerBuilder::new().expect("builder");
        for value in [
            Value::Null,
            Value::Bool(true),
            Value::Bool(false),
            serde_json::json!({ "rules": [{ "pos": ["JKS"], "cost": 6000 }] }),
            serde_json::json!({ "rules": [] }),
        ] {
            assert!(
                builder.set_space_penalty(&value).is_ok(),
                "rejected {value}"
            );
        }
    }

    #[test]
    fn set_space_penalty_rejects_other_values() {
        let mut builder = CoreTokenizerBuilder::new().expect("builder");
        for value in [
            serde_json::json!(1),
            serde_json::json!("false"),
            serde_json::json!(["JKS"]),
            serde_json::json!({ "rules": "JKS" }),
            serde_json::json!({ "rules": [{ "pos": ["JKS"] }] }),
        ] {
            let err = match builder.set_space_penalty(&value) {
                Ok(_) => panic!("accepted {value}"),
                Err(err) => err,
            };
            assert_eq!(err.kind(), crate::error::ErrorKind::InvalidArgument);
        }
    }

    /// The pyo3 (Python) and napi (Node.js) class wrappers require the
    /// wrapped type to be `Send + Sync`; losing either auto-trait would be
    /// a de-facto breaking change for every binding. The `Mutex` (rather
    /// than `RefCell`) around the internal worker exists exactly to
    /// preserve this.
    #[test]
    fn core_tokenizer_is_send_and_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<CoreTokenizer>();
        assert_send_sync::<CoreTokenizerBuilder>();
    }

    #[cfg(feature = "embed-ipadic")]
    mod with_ipadic {
        use lindera::mode::Penalty;

        use super::super::*;

        fn ipadic_tokenizer() -> CoreTokenizer {
            let dictionary = match lindera::dictionary::load_dictionary("embedded://ipadic") {
                Ok(dictionary) => dictionary,
                Err(err) => panic!("failed to load embedded IPADIC: {err}"),
            };
            match CoreTokenizer::from_segmenter(Mode::Normal, dictionary, None) {
                Ok(tokenizer) => tokenizer,
                Err(err) => panic!("failed to build CoreTokenizer: {err}"),
            }
        }

        /// A token that a filter merges from several keeps the number of
        /// positions it spans: `japanese_compound_word` merges the four
        /// numerals of 百三十四 into one token, at the position of the first.
        #[test]
        fn a_merged_token_spans_the_positions_it_was_made_of() {
            let mut builder = CoreTokenizerBuilder::new().unwrap();
            builder.set_dictionary("embedded://ipadic");
            builder.append_token_filter(
                "japanese_compound_word",
                &serde_json::json!({"tags": ["名詞,数"], "new_tag": "名詞,数"}),
            );
            let tokens = builder.build().unwrap().tokenize("百三十四円").unwrap();
            let spans: Vec<(&str, usize, usize)> = tokens
                .iter()
                .map(|token| (token.surface(), token.position, token.position_length))
                .collect();
            assert_eq!(spans, vec![("百三十四", 0, 4), ("円", 4, 1)]);
        }

        /// Repeated calls through the internal reused worker must keep
        /// producing identical output (lattice-reuse regression gate).
        #[test]
        fn tokenize_repeated_calls_are_stable() {
            let tokenizer = ipadic_tokenizer();
            let first = match tokenizer.tokenize("すもももももももものうち") {
                Ok(tokens) => tokens,
                Err(err) => panic!("tokenize failed: {err}"),
            };
            assert!(!first.is_empty());
            for _ in 0..100 {
                let again = match tokenizer.tokenize("すもももももももものうち") {
                    Ok(tokens) => tokens,
                    Err(err) => panic!("tokenize failed: {err}"),
                };
                assert_eq!(first.len(), again.len());
                for (a, b) in first.iter().zip(again.iter()) {
                    assert_eq!(a.surface(), b.surface());
                    assert_eq!(a.byte_start, b.byte_start);
                    assert_eq!(a.byte_end, b.byte_end);
                    assert!(a.details().eq(b.details()));
                }
            }
        }

        /// N-best calls reuse the same worker and must stay stable too.
        #[test]
        fn tokenize_nbest_repeated_calls_are_stable() {
            let tokenizer = ipadic_tokenizer();
            let first = match tokenizer.tokenize_nbest("すもももももももものうち", 3, false, None)
            {
                Ok(results) => results,
                Err(err) => panic!("tokenize_nbest failed: {err}"),
            };
            assert!(!first.is_empty());
            for _ in 0..10 {
                let again =
                    match tokenizer.tokenize_nbest("すもももももももものうち", 3, false, None)
                    {
                        Ok(results) => results,
                        Err(err) => panic!("tokenize_nbest failed: {err}"),
                    };
                assert_eq!(first.len(), again.len());
                for ((a_tokens, a_cost), (b_tokens, b_cost)) in first.iter().zip(again.iter()) {
                    assert_eq!(a_cost, b_cost);
                    assert_eq!(a_tokens.len(), b_tokens.len());
                }
            }
        }

        /// An empty input gets one N-best result without tokens (#1147),
        /// which every binding's N-best method returns.
        #[test]
        fn tokenize_nbest_empty_input_gives_one_result() {
            let tokenizer = ipadic_tokenizer();
            let results = match tokenizer.tokenize_nbest("", 3, false, None) {
                Ok(results) => results,
                Err(err) => panic!("tokenize_nbest failed: {err}"),
            };
            assert_eq!(results.len(), 1);
            assert!(results[0].0.is_empty());
        }

        /// The surface-only fast path must yield exactly the surfaces and
        /// byte offsets of the full tokenize path, for repeated calls.
        #[test]
        fn tokenize_surfaces_matches_tokenize() {
            let tokenizer = ipadic_tokenizer();
            let texts = [
                "すもももももももものうち",
                "関西国際空港限定トートバッグ",
                "",
            ];
            for _ in 0..3 {
                for text in texts {
                    let full = match tokenizer.tokenize(text) {
                        Ok(tokens) => tokens,
                        Err(err) => panic!("tokenize failed: {err}"),
                    };
                    let surfaces = match tokenizer.tokenize_surfaces(text) {
                        Ok(views) => views,
                        Err(err) => panic!("tokenize_surfaces failed: {err}"),
                    };
                    assert_eq!(full.len(), surfaces.len(), "count for {text:?}");
                    for (a, b) in full.iter().zip(surfaces.iter()) {
                        assert_eq!(a.surface(), b.surface);
                        assert_eq!(a.byte_start, b.byte_start);
                        assert_eq!(a.byte_end, b.byte_end);
                    }
                }
            }
        }

        /// A panic while the worker lock is held must not wedge the
        /// tokenizer: the next call recovers from the poisoned mutex with a
        /// reset worker and produces correct output.
        #[test]
        fn tokenize_recovers_from_poisoned_lock() {
            use std::sync::Arc;

            let tokenizer = Arc::new(ipadic_tokenizer());
            let expected = match tokenizer.tokenize("すもももももももものうち") {
                Ok(tokens) => tokens,
                Err(err) => panic!("tokenize failed: {err}"),
            };

            // Poison the mutex by panicking while holding the guard.
            let poisoner = Arc::clone(&tokenizer);
            let result = std::thread::spawn(move || {
                let _guard = lock_worker(&poisoner.worker);
                panic!("intentional panic to poison the worker lock");
            })
            .join();
            assert!(result.is_err(), "poisoning thread must have panicked");
            assert!(tokenizer.worker.is_poisoned(), "lock must be poisoned");

            // The next call must recover and produce identical output.
            let after = match tokenizer.tokenize("すもももももももものうち") {
                Ok(tokens) => tokens,
                Err(err) => panic!("tokenize after poison failed: {err}"),
            };
            assert_eq!(expected.len(), after.len());
            for (a, b) in expected.iter().zip(after.iter()) {
                assert_eq!(a.surface(), b.surface());
            }
        }

        /// Every field of a token view.
        type ViewFields = (String, usize, usize, usize, u32, bool, Vec<String>);

        /// The fields of `views`.
        fn view_fields(views: &[TokenView]) -> Vec<ViewFields> {
            views
                .iter()
                .map(|view| {
                    (
                        view.surface().to_string(),
                        view.byte_start,
                        view.byte_end,
                        view.position,
                        view.word_id,
                        view.is_unknown,
                        view.details().map(str::to_string).collect(),
                    )
                })
                .collect()
        }

        /// The lines of `resources/bocchan.txt` and an empty text: enough
        /// input for a batch on several threads.
        fn bocchan_lines() -> Vec<String> {
            let path =
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../resources/bocchan.txt");
            let text = match std::fs::read_to_string(&path) {
                Ok(text) => text,
                Err(err) => panic!("failed to read {}: {err}", path.display()),
            };
            let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
            lines.push(String::new());
            lines
        }

        /// The thread counts the batch tests run with.
        fn thread_counts() -> [Option<NonZeroUsize>; 4] {
            [
                None,
                NonZeroUsize::new(1),
                NonZeroUsize::new(2),
                NonZeroUsize::new(8),
            ]
        }

        /// The fields of the tokens of every text, from one `tokenize` call
        /// each.
        fn one_by_one(tokenizer: &CoreTokenizer, texts: &[String]) -> Vec<Vec<ViewFields>> {
            texts
                .iter()
                .map(|text| match tokenizer.tokenize(text) {
                    Ok(views) => view_fields(&views),
                    Err(err) => panic!("tokenize failed: {err}"),
                })
                .collect()
        }

        /// A batch gives every text the tokens of a `tokenize` call, in the
        /// order of the texts, on every number of threads.
        #[test]
        fn tokenize_batch_matches_tokenize() {
            let tokenizer = ipadic_tokenizer();
            let texts = bocchan_lines();
            let expected = one_by_one(&tokenizer, &texts);
            for max_threads in thread_counts() {
                let actual = match tokenizer.tokenize_batch(&texts, max_threads) {
                    Ok(batch) => batch,
                    Err(err) => panic!("tokenize_batch failed: {err}"),
                };
                let actual: Vec<Vec<ViewFields>> =
                    actual.iter().map(|views| view_fields(views)).collect();
                assert!(actual == expected, "the batch on {max_threads:?} differs");
            }
        }

        /// The methods that hand the tokens to a function give it the
        /// tokens the methods of views give, for one text and in a batch on
        /// every number of threads, with the N-best settings passed through.
        #[test]
        fn the_with_methods_hand_over_the_tokens_of_the_view_methods() {
            let tokenizer = ipadic_tokenizer();
            let texts = bocchan_lines();
            let expected = one_by_one(&tokenizer, &texts);
            let fields_of = |batch: Vec<Vec<TokenView>>| {
                batch
                    .iter()
                    .map(|views| view_fields(views))
                    .collect::<Vec<_>>()
            };
            let nbest_fields_of = |batch: Vec<NbestViews>| {
                batch
                    .iter()
                    .map(|results| {
                        results
                            .iter()
                            .map(|(views, cost)| (view_fields(views), *cost))
                            .collect::<Vec<_>>()
                    })
                    .collect::<Vec<_>>()
            };
            let some: Vec<String> = texts.iter().take(60).cloned().collect();
            let expected_nbest = nbest_fields_of(
                some.iter()
                    .map(
                        |text| match tokenizer.tokenize_nbest(text, 3, true, Some(5000)) {
                            Ok(results) => results,
                            Err(err) => panic!("tokenize_nbest failed: {err}"),
                        },
                    )
                    .collect(),
            );

            for (text, expected) in texts.iter().zip(&expected).take(20) {
                let views = match tokenizer.tokenize_with(text, token_views) {
                    Ok(views) => views,
                    Err(err) => panic!("tokenize_with failed: {err}"),
                };
                assert!(&view_fields(&views) == expected, "{text}");
            }
            for (text, expected) in some.iter().zip(&expected_nbest).take(20) {
                let results =
                    match tokenizer.tokenize_nbest_with(text, 3, true, Some(5000), nbest_views) {
                        Ok(results) => results,
                        Err(err) => panic!("tokenize_nbest_with failed: {err}"),
                    };
                assert!(&nbest_fields_of(vec![results])[0] == expected, "{text}");
            }
            for max_threads in thread_counts() {
                let batch =
                    match tokenizer.tokenize_batch_with(&texts, max_threads, |text, tokens| {
                        (text.to_string(), token_views(tokens))
                    }) {
                        Ok(batch) => batch,
                        Err(err) => panic!("tokenize_batch_with failed: {err}"),
                    };
                let (handed, views): (Vec<String>, Vec<Vec<TokenView>>) = batch.into_iter().unzip();
                assert!(
                    handed == texts,
                    "the batch on {max_threads:?} handed other texts"
                );
                assert!(
                    fields_of(views) == expected,
                    "the batch on {max_threads:?} differs"
                );
                let batch = match tokenizer.tokenize_nbest_batch_with(
                    &some,
                    3,
                    true,
                    Some(5000),
                    max_threads,
                    |text, results| (text.to_string(), nbest_views(results)),
                ) {
                    Ok(batch) => batch,
                    Err(err) => panic!("tokenize_nbest_batch_with failed: {err}"),
                };
                let (handed, results): (Vec<String>, Vec<NbestViews>) = batch.into_iter().unzip();
                assert!(
                    handed == some,
                    "the N-best batch on {max_threads:?} handed other texts"
                );
                assert!(
                    nbest_fields_of(results) == expected_nbest,
                    "the N-best batch on {max_threads:?} differs"
                );
            }
        }

        /// The surface batch and the N-best batch give the results of their
        /// single calls.
        #[test]
        fn tokenize_surfaces_batch_and_nbest_batch_match_single_calls() {
            let tokenizer = ipadic_tokenizer();
            let texts = bocchan_lines();
            let surfaces_of = |views: &[SurfaceView]| {
                views
                    .iter()
                    .map(|view| (view.surface.clone(), view.byte_start, view.byte_end))
                    .collect::<Vec<_>>()
            };
            let expected: Vec<_> = texts
                .iter()
                .map(|text| match tokenizer.tokenize_surfaces(text) {
                    Ok(views) => surfaces_of(&views),
                    Err(err) => panic!("tokenize_surfaces failed: {err}"),
                })
                .collect();
            let some: Vec<String> = texts.iter().take(60).cloned().collect();
            let expected_nbest: Vec<_> = some
                .iter()
                .map(
                    |text| match tokenizer.tokenize_nbest(text, 3, true, Some(5000)) {
                        Ok(results) => results
                            .iter()
                            .map(|(views, cost)| (view_fields(views), *cost))
                            .collect::<Vec<_>>(),
                        Err(err) => panic!("tokenize_nbest failed: {err}"),
                    },
                )
                .collect();
            for max_threads in thread_counts() {
                let actual = match tokenizer.tokenize_surfaces_batch(&texts, max_threads) {
                    Ok(batch) => batch
                        .iter()
                        .map(|views| surfaces_of(views))
                        .collect::<Vec<_>>(),
                    Err(err) => panic!("tokenize_surfaces_batch failed: {err}"),
                };
                assert!(actual == expected, "the surfaces on {max_threads:?} differ");
                let actual_nbest =
                    match tokenizer.tokenize_nbest_batch(&some, 3, true, Some(5000), max_threads) {
                        Ok(batch) => batch
                            .iter()
                            .map(|results| {
                                results
                                    .iter()
                                    .map(|(views, cost)| (view_fields(views), *cost))
                                    .collect::<Vec<_>>()
                            })
                            .collect::<Vec<_>>(),
                        Err(err) => panic!("tokenize_nbest_batch failed: {err}"),
                    };
                assert!(
                    actual_nbest == expected_nbest,
                    "the N-best results on {max_threads:?} differ"
                );
            }
        }

        /// A tokenizer with a mode, a user dictionary, a character filter and
        /// a token filter, and texts each of these settings shows in.
        fn configured() -> (CoreTokenizer, Vec<String>) {
            let csv = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../resources/user_dict/ipadic_simple_userdic.csv");
            let mut builder = CoreTokenizerBuilder::new().expect("builder");
            builder
                .set_dictionary("embedded://ipadic")
                .set_mode(&Mode::Decompose(Penalty::default()))
                .set_user_dictionary(csv.to_str().expect("UTF-8 path"))
                .append_character_filter(
                    "mapping",
                    &serde_json::json!({ "mapping": { "リンデラ": "Lindera" } }),
                )
                .append_token_filter("lowercase", &serde_json::json!({}));
            let tokenizer = builder.build().expect("tokenizer");
            let samples = [
                // The user dictionary has 東京スカイツリー.
                "東京スカイツリーの最寄り駅はとうきょうスカイツリー駅です",
                // Decompose splits a long compound.
                "関西国際空港限定トートバッグ",
                // The mapping and lowercase filters.
                "リンデラ TOKYO",
            ];
            let samples: Vec<String> = samples.iter().map(|text| text.to_string()).collect();
            (tokenizer, samples)
        }

        /// The workers of a batch tokenize with the builder's configuration:
        /// its mode, filters and user dictionary.
        #[test]
        fn tokenize_batch_uses_the_tokenizer_configuration() {
            let (tokenizer, samples) = configured();

            // Each setting shows in the fixture: a tokenizer without them
            // tokenizes every sample differently.
            let plain = ipadic_tokenizer();
            let configured = one_by_one(&tokenizer, &samples);
            let unconfigured = one_by_one(&plain, &samples);
            for (index, text) in samples.iter().enumerate() {
                assert!(
                    configured[index] != unconfigured[index],
                    "fixture assumption: the configuration changes {text:?}"
                );
            }

            // Enough input for every one of 4 threads to take some.
            let texts: Vec<String> = samples.iter().cycle().take(3000).cloned().collect();
            let expected = one_by_one(&tokenizer, &texts);
            let actual = match tokenizer.tokenize_batch(&texts, NonZeroUsize::new(4)) {
                Ok(batch) => batch
                    .iter()
                    .map(|views| view_fields(views))
                    .collect::<Vec<_>>(),
                Err(err) => panic!("tokenize_batch failed: {err}"),
            };
            assert!(actual == expected, "the batch ignores the configuration");
        }

        /// A clone has the configuration of the tokenizer it was made from
        /// (the mode, the user dictionary and the filters), in every form of
        /// tokenizing, and does not need that tokenizer afterwards.
        #[test]
        fn a_clone_tokenizes_as_the_tokenizer_it_was_made_from() {
            let (tokenizer, samples) = configured();
            let expected = one_by_one(&tokenizer, &samples);
            let plain = one_by_one(&ipadic_tokenizer(), &samples);
            for (index, text) in samples.iter().enumerate() {
                assert!(
                    expected[index] != plain[index],
                    "fixture assumption: the configuration changes {text:?}"
                );
            }
            let expected_nbest = match tokenizer.tokenize_nbest(&samples[1], 3, false, None) {
                Ok(nbest) => nbest
                    .iter()
                    .map(|(views, cost)| (view_fields(views), *cost))
                    .collect::<Vec<_>>(),
                Err(err) => panic!("tokenize_nbest failed: {err}"),
            };

            let clone = tokenizer.clone();
            drop(tokenizer);

            assert!(
                one_by_one(&clone, &samples) == expected,
                "the clone ignores the configuration"
            );
            let nbest = match clone.tokenize_nbest(&samples[1], 3, false, None) {
                Ok(nbest) => nbest
                    .iter()
                    .map(|(views, cost)| (view_fields(views), *cost))
                    .collect::<Vec<_>>(),
                Err(err) => panic!("tokenize_nbest failed: {err}"),
            };
            assert!(nbest == expected_nbest, "the N-best results differ");
            let batch = match clone.tokenize_batch(&samples, NonZeroUsize::new(2)) {
                Ok(batch) => batch
                    .iter()
                    .map(|views| view_fields(views))
                    .collect::<Vec<_>>(),
                Err(err) => panic!("tokenize_batch failed: {err}"),
            };
            assert!(batch == expected, "the batch of the clone differs");
        }

        /// A clone has a worker of its own: it tokenizes while the worker of
        /// the tokenizer it was made from is locked, as it is during a call.
        #[test]
        fn a_clone_does_not_wait_for_the_tokenizer_it_was_made_from() {
            use std::sync::mpsc;
            use std::time::Duration;

            let tokenizer = ipadic_tokenizer();
            let clone = tokenizer.clone();
            let expected = match tokenizer.tokenize("すもももももももものうち") {
                Ok(tokens) => view_fields(&tokens),
                Err(err) => panic!("tokenize failed: {err}"),
            };

            let guard = lock_worker(&tokenizer.worker);
            let (sender, receiver) = mpsc::channel();
            let thread = std::thread::spawn(move || {
                let tokens = clone.tokenize("すもももももももものうち");
                // The receiver is gone when the test gave up waiting.
                let _ = sender.send(tokens.map(|tokens| view_fields(&tokens)));
            });
            let given = receiver.recv_timeout(Duration::from_secs(60));
            drop(guard);
            if thread.join().is_err() {
                panic!("the thread of the clone panicked");
            }
            match given {
                Ok(Ok(given)) => assert!(given == expected, "the tokens of the clone differ"),
                Ok(Err(err)) => panic!("tokenize failed: {err}"),
                Err(_) => panic!("the clone waited for the worker of the other tokenizer"),
            }
        }

        /// An empty batch returns no result.
        #[test]
        fn tokenize_batch_takes_an_empty_list() {
            let tokenizer = ipadic_tokenizer();
            let none: [&str; 0] = [];
            match tokenizer.tokenize_batch(&none, None) {
                Ok(batch) => assert!(batch.is_empty()),
                Err(err) => panic!("tokenize_batch failed: {err}"),
            }
        }

        /// A panic while the pool's lock is held must not wedge the batch
        /// methods: the next batch recovers from the poisoned mutex.
        #[test]
        fn tokenize_batch_recovers_from_poisoned_pool_lock() {
            use std::sync::Arc;

            let tokenizer = Arc::new(ipadic_tokenizer());
            let texts = bocchan_lines();
            let expected = one_by_one(&tokenizer, &texts);
            // The first batch makes the pool.
            if let Err(err) = tokenizer.tokenize_batch(&texts, NonZeroUsize::new(2)) {
                panic!("tokenize_batch failed: {err}");
            }

            let poisoner = Arc::clone(&tokenizer);
            let result = std::thread::spawn(move || {
                let _guard = lock_pool(&poisoner.batch_workers);
                panic!("intentional panic to poison the pool lock");
            })
            .join();
            assert!(result.is_err(), "poisoning thread must have panicked");
            assert!(
                tokenizer.batch_workers.is_poisoned(),
                "lock must be poisoned"
            );

            let actual = match tokenizer.tokenize_batch(&texts, NonZeroUsize::new(2)) {
                Ok(batch) => batch
                    .iter()
                    .map(|views| view_fields(views))
                    .collect::<Vec<_>>(),
                Err(err) => panic!("tokenize_batch after poison failed: {err}"),
            };
            assert!(actual == expected, "the batch after the poison differs");
        }

        /// IPADIC ships no left-space penalty rules: requiring them (`true`)
        /// makes the build fail, while the default and `false` build fine.
        #[test]
        fn space_penalty_true_fails_on_a_dictionary_without_rules() {
            for (value, should_build) in [
                (Value::Null, true),
                (Value::Bool(false), true),
                (Value::Bool(true), false),
            ] {
                let mut builder = CoreTokenizerBuilder::new().expect("builder");
                builder
                    .set_dictionary("embedded://ipadic")
                    .set_space_penalty(&value)
                    .expect("valid value");
                assert_eq!(builder.build().is_ok(), should_build, "value {value}");
            }
        }

        /// The constructor path (a dictionary instance) behaves like the
        /// builder path.
        #[test]
        fn from_segmenter_with_space_penalty_on_ipadic() {
            for (value, should_build) in [
                (Value::Null, true),
                (Value::Bool(false), true),
                (Value::Bool(true), false),
                (
                    serde_json::json!({ "rules": [{ "pos": ["助詞"], "cost": 1000 }] }),
                    true,
                ),
            ] {
                let dictionary = match lindera::dictionary::load_dictionary("embedded://ipadic") {
                    Ok(dictionary) => dictionary,
                    Err(err) => panic!("failed to load embedded IPADIC: {err}"),
                };
                let result = CoreTokenizer::from_segmenter_with_space_penalty(
                    Mode::Normal,
                    dictionary,
                    None,
                    &value,
                );
                assert_eq!(result.is_ok(), should_build, "value {value}");
            }
        }

        /// Loads the embedded IPADIC.
        fn ipadic() -> Dictionary {
            match lindera::dictionary::load_dictionary("embedded://ipadic") {
                Ok(dictionary) => dictionary,
                Err(err) => panic!("failed to load embedded IPADIC: {err}"),
            }
        }

        /// Builds `builder` with the given dictionaries and returns the
        /// surfaces of `text`.
        fn surfaces(
            builder: &CoreTokenizerBuilder,
            dictionary: Option<Dictionary>,
            user_dictionary: Option<UserDictionary>,
            text: &str,
        ) -> Vec<String> {
            let tokenizer = match builder.build_with_dictionaries(dictionary, user_dictionary) {
                Ok(tokenizer) => tokenizer,
                Err(err) => panic!("build failed: {err}"),
            };
            match tokenizer.tokenize_surfaces(text) {
                Ok(views) => views.into_iter().map(|view| view.surface).collect(),
                Err(err) => panic!("tokenize_surfaces failed: {err}"),
            }
        }

        /// The penalty of a decompose mode reaches the segmenter, through the
        /// builder and through the constructor path (#1215, #1218): without
        /// length penalties, `関西国際空港` stays whole.
        #[test]
        fn decompose_penalty_reaches_the_segmenter() {
            let text = "関西国際空港限定トートバッグ";
            let no_length_penalty = Penalty {
                kanji_penalty_length_penalty: 0,
                other_penalty_length_penalty: 0,
                ..Penalty::default()
            };
            // The output of this penalty differs from both normal mode's and
            // the default penalty's, so a decompose mode that loses its
            // penalty, or is read as normal mode, fails here.
            let short_katakana_threshold = Penalty {
                other_penalty_length_threshold: 4,
                other_penalty_length_penalty: 3000,
                ..Penalty::default()
            };
            for (mode, expected) in [
                (Mode::Normal, vec!["関西国際空港", "限定", "トートバッグ"]),
                (
                    Mode::Decompose(Penalty::default()),
                    vec!["関西", "国際", "空港", "限定", "トートバッグ"],
                ),
                (
                    Mode::Decompose(no_length_penalty),
                    vec!["関西国際空港", "限定", "トートバッグ"],
                ),
                (
                    Mode::Decompose(short_katakana_threshold),
                    vec!["関西", "国際", "空港", "限定", "トー", "トバッグ"],
                ),
            ] {
                let mut builder = CoreTokenizerBuilder::new().expect("builder");
                builder.set_dictionary("embedded://ipadic").set_mode(&mode);
                assert_eq!(surfaces(&builder, None, None, text), expected, "builder");

                let tokenizer = match CoreTokenizer::from_segmenter_with_space_penalty(
                    mode,
                    ipadic(),
                    None,
                    &Value::Null,
                ) {
                    Ok(tokenizer) => tokenizer,
                    Err(err) => panic!("build failed: {err}"),
                };
                let from_constructor: Vec<String> = match tokenizer.tokenize_surfaces(text) {
                    Ok(views) => views.into_iter().map(|view| view.surface).collect(),
                    Err(err) => panic!("tokenize_surfaces failed: {err}"),
                };
                assert_eq!(from_constructor, expected, "constructor");
            }
        }

        /// A dictionary instance takes every other setting of the builder,
        /// the filters included, as a dictionary set by URI does (#1138).
        #[test]
        fn build_with_dictionaries_applies_the_builder_settings() {
            let mut builder = CoreTokenizerBuilder::new().expect("builder");
            builder
                .set_mode(&Mode::Normal)
                .set_keep_whitespace(true)
                .append_character_filter(
                    "unicode_normalize",
                    &serde_json::json!({ "kind": "nfkc" }),
                )
                .append_token_filter("lowercase", &serde_json::json!({}));
            let text = "Ｌｉｎｄｅｒａ 東京";
            let from_instance = surfaces(&builder, Some(ipadic()), None, text);

            builder.set_dictionary("embedded://ipadic");
            let by_uri = surfaces(&builder, None, None, text);
            assert_eq!(by_uri, ["lindera", " ", "東京"]);
            assert_eq!(from_instance, by_uri);
        }

        /// A user dictionary instance applies to a dictionary set by URI
        /// (#1138).
        #[test]
        fn build_with_dictionaries_adds_a_user_dictionary_to_the_uri_dictionary() {
            let mut builder = CoreTokenizerBuilder::new().expect("builder");
            builder.set_dictionary("embedded://ipadic");
            let baseline = surfaces(&builder, None, None, "東京スカイツリー");
            assert!(baseline.len() > 1, "fixture assumption: {baseline:?}");

            assert_eq!(
                surfaces(
                    &builder,
                    None,
                    Some(simple_user_dictionary()),
                    "東京スカイツリー"
                ),
                ["東京スカイツリー"]
            );
        }

        /// Loads the user dictionary of the tests, which has
        /// `東京スカイツリー`.
        fn simple_user_dictionary() -> UserDictionary {
            let csv = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../resources/user_dict/ipadic_simple_userdic.csv");
            match lindera::dictionary::load_user_dictionary(
                csv.to_str().expect("UTF-8 path"),
                &ipadic().metadata,
            ) {
                Ok(user_dictionary) => user_dictionary,
                Err(err) => panic!("failed to load the user dictionary: {err}"),
            }
        }

        /// A builder keeps loaded dictionaries for every tokenizer it makes,
        /// with its other settings, and the dictionary set last counts,
        /// whether it is loaded or named (#1699).
        #[test]
        fn the_dictionary_set_last_counts() {
            const TEXT: &str = "東京スカイツリー";
            const MISSING: &str = "/no/such/dictionary";
            let mut builder = CoreTokenizerBuilder::new().expect("builder");
            builder
                .set_dictionary(MISSING)
                .set_dictionary_instance(ipadic());
            let baseline = surfaces(&builder, None, None, TEXT);
            assert!(baseline.len() > 1, "fixture assumption: {baseline:?}");

            builder
                .set_user_dictionary(MISSING)
                .set_user_dictionary_instance(simple_user_dictionary());
            for _ in 0..2 {
                assert_eq!(surfaces(&builder, None, None, TEXT), [TEXT]);
            }
            builder.append_token_filter("length", &serde_json::json!({"max": 1}));
            assert!(surfaces(&builder, None, None, TEXT).is_empty());

            // A name after a loaded one is read again.
            builder.set_user_dictionary(MISSING);
            assert!(builder.build().is_err());
            builder.set_user_dictionary_instance(simple_user_dictionary());
            assert!(builder.build().is_ok());
            builder.set_dictionary(MISSING);
            assert!(builder.build().is_err());
            builder.set_dictionary("embedded://ipadic");
            assert!(builder.build().is_ok());
        }

        /// Character filters appended as objects run where they were
        /// appended, after the ones of a configuration file (#1699).
        #[test]
        fn a_character_filter_as_an_object_runs_where_it_was_appended() {
            let directory = tempfile::tempdir().expect("directory");
            let config = directory.path().join("lindera.yml");
            std::fs::write(
                &config,
                "segmenter:\n  mode: \"normal\"\n  dictionary: \"embedded://ipadic\"\n\
                 character_filters:\n  - kind: \"mapping\"\n    args:\n      mapping:\n        \
                 a: \"b\"\n",
            )
            .expect("configuration file");
            let mapping = |from: &str, to: &str| {
                let mut mapping = serde_json::Map::new();
                mapping.insert(from.to_string(), serde_json::json!(to));
                serde_json::json!({ "mapping": mapping })
            };
            let object = |from: &str, to: &str| match crate::CoreCharacterFilter::new(
                "mapping",
                &mapping(from, to),
            ) {
                Ok(filter) => filter.instance(),
                Err(err) => panic!("failed to make the filter: {err}"),
            };
            // Each filter takes what the one before it gave.
            let mut builder = CoreTokenizerBuilder::from_file(&config).expect("builder");
            builder
                .append_character_filter_instance(object("b", "c"))
                .append_character_filter_instance(object("c", "d"))
                .append_character_filter("mapping", &mapping("d", "e"))
                .append_character_filter_instance(object("e", "f"))
                .append_character_filter("mapping", &mapping("f", "g"))
                .append_character_filter_instance(object("g", "h"));
            assert_eq!(surfaces(&builder, None, None, "a"), ["h"]);

            // A list without a value is an empty one, and takes both kinds.
            std::fs::write(
                &config,
                "segmenter:\n  mode: \"normal\"\n  dictionary: \"embedded://ipadic\"\n\
                 character_filters:\ntoken_filters:\n",
            )
            .expect("configuration file");
            let mut builder = CoreTokenizerBuilder::from_file(&config).expect("builder");
            let uppercase = match crate::CoreTokenFilter::new("uppercase", &Value::Null) {
                Ok(filter) => filter.instance(),
                Err(err) => panic!("failed to make the filter: {err}"),
            };
            builder
                .append_character_filter("mapping", &mapping("a", "b"))
                .append_character_filter_instance(object("b", "c"))
                .append_token_filter("lowercase", &serde_json::json!({}))
                .append_token_filter_instance(uppercase);
            assert_eq!(surfaces(&builder, None, None, "a"), ["C"]);
        }

        /// Builds a user dictionary whose entry has context IDs 60000, far
        /// outside IPADIC's 1316 x 1316 connection matrix.
        fn out_of_range_user_dictionary() -> UserDictionary {
            let csv = "東京スカイツリー,60000,60000,-1000,名詞,固有名詞,一般,*,*,*,\
                       東京スカイツリー,トウキョウスカイツリー,トウキョウスカイツリー\n";
            match lindera::dictionary::DictionaryBuilder::new((*ipadic().metadata).clone())
                .build_user_dict_from_reader(csv.as_bytes())
            {
                Ok(user_dictionary) => user_dictionary,
                Err(err) => panic!("failed to build the user dictionary: {err}"),
            }
        }

        /// The `Tokenizer` constructors of the bindings and their builders
        /// reject a user dictionary whose context IDs lie outside the
        /// dictionary's connection matrix, instead of building a tokenizer
        /// that panics when the entry matches the input (#1171).
        #[test]
        fn user_dictionary_outside_the_matrix_is_an_error() {
            let results = [
                CoreTokenizer::from_segmenter(
                    Mode::Normal,
                    ipadic(),
                    Some(out_of_range_user_dictionary()),
                )
                .err(),
                CoreTokenizer::from_segmenter_with_space_penalty(
                    Mode::Normal,
                    ipadic(),
                    Some(out_of_range_user_dictionary()),
                    &Value::Null,
                )
                .err(),
                CoreTokenizerBuilder::new()
                    .expect("builder")
                    .build_with_dictionaries(Some(ipadic()), Some(out_of_range_user_dictionary()))
                    .err(),
            ];
            for (case, err) in results.into_iter().enumerate() {
                match err {
                    Some(err) => {
                        assert_eq!(
                            err.kind(),
                            crate::error::ErrorKind::Parse,
                            "case {case}: {err}"
                        );
                        assert!(
                            err.to_string()
                                .contains("left context id 60000 is out of range"),
                            "case {case}: {err}"
                        );
                    }
                    None => panic!("case {case}: built a tokenizer"),
                }
            }
        }

        /// A `.csv` user dictionary set on the builder by path is built for
        /// the builder's dictionary, so a row outside its connection matrix
        /// is reported by its CSV line and surface (#1187).
        #[test]
        fn builder_names_the_csv_line_of_a_user_dictionary_outside_the_matrix() {
            let dir = tempfile::tempdir().expect("temporary directory");
            let csv = dir.path().join("userdic.csv");
            if let Err(err) = std::fs::write(
                &csv,
                "東京スカイツリー,60000,60000,-1000,名詞,固有名詞,一般,*,*,*,\
                 東京スカイツリー,トウキョウスカイツリー,トウキョウスカイツリー\n",
            ) {
                panic!("failed to write the user dictionary: {err}");
            }

            let mut builder = CoreTokenizerBuilder::new().expect("builder");
            builder
                .set_dictionary("embedded://ipadic")
                .set_user_dictionary(csv.to_str().expect("UTF-8 path"));
            match builder.build() {
                Ok(_) => panic!("built a tokenizer"),
                Err(err) => assert!(
                    err.to_string().contains(
                        "user dictionary line 1 (surface: '東京スカイツリー'): left context id \
                         60000 is out of range"
                    ),
                    "{err}"
                ),
            }
        }

        /// A dictionary instance given to the builder takes the space-penalty
        /// setting as the constructor path does.
        #[test]
        fn build_with_dictionaries_space_penalty_on_ipadic() {
            for (value, should_build) in [
                (Value::Null, true),
                (Value::Bool(false), true),
                (Value::Bool(true), false),
                (
                    serde_json::json!({ "rules": [{ "pos": ["助詞"], "cost": 1000 }] }),
                    true,
                ),
            ] {
                let mut builder = CoreTokenizerBuilder::new().expect("builder");
                builder.set_space_penalty(&value).expect("valid value");
                let result = builder.build_with_dictionaries(Some(ipadic()), None);
                assert_eq!(result.is_ok(), should_build, "value {value}");
            }
        }

        /// Text whose reading depends on whitespace skipping: with whitespace
        /// skipped IPADIC reads `が` as a particle (助詞), as MeCab does; with
        /// the whitespace node in the lattice, as a conjunction (接続詞).
        const SPACED_TEXT: &str = "Google が 新しい";

        /// Builds `builder` with the given dictionary instance (`None` loads
        /// the one set by URI) and returns each token of [`SPACED_TEXT`] as
        /// (surface, first part-of-speech field).
        fn readings(
            builder: &CoreTokenizerBuilder,
            dictionary: Option<Dictionary>,
        ) -> Vec<(String, String)> {
            let tokenizer = match builder.build_with_dictionaries(dictionary, None) {
                Ok(tokenizer) => tokenizer,
                Err(err) => panic!("build failed: {err}"),
            };
            match tokenizer.tokenize(SPACED_TEXT) {
                Ok(tokens) => tokens
                    .into_iter()
                    .map(|t| {
                        (
                            t.surface().to_string(),
                            t.detail(0).unwrap_or_default().to_string(),
                        )
                    })
                    .collect(),
                Err(err) => panic!("tokenize failed: {err}"),
            }
        }

        /// The first part-of-speech field of `が` in [`SPACED_TEXT`].
        fn reading_of_ga(builder: &CoreTokenizerBuilder, dictionary: Option<Dictionary>) -> String {
            let readings = readings(builder, dictionary);
            match readings.iter().find(|(surface, _)| surface == "が") {
                Some((_, pos)) => pos.clone(),
                None => panic!("no token with surface が: {readings:?}"),
            }
        }

        /// `set_skip_whitespace` turns whitespace skipping off and on, the
        /// last call wins, and `None` goes back to the dictionary's default
        /// (skipping, for IPADIC).
        #[test]
        fn set_skip_whitespace_changes_the_ipadic_reading() {
            let cases: [(&[Option<bool>], &str); 5] = [
                (&[], "助詞"),
                (&[Some(true)], "助詞"),
                (&[Some(false)], "接続詞"),
                (&[Some(false), None], "助詞"),
                (&[Some(true), Some(false)], "接続詞"),
            ];
            for (settings, expected) in cases {
                let mut builder = CoreTokenizerBuilder::new().expect("builder");
                builder.set_dictionary("embedded://ipadic");
                for setting in settings {
                    builder.set_skip_whitespace(*setting);
                }
                assert_eq!(
                    reading_of_ga(&builder, None),
                    expected,
                    "settings {settings:?}"
                );
            }
        }

        /// A value set with `set_skip_whitespace` overrides the default of
        /// the dictionary's metadata, and `None` restores that default: an
        /// IPADIC whose metadata turns skipping off, as SudachiDict's does,
        /// reads `が` as a conjunction unless skipping is turned on.
        #[test]
        fn set_skip_whitespace_overrides_the_dictionary_default() {
            let no_skip_ipadic = || {
                let mut dictionary = ipadic();
                std::sync::Arc::make_mut(&mut dictionary.metadata).skip_whitespace = Some(false);
                dictionary
            };
            let mut builder = CoreTokenizerBuilder::new().expect("builder");
            assert_eq!(reading_of_ga(&builder, Some(no_skip_ipadic())), "接続詞");
            builder.set_skip_whitespace(Some(true));
            assert_eq!(reading_of_ga(&builder, Some(no_skip_ipadic())), "助詞");
            builder.set_skip_whitespace(None);
            assert_eq!(reading_of_ga(&builder, Some(no_skip_ipadic())), "接続詞");
        }

        /// A dictionary instance takes the setting as a dictionary set by URI
        /// does; lindera-wasm's `setDictionaryInstance()` builds this way.
        #[test]
        fn set_skip_whitespace_applies_to_a_dictionary_instance() {
            let mut builder = CoreTokenizerBuilder::new().expect("builder");
            assert_eq!(reading_of_ga(&builder, Some(ipadic())), "助詞");
            builder.set_skip_whitespace(Some(false));
            assert_eq!(reading_of_ga(&builder, Some(ipadic())), "接続詞");
        }

        /// Kept whitespace always stays in the lattice, so skipping cannot
        /// take effect: the output, whitespace tokens included, is the same
        /// with and without `set_skip_whitespace(Some(true))`.
        #[test]
        fn set_skip_whitespace_has_no_effect_with_kept_whitespace() {
            let mut builder = CoreTokenizerBuilder::new().expect("builder");
            builder
                .set_dictionary("embedded://ipadic")
                .set_keep_whitespace(true);
            let kept = readings(&builder, None);
            assert!(
                kept.iter().any(|(surface, _)| surface == " "),
                "fixture assumption: whitespace tokens are kept: {kept:?}"
            );
            builder.set_skip_whitespace(Some(true));
            assert_eq!(readings(&builder, None), kept);
        }
    }

    #[cfg(feature = "embed-ko-dic")]
    mod with_ko_dic {
        use super::super::*;

        /// First part-of-speech tag of each token for `text`, built with the
        /// given space-penalty setting.
        fn tags(space_penalty: &Value, text: &str) -> Vec<(String, String)> {
            let mut builder = CoreTokenizerBuilder::new().expect("builder");
            builder
                .set_dictionary("embedded://ko-dic")
                .set_space_penalty(space_penalty)
                .expect("valid value");
            let tokenizer = match builder.build() {
                Ok(tokenizer) => tokenizer,
                Err(err) => panic!("build failed: {err}"),
            };
            match tokenizer.tokenize(text) {
                Ok(tokens) => tokens
                    .into_iter()
                    .map(|t| {
                        (
                            t.surface().to_string(),
                            t.detail(0).unwrap_or_default().to_string(),
                        )
                    })
                    .collect(),
                Err(err) => panic!("tokenize failed: {err}"),
            }
        }

        /// ko-dic ships mecab-ko-dic's rules, so the penalty applies by
        /// default; `false` turns it off, `true` and the shipped rules given
        /// explicitly behave like the default (#1052).
        #[test]
        fn space_penalty_setting_changes_ko_dic_output() {
            let text = "검색 이 잘 된다";
            let default = tags(&Value::Null, text);
            let off = tags(&Value::Bool(false), text);
            let required = tags(&Value::Bool(true), text);
            let shipped = serde_json::json!({ "rules": [
                { "pos": ["EC", "EF", "EP", "ETM", "ETN", "VCP", "XSA", "XSN", "XSV"], "cost": 3000 },
                { "pos": ["JC", "JKB", "JKC", "JKG", "JKO", "JKQ", "JKS", "JKV", "JX"], "cost": 6000 }
            ] });
            let explicit = tags(&shipped, text);

            assert_ne!(
                default, off,
                "turning the penalty off must change the output"
            );
            assert_eq!(default, required);
            assert_eq!(default, explicit);
            // With the penalty, `이` after a space is no longer the subject
            // particle JKS (mecab-ko reads it as the interjection IC).
            assert!(
                off.iter().any(|(s, tag)| s == "이" && tag == "JKS"),
                "{off:?}"
            );
            assert!(
                !default.iter().any(|(s, tag)| s == "이" && tag == "JKS"),
                "{default:?}"
            );
        }

        /// Building from a dictionary instance with the constructor path
        /// honours the same setting.
        #[test]
        fn from_segmenter_with_space_penalty_matches_the_builder() {
            let text = "검색 이 잘 된다";
            for value in [Value::Null, Value::Bool(false), Value::Bool(true)] {
                let dictionary = match lindera::dictionary::load_dictionary("embedded://ko-dic") {
                    Ok(dictionary) => dictionary,
                    Err(err) => panic!("failed to load embedded ko-dic: {err}"),
                };
                let tokenizer = match CoreTokenizer::from_segmenter_with_space_penalty(
                    Mode::Normal,
                    dictionary,
                    None,
                    &value,
                ) {
                    Ok(tokenizer) => tokenizer,
                    Err(err) => panic!("build failed for {value}: {err}"),
                };
                let from_instance: Vec<(String, String)> = match tokenizer.tokenize(text) {
                    Ok(tokens) => tokens
                        .into_iter()
                        .map(|t| {
                            (
                                t.surface().to_string(),
                                t.detail(0).unwrap_or_default().to_string(),
                            )
                        })
                        .collect(),
                    Err(err) => panic!("tokenize failed: {err}"),
                };
                assert_eq!(from_instance, tags(&value, text), "value {value}");
            }
        }

        /// A dictionary instance given to the builder (as lindera-wasm does
        /// after `loadDictionaryFromBytes`) honours the same setting.
        #[test]
        fn build_with_dictionaries_matches_the_builder() {
            let text = "검색 이 잘 된다";
            for value in [Value::Null, Value::Bool(false), Value::Bool(true)] {
                let dictionary = match lindera::dictionary::load_dictionary("embedded://ko-dic") {
                    Ok(dictionary) => dictionary,
                    Err(err) => panic!("failed to load embedded ko-dic: {err}"),
                };
                let mut builder = CoreTokenizerBuilder::new().expect("builder");
                builder.set_space_penalty(&value).expect("valid value");
                let tokenizer = match builder.build_with_dictionaries(Some(dictionary), None) {
                    Ok(tokenizer) => tokenizer,
                    Err(err) => panic!("build failed for {value}: {err}"),
                };
                let from_instance: Vec<(String, String)> = match tokenizer.tokenize(text) {
                    Ok(tokens) => tokens
                        .into_iter()
                        .map(|t| {
                            (
                                t.surface().to_string(),
                                t.detail(0).unwrap_or_default().to_string(),
                            )
                        })
                        .collect(),
                    Err(err) => panic!("tokenize failed: {err}"),
                };
                assert_eq!(from_instance, tags(&value, text), "value {value}");
            }
        }

        /// ko-dic skips whitespace by default, so `전` in `2년 전 대회` is the
        /// noun NNG, as in mecab-ko; with the whitespace node in the lattice,
        /// which resets the context at the space, it is `저/NP + ㄴ/JX`.
        #[test]
        fn set_skip_whitespace_changes_ko_dic_output() {
            let tag_of_jeon = |skip_whitespace: Option<bool>| {
                let mut builder = CoreTokenizerBuilder::new().expect("builder");
                builder
                    .set_dictionary("embedded://ko-dic")
                    .set_skip_whitespace(skip_whitespace);
                let tokenizer = match builder.build() {
                    Ok(tokenizer) => tokenizer,
                    Err(err) => panic!("build failed: {err}"),
                };
                let tokens = match tokenizer.tokenize("2년 전 대회") {
                    Ok(tokens) => tokens,
                    Err(err) => panic!("tokenize failed: {err}"),
                };
                match tokens.into_iter().find(|t| t.surface() == "전") {
                    Some(token) => token.detail(0).unwrap_or_default().to_string(),
                    None => panic!("no token with surface 전"),
                }
            };
            assert_eq!(tag_of_jeon(None), "NNG");
            assert_eq!(tag_of_jeon(Some(true)), "NNG");
            assert_eq!(tag_of_jeon(Some(false)), "NP+JX");
        }
    }

    /// The token filter `japanese_dependency` through the builder, with the
    /// model file of the tests of lindera-analysis: every bunsetsu depends
    /// on the next one.
    #[cfg(all(feature = "embed-ipadic", feature = "dependency"))]
    mod with_dependency {
        use serde_json::json;

        use super::super::*;
        use crate::token::DependencyView;

        const MODEL_FILE: &str = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../resources/dependency/test_model_ipadic.bin"
        );
        const TEXT: &str = "彼は本を読んだ。";

        /// A builder with the embedded IPADIC.
        fn builder() -> CoreTokenizerBuilder {
            let mut builder = CoreTokenizerBuilder::new().expect("builder");
            builder.set_dictionary("embedded://ipadic");
            builder
        }

        /// The fields of a token that a view holds, read from the token.
        type Held = (
            String,
            Vec<String>,
            (usize, usize, usize, usize, u32, bool),
            Option<DependencyView>,
        );

        /// What a token holds, before it is made into a view.
        fn held(token: &mut Token<'_>) -> Held {
            let details = token.details_iter().map(str::to_string).collect();
            let dependency = token.dependency().map(DependencyView::from_dependency);
            let fields = (
                token.byte_start,
                token.byte_end,
                token.position,
                token.position_length,
                token.word_id.id(),
                token.word_id.is_unknown(),
            );
            (token.surface.to_string(), details, fields, dependency)
        }

        /// What a view gives back, through its methods.
        fn given(view: &TokenView) -> Held {
            let details: Vec<String> = view.details().map(str::to_string).collect();
            assert_eq!(view.details().len(), details.len());
            assert_eq!(view.details_len(), details.len());
            for (index, detail) in details.iter().enumerate() {
                assert_eq!(view.detail(index), Some(detail.as_str()));
            }
            assert_eq!(view.detail(details.len()), None);
            let fields = (
                view.byte_start,
                view.byte_end,
                view.position,
                view.position_length,
                view.word_id,
                view.is_unknown,
            );
            (
                view.surface().to_string(),
                details,
                fields,
                view.dependency.clone(),
            )
        }

        /// Every token of `resources/bocchan.txt` and of texts at the edges
        /// (outside the BMP, empty, with tokens joined and with
        /// dependencies) is made into a view that gives back what the token
        /// held: its surface, its details, read from the dictionary or
        /// written by a filter, and its other fields.
        #[test]
        fn the_views_hold_what_the_tokens_hold() {
            let path =
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../resources/bocchan.txt");
            let bocchan = match std::fs::read_to_string(&path) {
                Ok(text) => text,
                Err(err) => panic!("failed to read {}: {err}", path.display()),
            };
            let mut texts: Vec<&str> = bocchan.lines().collect();
            texts.extend(["😀関西国際空港と𠮷野家", "", "10個の荷物を運んだ。", TEXT]);

            let plain = builder().build().expect("tokenizer");
            let mut filtered = builder();
            filtered
                .append_token_filter("japanese_dependency", &json!({ "model": MODEL_FILE }))
                // After the analysis the filter joins tokens of one bunsetsu
                // only. The test model makes a bunsetsu of every noun, so a
                // number and its counter are not joined here; a verb and its
                // auxiliary (読ん / だ) are of one bunsetsu, and are.
                .append_token_filter(
                    "japanese_compound_word",
                    &json!({
                        "tags": ["名詞,数", "名詞,接尾,助数詞", "動詞,自立", "助動詞"],
                        "new_tag": "複合語"
                    }),
                );
            let filtered = filtered.build().expect("tokenizer");

            let (mut views, mut unknown, mut joined, mut dependencies) = (0, 0, 0, 0);
            for tokenizer in [&plain, &filtered] {
                for text in &texts {
                    let pairs = match tokenizer.tokenize_with(text, |tokens| {
                        tokens
                            .into_iter()
                            .map(|mut token| {
                                let held = held(&mut token);
                                (held, TokenView::from_token(token))
                            })
                            .collect::<Vec<_>>()
                    }) {
                        Ok(pairs) => pairs,
                        Err(err) => panic!("tokenize_with failed: {err}"),
                    };
                    for (held, view) in &pairs {
                        assert!(given(view) == *held, "{text}: {held:?}");
                        views += 1;
                        unknown += usize::from(view.is_unknown);
                        joined += usize::from(view.position_length > 1);
                        dependencies += usize::from(view.dependency.is_some());
                    }
                }
            }
            assert!(views > 100_000, "{views} views");
            assert!(unknown > 0 && joined > 0 && dependencies > 0);
        }

        /// The bunsetsu, the head and the role of the dependency of a token.
        type Written<'a> = Option<(u32, Option<u32>, &'a str)>;

        /// The surface of each token, and what was written on it.
        fn written(views: &[TokenView]) -> Vec<(&str, Written<'_>)> {
            views
                .iter()
                .map(|view| {
                    let dependency = view
                        .dependency
                        .as_ref()
                        .map(|one| (one.bunsetsu, one.head, one.role()));
                    (view.surface(), dependency)
                })
                .collect()
        }

        /// The surfaces of the tokens.
        fn surfaces(views: &[TokenView]) -> Vec<&str> {
            views.iter().map(|view| view.surface()).collect()
        }

        /// The token filter `japanese_dependency_pair` (#1502) is one more
        /// name of the loader: it needs nothing of a binding.
        #[test]
        fn the_pair_filter_after_it_gives_the_pairs() {
            let mut builder = builder();
            builder.append_token_filter("japanese_dependency", &json!({ "model": MODEL_FILE }));
            builder.append_token_filter(
                "japanese_dependency_pair",
                &json!({ "form": "word_particle" }),
            );
            let tokenizer = builder.build().expect("tokenizer");
            let views = tokenizer.tokenize(TEXT).expect("tokens");
            // A pair has the dependency of its word: 彼 and 本.
            assert_eq!(
                written(&views),
                [
                    ("彼/は>本", Some((0, Some(1), "head"))),
                    ("本/を>読む", Some((1, Some(2), "head"))),
                ]
            );

            // Without the dependencies, the first text is refused.
            let mut builder = self::builder();
            builder.append_token_filter("japanese_dependency_pair", &json!({}));
            let tokenizer = builder.build().expect("tokenizer");
            let error = match tokenizer.tokenize(TEXT) {
                Ok(_) => panic!("tokens without dependencies gave pairs"),
                Err(error) => error.to_string(),
            };
            assert!(error.contains("has no dependency"), "{error}");
        }

        #[test]
        fn a_view_has_the_dependency_the_filter_wrote() {
            let mut builder = builder();
            builder.append_token_filter("japanese_dependency", &json!({ "model": MODEL_FILE }));
            let tokenizer = builder.build().expect("tokenizer");
            let views = tokenizer.tokenize(TEXT).expect("tokens");
            assert_eq!(
                written(&views),
                [
                    ("彼", Some((0, Some(1), "head"))),
                    ("は", Some((0, Some(1), "function"))),
                    ("本", Some((1, Some(2), "head"))),
                    ("を", Some((1, Some(2), "function"))),
                    ("読ん", Some((2, None, "head"))),
                    ("だ", Some((2, None, "function"))),
                    ("。", Some((2, None, "other"))),
                ]
            );
            assert_eq!(
                views[0].dependency,
                Some(DependencyView {
                    sentence: 0,
                    bunsetsu: 0,
                    head: Some(1),
                    role: lindera::token::BunsetsuRole::Head,
                    score: 1.0,
                })
            );

            // The batch and the N-best results carry it too.
            let batch = tokenizer
                .tokenize_batch(&[TEXT, TEXT], None)
                .expect("batch");
            assert_eq!(written(&batch[1]), written(&views));
            let nbest = tokenizer
                .tokenize_nbest(TEXT, 1, false, None)
                .expect("nbest");
            assert_eq!(written(&nbest[0].0), written(&views));
        }

        #[test]
        fn a_view_has_no_dependency_without_the_filter() {
            let views = builder()
                .build()
                .expect("tokenizer")
                .tokenize(TEXT)
                .expect("tokens");
            assert!(views.iter().all(|view| view.dependency.is_none()));
        }

        #[test]
        fn the_filter_is_made_from_the_bytes_of_a_model() {
            let bytes = std::fs::read(MODEL_FILE).expect("model file");
            let mut by_bytes = builder();
            by_bytes.append_dependency_filter(bytes).expect("filter");
            let mut by_path = builder();
            by_path.append_token_filter("japanese_dependency", &json!({ "model": MODEL_FILE }));
            let from_bytes = by_bytes
                .build()
                .expect("tokenizer")
                .tokenize(TEXT)
                .expect("tokens");
            let from_path = by_path
                .build()
                .expect("tokenizer")
                .tokenize(TEXT)
                .expect("tokens");
            assert!(from_bytes[0].dependency.is_some());
            assert_eq!(written(&from_bytes), written(&from_path));

            // Bytes that are not a model are refused when they are given.
            assert!(
                builder()
                    .append_dependency_filter(b"not a model".to_vec())
                    .is_err()
            );
        }

        #[test]
        fn a_filter_given_as_an_instance_runs_where_it_was_appended() {
            let bytes = std::fs::read(MODEL_FILE).expect("model file");
            let stop = json!({ "tags": ["助詞,係助詞"] });
            let refused = |builder: &CoreTokenizerBuilder| -> String {
                let tokenizer = builder.build().expect("tokenizer");
                match tokenizer.tokenize(TEXT) {
                    Ok(_) => panic!("the tokens were taken after a removal"),
                    Err(error) => error.to_string(),
                }
            };

            // Before a filter that removes は: the analysis sees every token.
            let mut first = builder();
            first
                .append_dependency_filter(bytes.clone())
                .expect("filter");
            first.append_token_filter("japanese_stop_tags", &stop);
            let views = first
                .build()
                .expect("tokenizer")
                .tokenize(TEXT)
                .expect("tokens");
            assert_eq!(surfaces(&views), ["彼", "本", "を", "読ん", "だ", "。"]);
            assert!(views.iter().all(|view| view.dependency.is_some()));

            // After it: the filter sees the gap and refuses the tokens.
            let mut second = builder();
            second.append_token_filter("japanese_stop_tags", &stop);
            second
                .append_dependency_filter(bytes.clone())
                .expect("filter");
            assert!(refused(&second).contains("removed or joined"));

            // Between two: after the first, before the second.
            let mut between = builder();
            between.append_token_filter("lowercase", &json!({}));
            between
                .append_dependency_filter(bytes.clone())
                .expect("filter");
            between.append_token_filter("japanese_stop_tags", &stop);
            let views = between
                .build()
                .expect("tokenizer")
                .tokenize(TEXT)
                .expect("tokens");
            assert_eq!(surfaces(&views), ["彼", "本", "を", "読ん", "だ", "。"]);

            // The filters of a configuration file come before it.
            let directory = tempfile::tempdir().expect("directory");
            let config = directory.path().join("lindera.yml");
            std::fs::write(
                &config,
                "segmenter:\n  mode: \"normal\"\n  dictionary: \"embedded://ipadic\"\n\
                 token_filters:\n  - kind: \"japanese_stop_tags\"\n    args:\n      tags:\n        - \"助詞,係助詞\"\n",
            )
            .expect("configuration file");
            let mut from_file = CoreTokenizerBuilder::from_file(&config).expect("builder");
            from_file.append_dependency_filter(bytes).expect("filter");
            assert!(refused(&from_file).contains("removed or joined"));
        }
    }
}
