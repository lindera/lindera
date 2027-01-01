//! Tokenizer implementation for morphological analysis.
//!
//! This module provides a builder pattern for creating tokenizers and the tokenizer itself.
//! The build-flow orchestration is delegated to
//! [`lindera_binding::CoreTokenizerBuilder`] / [`lindera_binding::CoreTokenizer`];
//! this module only adds the napi wrappers and the JS-value conversion.

use std::num::NonZeroUsize;
use std::path::Path;
use std::sync::Arc;

use napi::Env;
use napi::bindgen_prelude::{AsyncTask, ObjectFinalize};

use lindera_binding::argument::Positive;
use lindera_binding::{CoreTokenizer, CoreTokenizerBuilder};

use crate::batch_parts::BatchValue;
use crate::batch_task::{
    NbestArgs, TokenizeBatchTask, TokenizeNbestBatchTask, TokenizeSurfacesBatchTask,
};
use crate::character_filter::CharacterFilter;
use crate::dictionary::{JsDictionary, JsUserDictionary};
use crate::error::to_napi_error;
use crate::external_memory::ExternalMemory;
use crate::mode::Mode;
use crate::token::surfaces_from_views;
use crate::token_filter::TokenFilter;
use crate::token_objects;
use crate::util::{
    JsonArg, NameOr, integer_arg, js_value_to_serde_value, no_filter_args, optional_integer_arg,
};

/// Builder for creating a Tokenizer with custom configuration.
///
/// The builder pattern allows for fluent configuration of tokenizer parameters including
/// dictionaries, modes, and filter pipelines.
#[napi(js_name = "TokenizerBuilder", custom_finalize)]
pub struct JsTokenizerBuilder {
    inner: CoreTokenizerBuilder,
    /// The memory of the `Dictionary` that `setDictionary` was given.
    memory: ExternalMemory,
}

impl JsTokenizerBuilder {
    /// Wraps a builder that has no `Dictionary`.
    fn wrap(inner: CoreTokenizerBuilder) -> Self {
        Self {
            inner,
            memory: ExternalMemory::default(),
        }
    }
}

impl ObjectFinalize for JsTokenizerBuilder {
    /// Lets go of the memory of the dictionary.
    fn finalize(self, env: Env) -> napi::Result<()> {
        self.memory.release(env)
    }
}

#[napi]
impl JsTokenizerBuilder {
    /// Creates a new TokenizerBuilder with the default configuration, or with that of
    /// the file that the environment variable `LINDERA_CONFIG_FILE` names. A
    /// library should use `TokenizerBuilder.fromConfig`, which does not read the environment.
    #[napi(constructor, catch_unwind)]
    pub fn new() -> napi::Result<Self> {
        let inner = CoreTokenizerBuilder::new().map_err(to_napi_error)?;
        Ok(Self::wrap(inner))
    }

    /// Loads configuration from a file.
    ///
    /// # Arguments
    ///
    /// * `file_path` - Path to the configuration file.
    ///
    /// # Returns
    ///
    /// A new TokenizerBuilder with the loaded configuration.
    #[napi(catch_unwind)]
    pub fn from_file(file_path: String) -> napi::Result<JsTokenizerBuilder> {
        let inner =
            CoreTokenizerBuilder::from_file(Path::new(&file_path)).map_err(to_napi_error)?;
        Ok(JsTokenizerBuilder::wrap(inner))
    }

    /// Loads configuration from a file, as `TokenizerBuilder.fromFile`
    /// does, which needs no builder. This one is not changed.
    ///
    /// # Arguments
    ///
    /// * `file_path` - Path to the configuration file.
    ///
    /// # Returns
    ///
    /// A new TokenizerBuilder with the loaded configuration.
    #[napi(js_name = "fromFile", catch_unwind)]
    pub fn from_file_of_instance(&self, file_path: String) -> napi::Result<JsTokenizerBuilder> {
        Self::from_file(file_path)
    }

    /// Creates a builder from a configuration, without reading the
    /// environment.
    ///
    /// # Arguments
    ///
    /// * `config` - An object with what a configuration file holds:
    ///   `segmenter`, `character_filters` and `token_filters`, each of which
    ///   can be left out. `{}` is a builder without settings.
    ///
    /// # Returns
    ///
    /// A new TokenizerBuilder. Throws for a `config`, or a `segmenter` in it,
    /// that is not an object, and when `config` nests more than 128 levels
    /// deep.
    #[napi(catch_unwind)]
    pub fn from_config(
        #[napi(ts_arg_type = "Record<string, any>")] config: JsonArg,
    ) -> napi::Result<JsTokenizerBuilder> {
        let inner = CoreTokenizerBuilder::from_config(config.0).map_err(to_napi_error)?;
        Ok(JsTokenizerBuilder::wrap(inner))
    }

    /// Sets the tokenization mode.
    ///
    /// # Arguments
    ///
    /// * `mode` - The `Mode`, with its penalty for decompose mode.
    ///
    /// # Returns
    ///
    /// The builder itself (`this`), enabling method chaining. Throws, with
    /// code `InvalidArg`, for a value that is not a `Mode`.
    #[napi(catch_unwind)]
    pub fn set_mode(&mut self, mode: &Mode) -> &Self {
        self.inner.set_mode(mode.as_lindera());
        self
    }

    /// Sets the dictionary, in place of the one set before.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the dictionary directory or embedded URI (e.g.
    ///   "embedded://ipadic"), or a loaded `Dictionary`.
    ///
    /// # Returns
    ///
    /// The builder itself (`this`), enabling method chaining. Throws for
    /// another value.
    #[napi(catch_unwind)]
    pub fn set_dictionary(
        &mut self,
        env: Env,
        #[napi(ts_arg_type = "string | Dictionary")] path: NameOr<JsDictionary>,
    ) -> napi::Result<&Self> {
        let memory = match path {
            NameOr::Name(path) => {
                self.inner.set_dictionary(&path);
                ExternalMemory::default()
            }
            NameOr::Object(dictionary) => {
                self.inner.set_dictionary_instance(dictionary.inner.clone());
                dictionary.memory.clone()
            }
        };
        std::mem::replace(&mut self.memory, memory).release(env)?;
        Ok(self)
    }

    /// Sets the user dictionary, in place of the one set before.
    ///
    /// # Arguments
    ///
    /// * `uri` - URI to the user dictionary, or a loaded `UserDictionary`.
    ///
    /// # Returns
    ///
    /// The builder itself (`this`), enabling method chaining. Throws for
    /// another value.
    #[napi(catch_unwind)]
    pub fn set_user_dictionary(
        &mut self,
        #[napi(ts_arg_type = "string | UserDictionary")] uri: NameOr<JsUserDictionary>,
    ) -> &Self {
        match uri {
            NameOr::Name(uri) => self.inner.set_user_dictionary(&uri),
            NameOr::Object(user_dictionary) => self
                .inner
                .set_user_dictionary_instance(user_dictionary.inner.clone()),
        };
        self
    }

    /// Sets whether to keep whitespace in tokenization results.
    ///
    /// Kept whitespace also stays in the lattice, so the other tokens can
    /// differ from those of the default output, which skips whitespace as
    /// MeCab does.
    ///
    /// # Arguments
    ///
    /// * `keep_whitespace` - If true, whitespace tokens will be included in results.
    ///
    /// # Returns
    ///
    /// The builder itself (`this`), enabling method chaining.
    #[napi(catch_unwind)]
    pub fn set_keep_whitespace(&mut self, keep_whitespace: bool) -> &Self {
        self.inner.set_keep_whitespace(keep_whitespace);
        self
    }

    /// Sets whether whitespace is skipped in the lattice, with the same
    /// meaning as `segmenter.skip_whitespace` in a YAML config.
    ///
    /// `true` skips whitespace, so the words on either side connect directly,
    /// as MeCab does; `false` keeps whitespace in the lattice as a node of
    /// its own, as before v7 (it is still dropped from the output); `null`
    /// or `undefined` goes back to the default of the dictionary's
    /// `metadata.json` (skipping, except with SudachiDict). No effect while
    /// whitespace tokens are kept (`setKeepWhitespace(true)`).
    ///
    /// # Arguments
    ///
    /// * `skip_whitespace` - The setting, or `null` / `undefined` for the
    ///   dictionary's default.
    ///
    /// # Returns
    ///
    /// The builder itself (`this`), enabling method chaining.
    #[napi(
        ts_args_type = "skipWhitespace: boolean | null | undefined",
        catch_unwind
    )]
    pub fn set_skip_whitespace(&mut self, skip_whitespace: Option<bool>) -> &Self {
        self.inner.set_skip_whitespace(skip_whitespace);
        self
    }

    /// Sets the break characters, with the same meaning as
    /// `segmenter.break_characters` in a YAML config.
    ///
    /// Each character of the string is a break character: no unknown word,
    /// nor, in decompose mode, any system-dictionary word, crosses a
    /// boundary between a break character and another character. An empty
    /// string turns the rule off, which gives MeCab's segmentation; `null`
    /// or `undefined` goes back to the default, `・`.
    ///
    /// # Arguments
    ///
    /// * `break_characters` - The break characters, or `null` / `undefined`
    ///   for the default.
    ///
    /// # Returns
    ///
    /// The builder itself (`this`), enabling method chaining.
    #[napi(
        ts_args_type = "breakCharacters: string | null | undefined",
        catch_unwind
    )]
    pub fn set_break_characters(&mut self, break_characters: Option<String>) -> &Self {
        self.inner.set_break_characters(break_characters.as_deref());
        self
    }

    /// Sets the left-space penalty (Korean), with the same meaning as
    /// `segmenter.space_penalty` in a configuration file.
    ///
    /// A candidate that starts right after whitespace and whose first
    /// part-of-speech tag is listed in a rule gets that rule's cost added
    /// (mecab-ko's `left-space-penalty-factor`). ko-dic ships mecab-ko-dic's
    /// rules, so the penalty applies to it by default.
    ///
    /// # Arguments
    ///
    /// * `value` - `null` or `undefined` restores the default (the rules the
    ///   dictionary ships, if any); `false` turns the penalty off; `true`
    ///   requires the dictionary's rules (`build()` fails if it ships none);
    ///   an object such as `{ rules: [{ pos: ["JKS"], cost: 6000 }] }`
    ///   applies those rules instead.
    ///
    /// # Returns
    ///
    /// The builder itself (`this`), enabling method chaining. Throws when
    /// `value` is none of the forms above, or when it nests more than 128
    /// levels deep (a value that contains itself always does).
    #[napi(
        ts_args_type = "value: boolean | { rules: Array<{ pos: Array<string>; cost: number }> } | null | undefined",
        catch_unwind
    )]
    pub fn set_space_penalty(&mut self, value: Option<JsonArg>) -> napi::Result<&Self> {
        // `null` and `undefined` both arrive as `None`; they select the
        // default, which the core expresses as JSON `null`.
        let value = value.map_or(serde_json::Value::Null, |value| value.0);
        self.inner
            .set_space_penalty(&value)
            .map_err(to_napi_error)?;
        Ok(self)
    }

    /// Appends a character filter to the preprocessing pipeline.
    ///
    /// # Arguments
    ///
    /// * `kind` - Type of character filter to add (e.g. "unicode_normalize",
    ///   "mapping"), or a `CharacterFilter`.
    /// * `args` - Optional filter arguments as a JSON-compatible object,
    ///   only with a type.
    ///
    /// # Returns
    ///
    /// The builder itself (`this`), enabling method chaining. Throws when
    /// `args` nests more than 128 levels deep (a value that contains itself
    /// always does), for another `kind`, and for `args` next to a
    /// `CharacterFilter`.
    #[napi(catch_unwind)]
    pub fn append_character_filter(
        &mut self,
        #[napi(ts_arg_type = "string | CharacterFilter")] kind: NameOr<CharacterFilter>,
        #[napi(ts_arg_type = "any | undefined | null")] args: Option<JsonArg>,
    ) -> napi::Result<&Self> {
        match kind {
            NameOr::Name(kind) => {
                let args = js_value_to_serde_value(args.map(|args| args.0));
                self.inner.append_character_filter(&kind, &args);
            }
            NameOr::Object(filter) => {
                no_filter_args(args.as_ref())?;
                self.inner
                    .append_character_filter_instance(filter.inner.instance());
            }
        }
        Ok(self)
    }

    /// Appends a token filter to the postprocessing pipeline.
    ///
    /// # Arguments
    ///
    /// * `kind` - Type of token filter to add (e.g. "lowercase",
    ///   "japanese_stop_tags"), or a `TokenFilter`.
    /// * `args` - Optional filter arguments as a JSON-compatible object,
    ///   only with a type.
    ///
    /// # Returns
    ///
    /// The builder itself (`this`), enabling method chaining. Throws when
    /// `args` nests more than 128 levels deep (a value that contains itself
    /// always does), for another `kind`, and for `args` next to a
    /// `TokenFilter`.
    #[napi(catch_unwind)]
    pub fn append_token_filter(
        &mut self,
        #[napi(ts_arg_type = "string | TokenFilter")] kind: NameOr<TokenFilter>,
        #[napi(ts_arg_type = "any | undefined | null")] args: Option<JsonArg>,
    ) -> napi::Result<&Self> {
        match kind {
            NameOr::Name(kind) => {
                let args = js_value_to_serde_value(args.map(|args| args.0));
                self.inner.append_token_filter(&kind, &args);
            }
            NameOr::Object(filter) => {
                no_filter_args(args.as_ref())?;
                self.inner
                    .append_token_filter_instance(filter.inner.instance());
            }
        }
        Ok(self)
    }

    /// Builds the tokenizer with the configured settings.
    ///
    /// # Returns
    ///
    /// A configured Tokenizer instance ready for use.
    #[napi(catch_unwind)]
    pub fn build(&self) -> napi::Result<JsTokenizer> {
        let inner = self.inner.build().map_err(to_napi_error)?;
        Ok(JsTokenizer {
            inner: Arc::new(inner),
            memory: self.memory.clone(),
        })
    }
}

/// Tokenizer for performing morphological analysis.
///
/// The tokenizer processes text and returns tokens with their morphological features.
#[napi(js_name = "Tokenizer", custom_finalize)]
pub struct JsTokenizer {
    /// The tokenizer, shared with the tasks of the batch methods that return
    /// a `Promise`, which run while the `Tokenizer` object may be collected.
    pub(crate) inner: Arc<CoreTokenizer>,
    /// The memory of the `Dictionary` the tokenizer was made with.
    memory: ExternalMemory,
}

impl ObjectFinalize for JsTokenizer {
    /// Lets go of the memory of the dictionary.
    fn finalize(self, env: Env) -> napi::Result<()> {
        self.memory.release(env)
    }
}

#[napi]
impl JsTokenizer {
    /// Creates a new tokenizer with the given dictionary and mode.
    ///
    /// # Arguments
    ///
    /// * `dictionary` - Dictionary to use for tokenization.
    /// * `mode` - The `Mode`, as `TokenizerBuilder.setMode` takes it. `null`
    ///   or `undefined` (the default) is normal mode.
    /// * `user_dictionary` - Optional user dictionary for custom words.
    /// * `space_penalty` - The left-space penalty, in the forms
    ///   `TokenizerBuilder.setSpacePenalty` accepts. `null` or `undefined`
    ///   (the default) keeps the rules the dictionary ships.
    ///
    /// Throws for a `mode` that is not a `Mode`, for an invalid space-penalty
    /// setting, as `setSpacePenalty` and `build()` do, and for a user
    /// dictionary with a context ID outside the dictionary's connection
    /// matrix.
    #[napi(constructor, catch_unwind)]
    pub fn new(
        dictionary: &JsDictionary,
        mode: Option<&Mode>,
        user_dictionary: Option<&JsUserDictionary>,
        #[napi(
            ts_arg_type = "boolean | { rules: Array<{ pos: Array<string>; cost: number }> } | null | undefined"
        )]
        space_penalty: Option<JsonArg>,
    ) -> napi::Result<Self> {
        let mode = mode.map_or(lindera::mode::Mode::Normal, |mode| {
            mode.as_lindera().clone()
        });
        let dict = dictionary.inner.clone();
        let user_dict = user_dictionary.map(|d| d.inner.clone());
        let space_penalty = space_penalty.map_or(serde_json::Value::Null, |value| value.0);

        let inner =
            CoreTokenizer::from_segmenter_with_space_penalty(mode, dict, user_dict, &space_penalty)
                .map_err(to_napi_error)?;

        Ok(Self {
            inner: Arc::new(inner),
            memory: dictionary.memory.clone(),
        })
    }

    /// Tokenizes the given text.
    ///
    /// Tokens are returned as plain JS objects owned by the JS heap, so
    /// they are reclaimed by ordinary GC and survive `JSON.stringify` /
    /// `structuredClone` / worker transfer without conversion.
    ///
    /// # Arguments
    ///
    /// * `text` - Text to tokenize.
    ///
    /// # Returns
    ///
    /// An array of token objects containing morphological features, in
    /// reading order.
    #[napi(catch_unwind, ts_return_type = "Array<Token>")]
    pub fn tokenize(&self, env: Env, text: String) -> napi::Result<BatchValue> {
        let views = self.inner.tokenize(&text).map_err(to_napi_error)?;
        // SAFETY: `env` is the environment of this call.
        let value = unsafe { token_objects::tokens(env.raw(), views)? };
        Ok(BatchValue::new(value))
    }

    /// Tokenizes the given text and returns only the token surfaces.
    ///
    /// This is the fast path for wakati-style use: no Token objects are
    /// created and no morphological details are loaded, so it is
    /// significantly faster than `tokenize` when only the surface strings
    /// are needed. The surfaces equal `tokenize(text).map((t) => t.surface)`.
    ///
    /// # Arguments
    ///
    /// * `text` - Text to tokenize.
    ///
    /// # Returns
    ///
    /// An array of surface strings, in reading order.
    #[napi(catch_unwind)]
    pub fn tokenize_surfaces(&self, text: String) -> napi::Result<Vec<String>> {
        let views = self.inner.tokenize_surfaces(&text).map_err(to_napi_error)?;
        Ok(views.into_iter().map(|view| view.surface).collect())
    }

    /// Tokenizes the given text and returns N-best results.
    ///
    /// # Arguments
    ///
    /// * `text` - Text to tokenize.
    /// * `n` - Number of N-best results to return, an integer of 0 or more.
    /// * `unique` - If true, deduplicate results (default: false).
    /// * `cost_threshold` - Maximum cost difference from the best path, an
    ///   integer that fits in 64 bits (default: undefined).
    ///
    /// # Returns
    ///
    /// An array of NbestResult objects, each containing tokens and their cost,
    /// or an `InvalidArg` error when `n` or `cost_threshold` is not an integer
    /// in its range.
    #[napi(catch_unwind, ts_return_type = "Array<NbestResult>")]
    pub fn tokenize_nbest(
        &self,
        env: Env,
        text: String,
        n: f64,
        unique: Option<bool>,
        cost_threshold: Option<f64>,
    ) -> napi::Result<BatchValue> {
        let n = integer_arg("n", n)?;
        let cost_threshold = optional_integer_arg("costThreshold", cost_threshold)?;
        let results = self
            .inner
            .tokenize_nbest(&text, n, unique.unwrap_or(false), cost_threshold)
            .map_err(to_napi_error)?;
        // SAFETY: `env` is the environment of this call.
        let value = unsafe { token_objects::nbest(env.raw(), results)? };
        Ok(BatchValue::new(value))
    }

    /// Tokenizes every text of `texts`, each as `tokenize` does, on up to
    /// `maxThreads` threads, and returns their tokens in the order of
    /// `texts`.
    ///
    /// The call is synchronous: the JavaScript thread waits until every
    /// text is tokenized, while the tokenization runs on several threads.
    /// The results are the same for every number of threads.
    ///
    /// # Arguments
    ///
    /// * `texts` - An array of texts.
    /// * `max_threads` - The most threads, an integer of 1 or more (default:
    ///   the parallelism the system reports).
    ///
    /// # Returns
    ///
    /// An array with the token objects of each text, or an `InvalidArg`
    /// error when `maxThreads` is not an integer of 1 or more.
    #[napi(catch_unwind, ts_return_type = "Array<Array<Token>>")]
    pub fn tokenize_batch(
        &self,
        env: Env,
        texts: Vec<String>,
        max_threads: Option<f64>,
    ) -> napi::Result<BatchValue> {
        let max_threads = batch_threads(max_threads)?;
        let batch = self
            .inner
            .tokenize_batch(&texts, max_threads)
            .map_err(to_napi_error)?;
        // SAFETY: `env` is the environment of this call.
        let value = unsafe { token_objects::token_batch(env.raw(), batch)? };
        Ok(BatchValue::new(value))
    }

    /// Tokenizes every text of `texts` as `tokenizeSurfaces` does, on up to
    /// `maxThreads` threads, as `tokenizeBatch` does.
    ///
    /// # Arguments
    ///
    /// * `texts` - An array of texts.
    /// * `max_threads` - The most threads, an integer of 1 or more (default:
    ///   the parallelism the system reports).
    ///
    /// # Returns
    ///
    /// An array with the surface strings of each text, or an `InvalidArg`
    /// error when `maxThreads` is not an integer of 1 or more.
    #[napi(catch_unwind)]
    pub fn tokenize_surfaces_batch(
        &self,
        texts: Vec<String>,
        max_threads: Option<f64>,
    ) -> napi::Result<Vec<Vec<String>>> {
        let max_threads = batch_threads(max_threads)?;
        let batch = self
            .inner
            .tokenize_surfaces_batch(&texts, max_threads)
            .map_err(to_napi_error)?;
        Ok(surfaces_from_views(batch))
    }

    /// Tokenizes every text of `texts` as `tokenizeNbest` does, on up to
    /// `maxThreads` threads, as `tokenizeBatch` does.
    ///
    /// # Arguments
    ///
    /// * `texts` - An array of texts.
    /// * `n` - Number of N-best results per text, an integer of 0 or more.
    /// * `unique` - If true, deduplicate results (default: false).
    /// * `cost_threshold` - Maximum cost difference from the best path of
    ///   each text, an integer that fits in 64 bits (default: undefined).
    /// * `max_threads` - The most threads, an integer of 1 or more (default:
    ///   the parallelism the system reports).
    ///
    /// # Returns
    ///
    /// An array with the NbestResult objects of each text, or an
    /// `InvalidArg` error when `n`, `costThreshold` or `maxThreads` is not
    /// an integer in its range.
    #[napi(catch_unwind, ts_return_type = "Array<Array<NbestResult>>")]
    pub fn tokenize_nbest_batch(
        &self,
        env: Env,
        texts: Vec<String>,
        n: f64,
        unique: Option<bool>,
        cost_threshold: Option<f64>,
        max_threads: Option<f64>,
    ) -> napi::Result<BatchValue> {
        let n = integer_arg("n", n)?;
        let cost_threshold = optional_integer_arg("costThreshold", cost_threshold)?;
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
            .map_err(to_napi_error)?;
        // SAFETY: `env` is the environment of this call.
        let value = unsafe { token_objects::nbest_batch(env.raw(), batch)? };
        Ok(BatchValue::new(value))
    }

    /// Tokenizes every text of `texts` as `tokenizeBatch` does, and returns
    /// a `Promise` of the same results.
    ///
    /// The texts are tokenized on a thread of libuv's pool, on up to
    /// `maxThreads` threads of the batch, while the event loop runs; the
    /// token objects are then made on the JavaScript thread, at once when
    /// they are few, or else in parts with a turn of the event loop between
    /// two parts. Batches on the same tokenizer run one after the other; a
    /// single-text call does not wait for them.
    ///
    /// # Arguments
    ///
    /// * `texts` - An array of texts.
    /// * `max_threads` - The most threads, an integer of 1 or more (default:
    ///   the parallelism the system reports).
    ///
    /// # Returns
    ///
    /// A `Promise` of an array with the token objects of each text. It
    /// rejects with an `InvalidArg` error when `maxThreads` is not an integer
    /// of 1 or more, and with the error of the first text in input order
    /// that fails.
    #[napi(catch_unwind, ts_return_type = "Promise<Array<Array<Token>>>")]
    pub fn tokenize_batch_async(
        &self,
        texts: Vec<String>,
        max_threads: Option<f64>,
    ) -> AsyncTask<TokenizeBatchTask> {
        AsyncTask::new(TokenizeBatchTask::new(
            Arc::clone(&self.inner),
            texts,
            batch_threads(max_threads),
        ))
    }

    /// Tokenizes every text of `texts` as `tokenizeSurfacesBatch` does, and
    /// returns a `Promise` of the same results, as `tokenizeBatchAsync` does.
    ///
    /// # Arguments
    ///
    /// * `texts` - An array of texts.
    /// * `max_threads` - The most threads, an integer of 1 or more (default:
    ///   the parallelism the system reports).
    ///
    /// # Returns
    ///
    /// A `Promise` of an array with the surface strings of each text. It
    /// rejects as `tokenizeBatchAsync`'s does.
    #[napi(catch_unwind, ts_return_type = "Promise<Array<Array<string>>>")]
    pub fn tokenize_surfaces_batch_async(
        &self,
        texts: Vec<String>,
        max_threads: Option<f64>,
    ) -> AsyncTask<TokenizeSurfacesBatchTask> {
        AsyncTask::new(TokenizeSurfacesBatchTask::new(
            Arc::clone(&self.inner),
            texts,
            batch_threads(max_threads),
        ))
    }

    /// Tokenizes every text of `texts` as `tokenizeNbestBatch` does, and
    /// returns a `Promise` of the same results, as `tokenizeBatchAsync` does.
    ///
    /// # Arguments
    ///
    /// * `texts` - An array of texts.
    /// * `n` - Number of N-best results per text, an integer of 0 or more.
    /// * `unique` - If true, deduplicate results (default: false).
    /// * `cost_threshold` - Maximum cost difference from the best path of
    ///   each text, an integer that fits in 64 bits (default: undefined).
    /// * `max_threads` - The most threads, an integer of 1 or more (default:
    ///   the parallelism the system reports).
    ///
    /// # Returns
    ///
    /// A `Promise` of an array with the NbestResult objects of each text. It
    /// rejects with an `InvalidArg` error when `n`, `costThreshold` or
    /// `maxThreads` is not an integer in its range, and with the error of
    /// the first text in input order that fails.
    #[napi(catch_unwind, ts_return_type = "Promise<Array<Array<NbestResult>>>")]
    pub fn tokenize_nbest_batch_async(
        &self,
        texts: Vec<String>,
        n: f64,
        unique: Option<bool>,
        cost_threshold: Option<f64>,
        max_threads: Option<f64>,
    ) -> AsyncTask<TokenizeNbestBatchTask> {
        let args = (|| {
            Ok(NbestArgs {
                n: integer_arg("n", n)?,
                unique: unique.unwrap_or(false),
                cost_threshold: optional_integer_arg("costThreshold", cost_threshold)?,
                max_threads: batch_threads(max_threads)?,
            })
        })();
        AsyncTask::new(TokenizeNbestBatchTask::new(
            Arc::clone(&self.inner),
            texts,
            args,
        ))
    }
}

/// Converts the `maxThreads` argument of the batch methods, as the
/// training function checks its own.
///
/// # Arguments
///
/// * `max_threads` - The argument.
///
/// # Returns
///
/// The thread count, `None` for the default, or an `InvalidArg` error when
/// it is not an integer of 1 or more.
fn batch_threads(max_threads: Option<f64>) -> napi::Result<Option<NonZeroUsize>> {
    Ok(
        optional_integer_arg::<Positive<usize>>("maxThreads", max_threads)?
            .and_then(|Positive(n)| NonZeroUsize::new(n)),
    )
}
