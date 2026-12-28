//! Tokenizer implementation for morphological analysis.
//!
//! This module provides a builder pattern for creating tokenizers and the tokenizer itself.
//! The build-flow orchestration is delegated to
//! [`lindera_binding::CoreTokenizerBuilder`] / [`lindera_binding::CoreTokenizer`];
//! this module only adds the magnus wrappers and the Ruby-hash conversion.

use std::cell::RefCell;
use std::num::NonZeroUsize;
use std::path::Path;

use magnus::prelude::*;
use magnus::scan_args::{get_kwargs, scan_args};
use magnus::typed_data::Obj;
use magnus::{Error, Integer, RArray, RHash, Ruby, Value, function, method};

use lindera_binding::argument::Positive;
use lindera_binding::{CoreTokenizer, CoreTokenizerBuilder};

use crate::character_filter::RbCharacterFilter;
use crate::dictionary::{RbDictionary, RbUserDictionary};
use crate::error::to_magnus_error;
use crate::mode::RbMode;
use crate::token::token_array;
use crate::token_filter::RbTokenFilter;
use crate::util::{
    NameOr, filter_args, integer_arg, no_filter_args, optional_integer_arg, rb_hash_to_json,
    rb_value_to_json,
};

/// Builder for creating a `Tokenizer` with custom configuration.
///
/// The builder pattern allows for fluent configuration of tokenizer parameters:
/// the methods that change the configuration return the builder itself.
/// Uses `RefCell` for interior mutability since Magnus `method!` requires `&self`.
#[magnus::wrap(class = "Lindera::TokenizerBuilder", free_immediately, size)]
pub struct RbTokenizerBuilder {
    /// Inner lindera-binding tokenizer builder (wrapped in RefCell for interior mutability).
    inner: RefCell<CoreTokenizerBuilder>,
}

impl RbTokenizerBuilder {
    /// Creates a new `RbTokenizerBuilder` with the default configuration, or with that of
    /// the file that the environment variable `LINDERA_CONFIG_FILE` names. A
    /// library should use `from_config`, which does not read the environment.
    ///
    /// # Returns
    ///
    /// A new `RbTokenizerBuilder` instance.
    fn new() -> Result<Self, Error> {
        let ruby = Ruby::get().expect("Ruby runtime not initialized");
        let inner =
            CoreTokenizerBuilder::new().map_err(|err| to_magnus_error(&ruby, err.to_string()))?;
        Ok(Self {
            inner: RefCell::new(inner),
        })
    }

    /// Loads configuration from a file.
    ///
    /// # Arguments
    ///
    /// * `file_path` - Path to the configuration file.
    ///
    /// # Returns
    ///
    /// A new `RbTokenizerBuilder` with the loaded configuration.
    fn from_file(file_path: String) -> Result<Self, Error> {
        let ruby = Ruby::get().expect("Ruby runtime not initialized");
        let inner = CoreTokenizerBuilder::from_file(Path::new(&file_path))
            .map_err(|err| to_magnus_error(&ruby, err.to_string()))?;
        Ok(Self {
            inner: RefCell::new(inner),
        })
    }

    /// Creates a builder from a configuration, without reading the
    /// environment.
    ///
    /// # Arguments
    ///
    /// * `ruby` - Ruby runtime handle (passed by magnus, not by the caller).
    /// * `config` - A hash with what a configuration file holds:
    ///   `segmenter`, `character_filters` and `token_filters`, each of which
    ///   can be left out. An empty hash is a builder without settings.
    ///
    /// # Returns
    ///
    /// A new `RbTokenizerBuilder`, a `TypeError` for another value than a
    /// hash and for something inside it that has no JSON form (such as a
    /// Symbol), or a `RuntimeError` for a `segmenter` that is not one.
    fn from_config(ruby: &Ruby, config: RHash) -> Result<Self, Error> {
        let config = rb_hash_to_json(ruby, config)?;
        let inner = CoreTokenizerBuilder::from_config(config)
            .map_err(|err| to_magnus_error(ruby, err.to_string()))?;
        Ok(Self {
            inner: RefCell::new(inner),
        })
    }

    /// Sets the tokenization mode.
    ///
    /// Ruby signature: `set_mode(mode)`. magnus raises a `TypeError` for a
    /// `mode` that is not a `Lindera::Mode`.
    ///
    /// # Arguments
    ///
    /// * `rb_self` - The builder.
    /// * `mode` - The `Lindera::Mode`, with its penalty for decompose mode.
    ///
    /// # Returns
    ///
    /// The builder.
    fn set_mode(rb_self: Obj<Self>, mode: &RbMode) -> Obj<Self> {
        rb_self.inner.borrow_mut().set_mode(mode.as_lindera());
        rb_self
    }

    /// Sets the dictionary, in place of the one set before.
    ///
    /// # Arguments
    ///
    /// * `rb_self` - The builder.
    /// * `path` - Path to the dictionary directory, or a loaded
    ///   `Dictionary`. Another value raises a `TypeError`.
    ///
    /// # Returns
    ///
    /// The builder.
    fn set_dictionary(rb_self: Obj<Self>, path: NameOr<RbDictionary>) -> Obj<Self> {
        let mut inner = rb_self.inner.borrow_mut();
        match path {
            NameOr::Name(path) => inner.set_dictionary(&path),
            NameOr::Object(dictionary) => inner.set_dictionary_instance(dictionary.inner.clone()),
        };
        rb_self
    }

    /// Sets the user dictionary, in place of the one set before.
    ///
    /// # Arguments
    ///
    /// * `rb_self` - The builder.
    /// * `uri` - URI to the user dictionary, or a loaded `UserDictionary`.
    ///   Another value raises a `TypeError`.
    ///
    /// # Returns
    ///
    /// The builder.
    fn set_user_dictionary(rb_self: Obj<Self>, uri: NameOr<RbUserDictionary>) -> Obj<Self> {
        let mut inner = rb_self.inner.borrow_mut();
        match uri {
            NameOr::Name(uri) => inner.set_user_dictionary(&uri),
            NameOr::Object(user_dictionary) => {
                inner.set_user_dictionary_instance(user_dictionary.inner.clone())
            }
        };
        rb_self
    }

    /// Sets whether to keep whitespace in tokenization results.
    ///
    /// Kept whitespace also stays in the lattice, so the other tokens can
    /// differ from those of the default output, which skips whitespace as
    /// MeCab does.
    ///
    /// # Arguments
    ///
    /// * `rb_self` - The builder.
    /// * `keep_whitespace` - If true, whitespace tokens will be included.
    ///
    /// # Returns
    ///
    /// The builder.
    fn set_keep_whitespace(rb_self: Obj<Self>, keep_whitespace: bool) -> Obj<Self> {
        rb_self
            .inner
            .borrow_mut()
            .set_keep_whitespace(keep_whitespace);
        rb_self
    }

    /// Sets whether whitespace is skipped in the lattice, with the same
    /// meaning as `segmenter.skip_whitespace` in a YAML config.
    ///
    /// `true` skips whitespace, so the words on either side connect directly,
    /// as MeCab does; `false` keeps whitespace in the lattice as a node of
    /// its own, as before v7 (it is still dropped from the output); `nil`
    /// goes back to the default of the dictionary's `metadata.json`
    /// (skipping, except with SudachiDict). No effect while whitespace tokens
    /// are kept (`set_keep_whitespace(true)`).
    ///
    /// # Arguments
    ///
    /// * `rb_self` - The builder.
    /// * `skip_whitespace` - The setting, or `nil` for the dictionary's
    ///   default. Any other value counts by Ruby truthiness, as for
    ///   `set_keep_whitespace`.
    ///
    /// # Returns
    ///
    /// The builder.
    fn set_skip_whitespace(rb_self: Obj<Self>, skip_whitespace: Option<bool>) -> Obj<Self> {
        rb_self
            .inner
            .borrow_mut()
            .set_skip_whitespace(skip_whitespace);
        rb_self
    }

    /// Sets the break characters, with the same meaning as
    /// `segmenter.break_characters` in a YAML config.
    ///
    /// Each character of the string is a break character: no unknown word,
    /// nor, in decompose mode, any system-dictionary word, crosses a
    /// boundary between a break character and another character. An empty
    /// string turns the rule off, which gives MeCab's segmentation; `nil`
    /// goes back to the default, `・`.
    ///
    /// # Arguments
    ///
    /// * `rb_self` - The builder.
    /// * `break_characters` - The break characters, or `nil` for the
    ///   default. A value that is not a string raises a `TypeError`.
    ///
    /// # Returns
    ///
    /// The builder.
    fn set_break_characters(rb_self: Obj<Self>, break_characters: Option<String>) -> Obj<Self> {
        rb_self
            .inner
            .borrow_mut()
            .set_break_characters(break_characters.as_deref());
        rb_self
    }

    /// Sets the left-space penalty (Korean), with the same meaning as
    /// `segmenter.space_penalty` in a YAML config.
    ///
    /// `nil` restores the default (the rules the dictionary ships, if any;
    /// ko-dic ships mecab-ko-dic's), `false` turns the penalty off, `true`
    /// requires the dictionary's rules (`build` then fails for a dictionary
    /// that ships none), and a hash such as
    /// `{ 'rules' => [{ 'pos' => ['JKS'], 'cost' => 6000 }] }` applies those
    /// rules instead.
    ///
    /// # Arguments
    ///
    /// * `ruby` - Ruby runtime handle.
    /// * `rb_self` - The builder.
    /// * `value` - `nil`, `true`, `false`, or a hash with string keys holding `"rules"`.
    ///
    /// # Returns
    ///
    /// The builder, a `TypeError` when `value` holds something that
    /// cannot be converted to JSON (such as a Symbol or a non-finite Float),
    /// or a `RuntimeError` when it converts but is not one of the forms
    /// above.
    fn set_space_penalty(
        ruby: &Ruby,
        rb_self: Obj<Self>,
        value: Value,
    ) -> Result<Obj<Self>, Error> {
        let setting = rb_value_to_json(ruby, value)?;
        rb_self
            .inner
            .borrow_mut()
            .set_space_penalty(&setting)
            .map_err(|err| to_magnus_error(ruby, err.to_string()))?;
        Ok(rb_self)
    }

    /// Appends a character filter to the filter pipeline:
    /// `append_character_filter(kind, args = nil)`.
    ///
    /// # Arguments
    ///
    /// * `ruby` - Ruby runtime handle (passed by magnus, not by the caller).
    /// * `rb_self` - The builder.
    /// * `args` - The Ruby arguments:
    ///   * `kind` - Type of character filter to add, or a `CharacterFilter`.
    ///   * `args` - Optional hash of filter arguments, only with a type.
    ///
    /// # Returns
    ///
    /// The builder, a `TypeError` for a `kind` of another type and for a
    /// value of `args` that cannot be converted, or an `ArgumentError` for
    /// arguments next to a `CharacterFilter` and for a wrong number of
    /// arguments.
    fn append_character_filter(
        ruby: &Ruby,
        rb_self: Obj<Self>,
        args: &[Value],
    ) -> Result<Obj<Self>, Error> {
        let args =
            scan_args::<(NameOr<RbCharacterFilter>,), (Option<Option<RHash>>,), (), (), (), ()>(
                args,
            )?;
        let (kind,) = args.required;
        let (filter_arguments,) = args.optional;
        let filter_arguments = filter_arguments.flatten();
        match kind {
            NameOr::Name(kind) => {
                let filter_arguments = filter_args(ruby, filter_arguments)?;
                rb_self
                    .inner
                    .borrow_mut()
                    .append_character_filter(&kind, &filter_arguments);
            }
            NameOr::Object(filter) => {
                no_filter_args(ruby, filter_arguments)?;
                rb_self
                    .inner
                    .borrow_mut()
                    .append_character_filter_instance(filter.inner.instance());
            }
        }
        Ok(rb_self)
    }

    /// Appends a token filter to the filter pipeline:
    /// `append_token_filter(kind, args = nil)`.
    ///
    /// # Arguments
    ///
    /// * `ruby` - Ruby runtime handle (passed by magnus, not by the caller).
    /// * `rb_self` - The builder.
    /// * `args` - The Ruby arguments:
    ///   * `kind` - Type of token filter to add, or a `TokenFilter`.
    ///   * `args` - Optional hash of filter arguments, only with a type.
    ///
    /// # Returns
    ///
    /// The builder, a `TypeError` for a `kind` of another type and for a
    /// value of `args` that cannot be converted, or an `ArgumentError` for
    /// arguments next to a `TokenFilter` and for a wrong number of
    /// arguments.
    fn append_token_filter(
        ruby: &Ruby,
        rb_self: Obj<Self>,
        args: &[Value],
    ) -> Result<Obj<Self>, Error> {
        let args =
            scan_args::<(NameOr<RbTokenFilter>,), (Option<Option<RHash>>,), (), (), (), ()>(args)?;
        let (kind,) = args.required;
        let (filter_arguments,) = args.optional;
        let filter_arguments = filter_arguments.flatten();
        match kind {
            NameOr::Name(kind) => {
                let filter_arguments = filter_args(ruby, filter_arguments)?;
                rb_self
                    .inner
                    .borrow_mut()
                    .append_token_filter(&kind, &filter_arguments);
            }
            NameOr::Object(filter) => {
                no_filter_args(ruby, filter_arguments)?;
                rb_self
                    .inner
                    .borrow_mut()
                    .append_token_filter_instance(filter.inner.instance());
            }
        }
        Ok(rb_self)
    }

    /// Builds the tokenizer with the configured settings.
    ///
    /// # Returns
    ///
    /// A configured `RbTokenizer` instance.
    fn build(&self) -> Result<RbTokenizer, Error> {
        let ruby = Ruby::get().expect("Ruby runtime not initialized");
        let inner = self
            .inner
            .borrow()
            .build()
            .map_err(|err| to_magnus_error(&ruby, err.to_string()))?;
        Ok(RbTokenizer { inner })
    }
}

/// Tokenizer for performing morphological analysis.
///
/// The tokenizer processes text and returns tokens with their morphological features.
#[magnus::wrap(class = "Lindera::Tokenizer", free_immediately, size)]
pub struct RbTokenizer {
    /// Inner lindera-binding tokenizer.
    inner: CoreTokenizer,
}

/// Creates a new tokenizer with the given dictionary and mode.
///
/// Ruby signature: `Tokenizer.new(dictionary, mode = nil, user_dictionary = nil,
/// space_penalty: nil)`.
///
/// # Arguments
///
/// * `args` - The Ruby arguments:
///   * `dictionary` - Dictionary to use.
///   * `mode` - The `Lindera::Mode`, as `TokenizerBuilder#set_mode` takes
///     it. `nil` or omitted means normal mode.
///   * `user_dictionary` - Optional user dictionary.
///   * `space_penalty:` - The left-space penalty, in the forms
///     `TokenizerBuilder#set_space_penalty` accepts. `nil` or omitted keeps
///     the rules the dictionary ships.
///
/// # Returns
///
/// A new `RbTokenizer` instance, an `ArgumentError` for a wrong number of
/// arguments or an unknown keyword, a `TypeError` for a `mode` that is not a
/// `Lindera::Mode`, the errors `set_space_penalty` and `build` raise for an
/// invalid space-penalty setting, or a `RuntimeError` for a user dictionary
/// with a context ID outside the dictionary's connection matrix.
fn tokenizer_new(args: &[Value]) -> Result<RbTokenizer, Error> {
    let ruby = Ruby::get().expect("Ruby runtime not initialized");
    let args = scan_args::<
        (&RbDictionary,),
        (Option<Option<&RbMode>>, Option<Option<&RbUserDictionary>>),
        (),
        (),
        RHash,
        (),
    >(args)?;
    let (dictionary,) = args.required;
    let (mode, user_dictionary) = args.optional;
    let keywords =
        get_kwargs::<_, (), (Option<Value>,), ()>(args.keywords, &[], &["space_penalty"])?;
    let (space_penalty,) = keywords.optional;

    let mode = mode.flatten().map_or(lindera::mode::Mode::Normal, |mode| {
        mode.as_lindera().clone()
    });
    let user_dictionary = user_dictionary.flatten();
    let space_penalty = match space_penalty {
        Some(value) => rb_value_to_json(&ruby, value)?,
        None => serde_json::Value::Null,
    };

    let dict = dictionary.inner.clone();
    let user_dict = user_dictionary.map(|d| d.inner.clone());

    let inner =
        CoreTokenizer::from_segmenter_with_space_penalty(mode, dict, user_dict, &space_penalty)
            .map_err(|err| to_magnus_error(&ruby, err.to_string()))?;

    Ok(RbTokenizer { inner })
}

impl RbTokenizer {
    /// Tokenizes the given text.
    ///
    /// # Arguments
    ///
    /// * `text` - Text to tokenize.
    ///
    /// # Returns
    ///
    /// An array of Token objects.
    fn tokenize(&self, text: String) -> Result<RArray, Error> {
        let ruby = Ruby::get().expect("Ruby runtime not initialized");
        let views = self
            .inner
            .tokenize(&text)
            .map_err(|err| to_magnus_error(&ruby, err.to_string()))?;

        token_array(&ruby, views)
    }

    /// Tokenizes the given text and returns only the token surfaces.
    ///
    /// This is the fast path for wakati-style use: no Token objects are
    /// created and no morphological details are loaded, so it is
    /// significantly faster than `tokenize` when only the surface strings
    /// are needed. The surfaces equal `tokenize(text).map(&:surface)`.
    ///
    /// # Arguments
    ///
    /// * `text` - Text to tokenize.
    ///
    /// # Returns
    ///
    /// An array of surface strings, in reading order.
    fn tokenize_surfaces(&self, text: String) -> Result<RArray, Error> {
        let ruby = Ruby::get().expect("Ruby runtime not initialized");
        let views = self
            .inner
            .tokenize_surfaces(&text)
            .map_err(|err| to_magnus_error(&ruby, err.to_string()))?;

        let arr = ruby.ary_new_capa(views.len());
        for view in views {
            arr.push(view.surface)?;
        }
        Ok(arr)
    }

    /// Tokenizes the given text and returns N-best results.
    ///
    /// # Arguments
    ///
    /// * `ruby` - Ruby runtime handle (passed by magnus, not by the caller).
    /// * `rb_self` - The tokenizer.
    /// * `text` - Text to tokenize.
    /// * `n` - Number of N-best results, 0 or more.
    /// * `unique` - Whether to deduplicate results (default: false).
    /// * `cost_threshold` - Optional cost threshold, a 64-bit integer.
    ///
    /// # Returns
    ///
    /// An array of [tokens, cost] pairs, or a `RangeError` for an `n` or a
    /// `cost_threshold` outside its range.
    fn tokenize_nbest(
        ruby: &Ruby,
        rb_self: &Self,
        text: String,
        n: Integer,
        unique: Option<bool>,
        cost_threshold: Option<Integer>,
    ) -> Result<RArray, Error> {
        let n = integer_arg(ruby, "n", n)?;
        let cost_threshold = optional_integer_arg(ruby, "cost_threshold", cost_threshold)?;
        let results = rb_self
            .inner
            .tokenize_nbest(&text, n, unique.unwrap_or(false), cost_threshold)
            .map_err(|err| to_magnus_error(ruby, err.to_string()))?;

        let rb_results = ruby.ary_new_capa(results.len());
        for (views, cost) in results {
            let pair = ruby.ary_new_capa(2);
            pair.push(token_array(ruby, views)?)?;
            pair.push(cost)?;
            rb_results.push(pair)?;
        }

        Ok(rb_results)
    }

    /// Tokenizes every text of `texts`, each as `tokenize` does, on up to
    /// `max_threads` threads, and returns their tokens in the order of
    /// `texts`: `tokenize_batch(texts, max_threads = nil)`.
    ///
    /// The tokenization runs on several threads while the call holds the
    /// GVL, so other Ruby threads wait for it. The results are the same for
    /// every number of threads.
    ///
    /// # Arguments
    ///
    /// * `ruby` - Ruby runtime handle (passed by magnus, not by the caller).
    /// * `rb_self` - The tokenizer.
    /// * `args` - `texts`, an array of strings, and `max_threads`, an
    ///   integer of 1 or more, or `nil` (the default) for the number of
    ///   CPUs.
    ///
    /// # Returns
    ///
    /// An array with the Token objects of each text, an `ArgumentError` for
    /// a wrong number of arguments, a `TypeError` for `texts` that is not an
    /// array of strings, a `RangeError` for a `max_threads` outside its
    /// range, or a `RuntimeError` for the first text, in the order of
    /// `texts`, whose tokenization fails.
    fn tokenize_batch(ruby: &Ruby, rb_self: &Self, args: &[Value]) -> Result<RArray, Error> {
        let args = scan_args::<(Vec<String>,), (Option<Option<Integer>>,), (), (), (), ()>(args)?;
        let (texts,) = args.required;
        let (max_threads,) = args.optional;
        let max_threads = batch_threads(ruby, max_threads.flatten())?;
        let batch = rb_self
            .inner
            .tokenize_batch(&texts, max_threads)
            .map_err(|err| to_magnus_error(ruby, err.to_string()))?;

        let rb_batch = ruby.ary_new_capa(batch.len());
        for views in batch {
            rb_batch.push(token_array(ruby, views)?)?;
        }
        Ok(rb_batch)
    }

    /// Tokenizes every text of `texts` as `tokenize_surfaces` does, on up to
    /// `max_threads` threads, as `tokenize_batch` does:
    /// `tokenize_surfaces_batch(texts, max_threads = nil)`.
    ///
    /// # Arguments
    ///
    /// * `ruby` - Ruby runtime handle (passed by magnus, not by the caller).
    /// * `rb_self` - The tokenizer.
    /// * `args` - `texts` and `max_threads`, as `tokenize_batch` takes them.
    ///
    /// # Returns
    ///
    /// An array with the surface strings of each text, or the errors
    /// `tokenize_batch` raises.
    fn tokenize_surfaces_batch(
        ruby: &Ruby,
        rb_self: &Self,
        args: &[Value],
    ) -> Result<RArray, Error> {
        let args = scan_args::<(Vec<String>,), (Option<Option<Integer>>,), (), (), (), ()>(args)?;
        let (texts,) = args.required;
        let (max_threads,) = args.optional;
        let max_threads = batch_threads(ruby, max_threads.flatten())?;
        let batch = rb_self
            .inner
            .tokenize_surfaces_batch(&texts, max_threads)
            .map_err(|err| to_magnus_error(ruby, err.to_string()))?;

        let rb_batch = ruby.ary_new_capa(batch.len());
        for views in batch {
            let surfaces = ruby.ary_new_capa(views.len());
            for view in views {
                surfaces.push(view.surface)?;
            }
            rb_batch.push(surfaces)?;
        }
        Ok(rb_batch)
    }

    /// Tokenizes every text of `texts` as `tokenize_nbest` does, on up to
    /// `max_threads` threads, as `tokenize_batch` does:
    /// `tokenize_nbest_batch(texts, n, unique, cost_threshold, max_threads = nil)`.
    ///
    /// # Arguments
    ///
    /// * `ruby` - Ruby runtime handle (passed by magnus, not by the caller).
    /// * `rb_self` - The tokenizer.
    /// * `args` - `texts`; `n`, `unique` and `cost_threshold`, as
    ///   `tokenize_nbest` takes them; and `max_threads`, as
    ///   `tokenize_batch` takes it.
    ///
    /// # Returns
    ///
    /// An array with the [tokens, cost] pairs of each text, a `RangeError`
    /// for an `n`, a `cost_threshold` or a `max_threads` outside its range,
    /// or the other errors `tokenize_batch` raises.
    fn tokenize_nbest_batch(ruby: &Ruby, rb_self: &Self, args: &[Value]) -> Result<RArray, Error> {
        let args = scan_args::<
            (Vec<String>, Integer, Option<bool>, Option<Integer>),
            (Option<Option<Integer>>,),
            (),
            (),
            (),
            (),
        >(args)?;
        let (texts, n, unique, cost_threshold) = args.required;
        let (max_threads,) = args.optional;
        let n = integer_arg(ruby, "n", n)?;
        let cost_threshold = optional_integer_arg(ruby, "cost_threshold", cost_threshold)?;
        let max_threads = batch_threads(ruby, max_threads.flatten())?;
        let batch = rb_self
            .inner
            .tokenize_nbest_batch(
                &texts,
                n,
                unique.unwrap_or(false),
                cost_threshold,
                max_threads,
            )
            .map_err(|err| to_magnus_error(ruby, err.to_string()))?;

        let rb_batch = ruby.ary_new_capa(batch.len());
        for results in batch {
            let rb_results = ruby.ary_new_capa(results.len());
            for (views, cost) in results {
                let pair = ruby.ary_new_capa(2);
                pair.push(token_array(ruby, views)?)?;
                pair.push(cost)?;
                rb_results.push(pair)?;
            }
            rb_batch.push(rb_results)?;
        }
        Ok(rb_batch)
    }
}

/// Converts the `max_threads` argument of the batch methods, as `train`
/// checks its own.
///
/// # Arguments
///
/// * `ruby` - Ruby runtime handle.
/// * `max_threads` - The argument, `None` for `nil` or omitted.
///
/// # Returns
///
/// The thread count, `None` for the default, or a `RangeError` when it is
/// not an integer of 1 or more.
fn batch_threads(ruby: &Ruby, max_threads: Option<Integer>) -> Result<Option<NonZeroUsize>, Error> {
    let max_threads: Option<Positive<usize>> =
        optional_integer_arg(ruby, "max_threads", max_threads)?;
    Ok(max_threads.and_then(|Positive(n)| NonZeroUsize::new(n)))
}

/// Defines TokenizerBuilder and Tokenizer classes in the given Ruby module.
///
/// # Arguments
///
/// * `ruby` - Ruby runtime handle.
/// * `module` - Parent Ruby module.
///
/// # Returns
///
/// `Ok(())` on success, or a Magnus `Error` on failure.
pub fn define(ruby: &Ruby, module: &magnus::RModule) -> Result<(), Error> {
    let builder_class = module.define_class("TokenizerBuilder", ruby.class_object())?;
    builder_class.define_singleton_method("new", function!(RbTokenizerBuilder::new, 0))?;
    builder_class
        .define_singleton_method("from_file", function!(RbTokenizerBuilder::from_file, 1))?;
    builder_class
        .define_singleton_method("from_config", function!(RbTokenizerBuilder::from_config, 1))?;
    builder_class.define_method("set_mode", method!(RbTokenizerBuilder::set_mode, 1))?;
    builder_class.define_method(
        "set_dictionary",
        method!(RbTokenizerBuilder::set_dictionary, 1),
    )?;
    builder_class.define_method(
        "set_user_dictionary",
        method!(RbTokenizerBuilder::set_user_dictionary, 1),
    )?;
    builder_class.define_method(
        "set_keep_whitespace",
        method!(RbTokenizerBuilder::set_keep_whitespace, 1),
    )?;
    builder_class.define_method(
        "set_skip_whitespace",
        method!(RbTokenizerBuilder::set_skip_whitespace, 1),
    )?;
    builder_class.define_method(
        "set_break_characters",
        method!(RbTokenizerBuilder::set_break_characters, 1),
    )?;
    builder_class.define_method(
        "set_space_penalty",
        method!(RbTokenizerBuilder::set_space_penalty, 1),
    )?;
    builder_class.define_method(
        "append_character_filter",
        method!(RbTokenizerBuilder::append_character_filter, -1),
    )?;
    builder_class.define_method(
        "append_token_filter",
        method!(RbTokenizerBuilder::append_token_filter, -1),
    )?;
    builder_class.define_method("build", method!(RbTokenizerBuilder::build, 0))?;

    let tokenizer_class = module.define_class("Tokenizer", ruby.class_object())?;
    tokenizer_class.define_singleton_method("new", function!(tokenizer_new, -1))?;
    tokenizer_class.define_method("tokenize", method!(RbTokenizer::tokenize, 1))?;
    tokenizer_class.define_method(
        "tokenize_surfaces",
        method!(RbTokenizer::tokenize_surfaces, 1),
    )?;
    tokenizer_class.define_method("tokenize_nbest", method!(RbTokenizer::tokenize_nbest, 4))?;
    tokenizer_class.define_method("tokenize_batch", method!(RbTokenizer::tokenize_batch, -1))?;
    tokenizer_class.define_method(
        "tokenize_surfaces_batch",
        method!(RbTokenizer::tokenize_surfaces_batch, -1),
    )?;
    tokenizer_class.define_method(
        "tokenize_nbest_batch",
        method!(RbTokenizer::tokenize_nbest_batch, -1),
    )?;

    Ok(())
}
