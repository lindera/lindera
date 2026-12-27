//! Token representation for morphological analysis results.
//!
//! This module wraps Lindera tokens for use in Ruby.

use magnus::prelude::*;
use magnus::scan_args::{get_kwargs, scan_args};
use magnus::{Error, Integer, RArray, RHash, RString, Ruby, Value, function, method};

use lindera::token::Token;
use lindera_binding::{DependencyView, TokenView, parse_role};

use crate::error::to_magnus_error;
use crate::util::{integer_arg, optional_integer_arg};

/// The bunsetsu of a token and what that bunsetsu depends on: what the
/// token filter `japanese_dependency` writes on a token.
///
/// The bunsetsu of a sentence are numbered from 0, and each of them but the
/// last depends on a later one, its head.
#[magnus::wrap(class = "Lindera::TokenDependency", free_immediately, size)]
pub struct RbTokenDependency {
    /// The view of the dependency, whose fields the methods return.
    view: DependencyView,
}

impl RbTokenDependency {
    /// Makes the dependency of a token that a program makes:
    /// `TokenDependency.new(sentence, bunsetsu, head, role, score = 0.0)`.
    ///
    /// # Arguments
    ///
    /// * `ruby` - Ruby runtime handle (passed by magnus, not by the caller).
    /// * `args` - The Ruby arguments:
    ///   * `sentence` - The number of the sentence in the text, from 0.
    ///   * `bunsetsu` - The number of the bunsetsu of the token in its
    ///     sentence, from 0.
    ///   * `head` - The number of the bunsetsu that one depends on, or `nil`
    ///     for the last bunsetsu of a sentence.
    ///   * `role` - What the token is in its bunsetsu: `head`, `function`,
    ///     `head_function` or `other`.
    ///   * `score` - The score of the decision that attached the bunsetsu to
    ///     its head.
    ///
    /// # Returns
    ///
    /// The dependency, a `RuntimeError` for another role, a `RangeError` for
    /// a number outside its range, an `ArgumentError` for a wrong number of
    /// arguments, or a `TypeError` for a value of another type.
    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let args = scan_args::<
            (Integer, Integer, Option<Integer>, String),
            (Option<f64>,),
            (),
            (),
            (),
            (),
        >(args)?;
        let (sentence, bunsetsu, head, role) = args.required;
        let (score,) = args.optional;
        Ok(Self::from_view(DependencyView {
            sentence: integer_arg(ruby, "sentence", sentence)?,
            bunsetsu: integer_arg(ruby, "bunsetsu", bunsetsu)?,
            head: optional_integer_arg(ruby, "head", head)?,
            role: parse_role(&role).map_err(|err| to_magnus_error(ruby, err.to_string()))?,
            score: score.unwrap_or(0.0),
        }))
    }

    /// Creates an `RbTokenDependency` from a lindera-binding
    /// `DependencyView`, which it keeps.
    ///
    /// # Arguments
    ///
    /// * `view` - The dependency of a token view.
    ///
    /// # Returns
    ///
    /// A new `RbTokenDependency` instance.
    fn from_view(view: DependencyView) -> Self {
        Self { view }
    }

    /// Returns the number of the sentence in the text, from 0.
    fn sentence(&self) -> u32 {
        self.view.sentence
    }

    /// Returns the number of the bunsetsu of the token in its sentence,
    /// from 0.
    fn bunsetsu(&self) -> u32 {
        self.view.bunsetsu
    }

    /// Returns the number of the bunsetsu that the bunsetsu of the token
    /// depends on, or nil for the last bunsetsu of a sentence.
    fn head(&self) -> Option<u32> {
        self.view.head
    }

    /// Returns what the token is in its bunsetsu: `head`, `function`,
    /// `head_function` or `other`.
    fn role(&self) -> &'static str {
        self.view.role()
    }

    /// Returns the score of the decision that attached the bunsetsu to its
    /// head; 0 where there was nothing to decide.
    fn score(&self) -> f64 {
        self.view.score
    }

    /// Returns the dependency as a plain Hash.
    ///
    /// # Returns
    ///
    /// A Hash with the symbol keys `:sentence`, `:bunsetsu`, `:head` (nil
    /// for the last bunsetsu of a sentence), `:role` and `:score`.
    fn to_hash(ruby: &Ruby, rb_self: &Self) -> Result<RHash, Error> {
        let hash = ruby.hash_new();
        hash.aset(ruby.sym_new("sentence"), rb_self.sentence())?;
        hash.aset(ruby.sym_new("bunsetsu"), rb_self.bunsetsu())?;
        hash.aset(ruby.sym_new("head"), rb_self.head())?;
        hash.aset(ruby.sym_new("role"), rb_self.role())?;
        hash.aset(ruby.sym_new("score"), rb_self.score())?;
        Ok(hash)
    }

    /// Returns the inspect representation of the dependency.
    fn inspect(&self) -> String {
        let head = match self.head() {
            Some(head) => head.to_string(),
            None => "nil".to_string(),
        };
        format!(
            "#<Lindera::TokenDependency sentence={}, bunsetsu={}, head={}, role='{}', score={}>",
            self.sentence(),
            self.bunsetsu(),
            head,
            self.role(),
            self.score()
        )
    }
}

/// Token object wrapping the Rust Token data.
///
/// This class provides access to token fields and details.
#[magnus::wrap(class = "Lindera::Token", free_immediately, size)]
pub struct RbToken {
    /// The view of the token: its surface and details in one string, and
    /// its other fields. The methods make Ruby values from it on every call.
    view: TokenView,
}

impl RbToken {
    /// Makes a token, for a token filter that is applied to the tokens of a
    /// program: `Token.new(surface, byte_start, byte_end, position,
    /// position_length: 1, word_id: 0, is_unknown: false, details: nil,
    /// dependency: nil)`.
    ///
    /// The values are taken as they are. `TokenFilter#apply` refuses a token
    /// that ends before its start or whose position length is 0.
    ///
    /// # Arguments
    ///
    /// * `ruby` - Ruby runtime handle (passed by magnus, not by the caller).
    /// * `args` - The Ruby arguments:
    ///   * `surface` - The surface form.
    ///   * `byte_start` - The start in the text, in bytes of UTF-8.
    ///   * `byte_end` - The end in the text, in bytes of UTF-8.
    ///   * `position` - The index of the token among the tokens of the text,
    ///     from 0.
    ///   * `position_length:` - The number of positions the token spans.
    ///   * `word_id:` - The word ID in the dictionary. No filter reads it.
    ///   * `is_unknown:` - Whether the word is not in the dictionary.
    ///   * `details:` - The details, in the order of the schema of the
    ///     dictionary; `nil` for a token without details.
    ///   * `dependency:` - The `TokenDependency`, which the token filter
    ///     `japanese_dependency_pair` reads.
    ///
    /// # Returns
    ///
    /// The token, a `RangeError` for a number outside its range, an
    /// `ArgumentError` for a wrong number of arguments or an unknown
    /// keyword, or a `TypeError` for a value of another type.
    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let args = scan_args::<(String, Integer, Integer, Integer), (), (), (), RHash, ()>(args)?;
        let (surface, byte_start, byte_end, position) = args.required;
        let keywords = get_kwargs::<
            _,
            (),
            (
                Option<Integer>,
                Option<Integer>,
                Option<bool>,
                Option<Option<Vec<String>>>,
                Option<Option<&RbTokenDependency>>,
            ),
            (),
        >(
            args.keywords,
            &[],
            &[
                "position_length",
                "word_id",
                "is_unknown",
                "details",
                "dependency",
            ],
        )?;
        let (position_length, word_id, is_unknown, details, dependency) = keywords.optional;

        let details = details.flatten().unwrap_or_default();
        let mut view = TokenView::from_strings(&surface, details.iter().map(String::as_str));
        view.byte_start = integer_arg(ruby, "byte_start", byte_start)?;
        view.byte_end = integer_arg(ruby, "byte_end", byte_end)?;
        view.position = integer_arg(ruby, "position", position)?;
        view.position_length =
            optional_integer_arg(ruby, "position_length", position_length)?.unwrap_or(1);
        view.word_id = optional_integer_arg(ruby, "word_id", word_id)?.unwrap_or(0);
        view.is_unknown = is_unknown.unwrap_or(false);
        view.dependency = dependency
            .flatten()
            .map(|dependency| dependency.view.clone());
        Ok(Self { view })
    }

    /// Creates a new `RbToken` from a Lindera `Token`.
    ///
    /// # Arguments
    ///
    /// * `token` - Lindera token to convert.
    ///
    /// # Returns
    ///
    /// A new `RbToken` instance.
    pub fn from_token(token: Token) -> Self {
        Self::from_view(TokenView::from_token(token))
    }

    /// Creates a new `RbToken` from a lindera-binding `TokenView`, which it
    /// keeps.
    ///
    /// # Arguments
    ///
    /// * `view` - Token view produced by the lindera-binding tokenizer.
    ///
    /// # Returns
    ///
    /// A new `RbToken` instance.
    pub fn from_view(view: TokenView) -> Self {
        Self { view }
    }

    /// Returns the view the token keeps.
    pub fn view(&self) -> &TokenView {
        &self.view
    }

    /// Returns the surface form of the token.
    ///
    /// # Arguments
    ///
    /// * `ruby` - Ruby runtime handle (passed by magnus, not by the caller).
    /// * `rb_self` - The token.
    ///
    /// # Returns
    ///
    /// A new String.
    fn surface(ruby: &Ruby, rb_self: &Self) -> RString {
        ruby.str_new(rb_self.view.surface())
    }

    /// Returns the start byte position.
    fn byte_start(&self) -> usize {
        self.view.byte_start
    }

    /// Returns the end byte position.
    fn byte_end(&self) -> usize {
        self.view.byte_end
    }

    /// Returns the position index.
    fn position(&self) -> usize {
        self.view.position
    }

    /// Returns the number of positions the token spans: 1, or more for a
    /// token that a token filter made of several.
    fn position_length(&self) -> usize {
        self.view.position_length
    }

    /// Returns the word ID.
    fn word_id(&self) -> u32 {
        self.view.word_id
    }

    /// Returns whether this token is an unknown word.
    fn is_unknown(&self) -> bool {
        self.view.is_unknown
    }

    /// Returns the morphological details of the token.
    ///
    /// # Arguments
    ///
    /// * `ruby` - Ruby runtime handle (passed by magnus, not by the caller).
    /// * `rb_self` - The token.
    ///
    /// # Returns
    ///
    /// A new Array of new Strings, or a Magnus `Error` if it cannot be
    /// built.
    fn details(ruby: &Ruby, rb_self: &Self) -> Result<RArray, Error> {
        details_array(ruby, &rb_self.view)
    }

    /// Returns the bunsetsu of the token and its head, or nil unless the
    /// token filter `japanese_dependency` ran.
    fn dependency(&self) -> Option<RbTokenDependency> {
        self.view
            .dependency
            .clone()
            .map(RbTokenDependency::from_view)
    }

    /// Returns the detail at the specified index.
    ///
    /// # Arguments
    ///
    /// * `ruby` - Ruby runtime handle (passed by magnus, not by the caller).
    /// * `rb_self` - The token.
    /// * `index` - Index of the detail to retrieve, 0 or more.
    ///
    /// # Returns
    ///
    /// The detail string if found, nil if the index is past the last detail,
    /// or a `RangeError` for an index that is negative or larger than a
    /// `usize` holds.
    fn get_detail(ruby: &Ruby, rb_self: &Self, index: Integer) -> Result<Option<RString>, Error> {
        let index: usize = integer_arg(ruby, "index", index)?;
        Ok(rb_self
            .view
            .detail(index)
            .map(|detail| ruby.str_new(detail)))
    }

    /// Returns the token as a plain Hash keyed by Symbols.
    ///
    /// Values keep their natural Ruby types (Integer for the positions and
    /// word id, true/false for `:is_unknown`, Array of String for
    /// `:details`), so the result works directly with `JSON.generate`.
    ///
    /// # Returns
    ///
    /// A Hash with the keys `:surface`, `:byte_start`, `:byte_end`,
    /// `:position`, `:position_length`, `:word_id`, `:is_unknown`,
    /// `:details`, and `:dependency` (nil, or the Hash of
    /// `TokenDependency#to_h`), or a Magnus `Error` if the Hash cannot be
    /// built.
    fn to_hash(ruby: &Ruby, rb_self: &Self) -> Result<RHash, Error> {
        let view = &rb_self.view;
        let hash = ruby.hash_new();
        hash.aset(ruby.sym_new("surface"), view.surface())?;
        hash.aset(ruby.sym_new("byte_start"), view.byte_start)?;
        hash.aset(ruby.sym_new("byte_end"), view.byte_end)?;
        hash.aset(ruby.sym_new("position"), view.position)?;
        hash.aset(ruby.sym_new("position_length"), view.position_length)?;
        hash.aset(ruby.sym_new("word_id"), view.word_id)?;
        hash.aset(ruby.sym_new("is_unknown"), view.is_unknown)?;
        hash.aset(ruby.sym_new("details"), details_array(ruby, view)?)?;
        match rb_self.dependency() {
            Some(dependency) => hash.aset(
                ruby.sym_new("dependency"),
                RbTokenDependency::to_hash(ruby, &dependency)?,
            )?,
            None => hash.aset(ruby.sym_new("dependency"), ruby.qnil())?,
        }
        Ok(hash)
    }

    /// Returns the string representation of the token.
    ///
    /// # Arguments
    ///
    /// * `ruby` - Ruby runtime handle (passed by magnus, not by the caller).
    /// * `rb_self` - The token.
    ///
    /// # Returns
    ///
    /// The surface, a new String.
    fn to_s(ruby: &Ruby, rb_self: &Self) -> RString {
        ruby.str_new(rb_self.view.surface())
    }

    /// Returns the inspect representation of the token.
    fn inspect(&self) -> String {
        let view = &self.view;
        format!(
            "#<Lindera::Token surface='{}', start={}, end={}, position={}, word_id={}, unknown={}>",
            view.surface(),
            view.byte_start,
            view.byte_end,
            view.position,
            view.word_id,
            view.is_unknown
        )
    }
}

/// The details of a token as a new Array of new Strings.
///
/// # Arguments
///
/// * `ruby` - Ruby runtime handle.
/// * `view` - The view of the token.
///
/// # Returns
///
/// The Array, or a Magnus `Error` if it cannot be built.
fn details_array(ruby: &Ruby, view: &TokenView) -> Result<RArray, Error> {
    let details = ruby.ary_new_capa(view.details_len());
    for detail in view.details() {
        details.push(ruby.str_new(detail))?;
    }
    Ok(details)
}

/// Makes the Token objects of one text into an array.
///
/// # Arguments
///
/// * `ruby` - Ruby runtime handle.
/// * `views` - The tokens of the text.
///
/// # Returns
///
/// The array of Token objects.
pub fn token_array(ruby: &Ruby, views: Vec<TokenView>) -> Result<RArray, Error> {
    let arr = ruby.ary_new_capa(views.len());
    for view in views {
        arr.push(ruby.into_value(RbToken::from_view(view)))?;
    }
    Ok(arr)
}

/// Defines the Token and TokenDependency classes in the given Ruby module.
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
    let token_class = module.define_class("Token", ruby.class_object())?;
    token_class.define_singleton_method("new", function!(RbToken::new, -1))?;
    token_class.define_method("surface", method!(RbToken::surface, 0))?;
    token_class.define_method("byte_start", method!(RbToken::byte_start, 0))?;
    token_class.define_method("byte_end", method!(RbToken::byte_end, 0))?;
    token_class.define_method("position", method!(RbToken::position, 0))?;
    token_class.define_method("position_length", method!(RbToken::position_length, 0))?;
    token_class.define_method("word_id", method!(RbToken::word_id, 0))?;
    token_class.define_method("unknown?", method!(RbToken::is_unknown, 0))?;
    token_class.define_method("details", method!(RbToken::details, 0))?;
    token_class.define_method("get_detail", method!(RbToken::get_detail, 1))?;
    token_class.define_method("to_hash", method!(RbToken::to_hash, 0))?;
    token_class.define_method("to_h", method!(RbToken::to_hash, 0))?;

    token_class.define_method("dependency", method!(RbToken::dependency, 0))?;
    token_class.define_method("to_s", method!(RbToken::to_s, 0))?;
    token_class.define_method("inspect", method!(RbToken::inspect, 0))?;

    let dependency_class = module.define_class("TokenDependency", ruby.class_object())?;
    dependency_class.define_singleton_method("new", function!(RbTokenDependency::new, -1))?;
    dependency_class.define_method("sentence", method!(RbTokenDependency::sentence, 0))?;
    dependency_class.define_method("bunsetsu", method!(RbTokenDependency::bunsetsu, 0))?;
    dependency_class.define_method("head", method!(RbTokenDependency::head, 0))?;
    dependency_class.define_method("role", method!(RbTokenDependency::role, 0))?;
    dependency_class.define_method("score", method!(RbTokenDependency::score, 0))?;
    dependency_class.define_method("to_hash", method!(RbTokenDependency::to_hash, 0))?;
    dependency_class.define_method("to_h", method!(RbTokenDependency::to_hash, 0))?;
    dependency_class.define_method("inspect", method!(RbTokenDependency::inspect, 0))?;

    Ok(())
}
