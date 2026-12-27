//! Token class wrapping the Rust Token data for PHP.
//!
//! This module provides the PhpToken class that exposes morphological analysis
//! results to PHP.

use ext_php_rs::boxed::ZBox;
use ext_php_rs::prelude::*;
use ext_php_rs::types::ZendHashTable;

use lindera::token::Token;
use lindera_binding::{DependencyView, TokenView, parse_role};

use crate::convert::{int_arg, nullable_int_arg};
use crate::error::lindera_value_err;
use crate::key;

/// The bunsetsu of a token and what that bunsetsu depends on: what the
/// token filter `japanese_dependency` writes on a token.
///
/// The bunsetsu of a sentence are numbered from 0, and each of them but the
/// last depends on a later one, its head.
#[php_class]
#[php(name = "Lindera\\TokenDependency")]
#[derive(Clone)]
pub struct PhpTokenDependency {
    /// The view of the dependency, whose fields the getters return.
    view: DependencyView,
}

#[php_impl]
impl PhpTokenDependency {
    /// Makes the dependency of a token that a program makes.
    ///
    /// # Arguments
    ///
    /// * `sentence` - The number of the sentence in the text, from 0.
    /// * `bunsetsu` - The number of the bunsetsu of the token in its
    ///   sentence, from 0.
    /// * `head` - The number of the bunsetsu that one depends on, or null
    ///   for the last bunsetsu of a sentence.
    /// * `role` - What the token is in its bunsetsu: `head`, `function`,
    ///   `head_function` or `other`.
    /// * `score` - The score of the decision that attached the bunsetsu to
    ///   its head. `null` (the default) is 0.
    ///
    /// # Returns
    ///
    /// The dependency, or a `ValueError` for another role and for a number
    /// outside its range.
    pub fn __construct(
        sentence: i64,
        bunsetsu: i64,
        head: Option<i64>,
        role: String,
        score: Option<f64>,
    ) -> PhpResult<Self> {
        Ok(Self::from_view(DependencyView {
            sentence: int_arg("sentence", sentence)?,
            bunsetsu: int_arg("bunsetsu", bunsetsu)?,
            head: nullable_int_arg("head", head)?,
            role: parse_role(&role).map_err(lindera_value_err)?,
            score: score.unwrap_or(0.0),
        }))
    }

    /// Returns the number of the sentence in the text, from 0.
    #[php(getter, change_case = "snake_case")]
    pub fn sentence(&self) -> i64 {
        i64::from(self.view.sentence)
    }

    /// Returns the number of the bunsetsu of the token in its sentence,
    /// from 0.
    #[php(getter, change_case = "snake_case")]
    pub fn bunsetsu(&self) -> i64 {
        i64::from(self.view.bunsetsu)
    }

    /// Returns the number of the bunsetsu that the bunsetsu of the token
    /// depends on, or null for the last bunsetsu of a sentence.
    #[php(getter, change_case = "snake_case")]
    pub fn head(&self) -> Option<i64> {
        self.view.head.map(i64::from)
    }

    /// Returns what the token is in its bunsetsu: `head`, `function`,
    /// `head_function` or `other`.
    #[php(getter, change_case = "snake_case")]
    pub fn role(&self) -> &str {
        self.view.role()
    }

    /// Returns the score of the decision that attached the bunsetsu to its
    /// head; 0 where there was nothing to decide.
    #[php(getter, change_case = "snake_case")]
    pub fn score(&self) -> f64 {
        self.view.score
    }

    /// Returns the dependency as a plain associative array.
    ///
    /// # Returns
    ///
    /// An array with the keys `sentence`, `bunsetsu`, `head` (null for the
    /// last bunsetsu of a sentence), `role` and `score`.
    pub fn to_array(&self) -> PhpResult<ZBox<ZendHashTable>> {
        let [sentence, bunsetsu, head, role, score] = &key::DEPENDENCY;
        let mut arr = ZendHashTable::with_capacity(5);
        sentence.insert(&mut arr, self.sentence())?;
        bunsetsu.insert(&mut arr, self.bunsetsu())?;
        head.insert(&mut arr, self.head())?;
        role.insert(&mut arr, self.role())?;
        score.insert(&mut arr, self.score())?;
        Ok(arr)
    }

    /// Returns a string representation of the dependency.
    pub fn __to_string(&self) -> String {
        let head = match self.head() {
            Some(head) => head.to_string(),
            None => "null".to_string(),
        };
        format!(
            "TokenDependency(sentence={}, bunsetsu={}, head={}, role='{}', score={})",
            self.sentence(),
            self.bunsetsu(),
            head,
            self.role(),
            self.score()
        )
    }
}

impl PhpTokenDependency {
    /// Creates a `PhpTokenDependency` from a lindera-binding
    /// `DependencyView`, which it keeps.
    ///
    /// # Arguments
    ///
    /// * `view` - The dependency of a token view.
    ///
    /// # Returns
    ///
    /// A new `PhpTokenDependency` instance.
    fn from_view(view: DependencyView) -> Self {
        Self { view }
    }
}

/// Token object wrapping the Rust Token data.
///
/// Provides access to token surface form, byte positions, word ID,
/// and morphological details.
#[php_class]
#[php(name = "Lindera\\Token")]
#[derive(Clone)]
pub struct PhpToken {
    /// The view of the token: its surface and details in one string, and
    /// its other fields. The getters make PHP values from it on every read.
    view: TokenView,
}

#[php_impl]
impl PhpToken {
    /// Makes a token, for a token filter that is applied to the tokens of a
    /// program.
    ///
    /// The values are taken as they are. `TokenFilter::apply()` refuses a
    /// token that ends before its start or whose position length is 0.
    ///
    /// # Arguments
    ///
    /// * `surface` - The surface form.
    /// * `byte_start` - The start in the text, in bytes of UTF-8.
    /// * `byte_end` - The end in the text, in bytes of UTF-8.
    /// * `position` - The index of the token among the tokens of the text,
    ///   from 0.
    /// * `position_length` - The number of positions the token spans. `null`
    ///   (the default) is 1.
    /// * `word_id` - The word ID in the dictionary, which no filter reads.
    ///   `null` (the default) is 0.
    /// * `is_unknown` - Whether the word is not in the dictionary. `null`
    ///   (the default) is false.
    /// * `details` - The details, strings in the order of the schema of the
    ///   dictionary. `null` (the default) is a token without details.
    /// * `dependency` - The `TokenDependency`, which the token filter
    ///   `japanese_dependency_pair` reads.
    ///
    /// # Returns
    ///
    /// The token, or a `ValueError` for a number outside its range.
    #[allow(clippy::too_many_arguments)]
    pub fn __construct(
        surface: String,
        byte_start: i64,
        byte_end: i64,
        position: i64,
        position_length: Option<i64>,
        word_id: Option<i64>,
        is_unknown: Option<bool>,
        details: Option<Vec<String>>,
        dependency: Option<&PhpTokenDependency>,
    ) -> PhpResult<Self> {
        let details = details.unwrap_or_default();
        let mut view = TokenView::from_strings(&surface, details.iter().map(String::as_str));
        view.byte_start = int_arg("byte_start", byte_start)?;
        view.byte_end = int_arg("byte_end", byte_end)?;
        view.position = int_arg("position", position)?;
        view.position_length = nullable_int_arg("position_length", position_length)?.unwrap_or(1);
        view.word_id = nullable_int_arg("word_id", word_id)?.unwrap_or(0);
        view.is_unknown = is_unknown.unwrap_or(false);
        view.dependency = dependency.map(|dependency| dependency.view.clone());
        Ok(Self { view })
    }

    /// Returns the surface form of the token.
    ///
    /// # Returns
    ///
    /// The surface string.
    #[php(getter, change_case = "snake_case")]
    pub fn surface(&self) -> &str {
        self.view.surface()
    }

    /// Returns the start byte position in the original text.
    ///
    /// # Returns
    ///
    /// The byte start position.
    #[php(getter, change_case = "snake_case")]
    pub fn byte_start(&self) -> i64 {
        self.view.byte_start as i64
    }

    /// Returns the end byte position in the original text.
    ///
    /// # Returns
    ///
    /// The byte end position.
    #[php(getter, change_case = "snake_case")]
    pub fn byte_end(&self) -> i64 {
        self.view.byte_end as i64
    }

    /// Returns the position index of the token.
    ///
    /// # Returns
    ///
    /// The token position.
    #[php(getter, change_case = "snake_case")]
    pub fn position(&self) -> i64 {
        self.view.position as i64
    }

    /// Returns the number of positions the token spans.
    ///
    /// # Returns
    ///
    /// 1, or more for a token that a token filter made of several.
    #[php(getter, change_case = "snake_case")]
    pub fn position_length(&self) -> i64 {
        self.view.position_length as i64
    }

    /// Returns the word ID in the dictionary.
    ///
    /// # Returns
    ///
    /// The word ID.
    #[php(getter, change_case = "snake_case")]
    pub fn word_id(&self) -> i64 {
        self.view.word_id as i64
    }

    /// Returns whether this token is an unknown word.
    ///
    /// # Returns
    ///
    /// True if the token is unknown.
    #[php(getter, change_case = "snake_case")]
    pub fn is_unknown(&self) -> bool {
        self.view.is_unknown
    }

    /// Returns the morphological details of the token.
    ///
    /// # Returns
    ///
    /// A new list of detail strings.
    #[php(getter, change_case = "snake_case")]
    pub fn details(&self) -> PhpResult<ZBox<ZendHashTable>> {
        details_array(&self.view)
    }

    /// Returns the bunsetsu of the token and its head.
    ///
    /// # Returns
    ///
    /// The dependency, or null unless the token filter
    /// `japanese_dependency` ran.
    #[php(getter, change_case = "snake_case")]
    pub fn dependency(&self) -> Option<PhpTokenDependency> {
        self.view
            .dependency
            .clone()
            .map(PhpTokenDependency::from_view)
    }

    /// Returns the detail at the specified index.
    ///
    /// # Arguments
    ///
    /// * `index` - Index of the detail to retrieve, 0 or more.
    ///
    /// # Returns
    ///
    /// The detail string, null if the token has no detail at `index`, or a
    /// `ValueError` for a negative index.
    pub fn get_detail(&self, index: i64) -> PhpResult<Option<&str>> {
        let index: usize = int_arg("index", index)?;
        Ok(self.view.detail(index))
    }

    /// Returns the token as an associative array.
    ///
    /// Values keep their natural PHP types (int for the positions and word
    /// id, bool for `is_unknown`, array of string for `details`), so the
    /// result works directly with `json_encode`.
    ///
    /// # Returns
    ///
    /// An array with the keys `surface`, `byte_start`, `byte_end`,
    /// `position`, `position_length`, `word_id`, `is_unknown`, `details`,
    /// and `dependency` (null, or the array of
    /// `TokenDependency::toArray()`).
    pub fn to_array(&self) -> PhpResult<ZBox<ZendHashTable>> {
        let view = &self.view;
        let [
            surface,
            byte_start,
            byte_end,
            position,
            position_length,
            word_id,
            is_unknown,
            details,
            dependency_key,
        ] = &key::TOKEN;
        let mut arr = ZendHashTable::with_capacity(9);
        surface.insert(&mut arr, view.surface())?;
        byte_start.insert(&mut arr, view.byte_start as i64)?;
        byte_end.insert(&mut arr, view.byte_end as i64)?;
        position.insert(&mut arr, view.position as i64)?;
        position_length.insert(&mut arr, view.position_length as i64)?;
        word_id.insert(&mut arr, view.word_id as i64)?;
        is_unknown.insert(&mut arr, view.is_unknown)?;
        details.insert(&mut arr, details_array(view)?)?;
        let dependency = match self.dependency() {
            Some(dependency) => Some(dependency.to_array()?),
            None => None,
        };
        dependency_key.insert(&mut arr, dependency)?;
        Ok(arr)
    }

    /// Returns a string representation of the token.
    ///
    /// # Returns
    ///
    /// A string describing the token.
    pub fn __to_string(&self) -> String {
        let view = &self.view;
        format!(
            "Token(surface='{}', start={}, end={}, position={}, word_id={}, is_unknown={})",
            view.surface(),
            view.byte_start,
            view.byte_end,
            view.position,
            view.word_id,
            view.is_unknown
        )
    }
}

impl PhpToken {
    /// Creates a PhpToken from a Lindera Token.
    ///
    /// # Arguments
    ///
    /// * `token` - Lindera Token to convert.
    ///
    /// # Returns
    ///
    /// A new PhpToken instance.
    pub fn from_token(token: Token) -> Self {
        Self::from_view(TokenView::from_token(token))
    }

    /// Creates a PhpToken from a lindera-binding `TokenView`, which it
    /// keeps.
    ///
    /// # Arguments
    ///
    /// * `view` - Token view produced by the lindera-binding tokenizer.
    ///
    /// # Returns
    ///
    /// A new PhpToken instance.
    pub fn from_view(view: TokenView) -> Self {
        Self { view }
    }

    /// Returns the view the token keeps.
    ///
    /// # Returns
    ///
    /// The view, borrowed.
    pub fn view(&self) -> &TokenView {
        &self.view
    }
}

/// The details of a token as a new PHP list of strings.
///
/// # Arguments
///
/// * `view` - The view of the token.
///
/// # Returns
///
/// The list, or an exception if it cannot be built.
fn details_array(view: &TokenView) -> PhpResult<ZBox<ZendHashTable>> {
    let capacity = u32::try_from(view.details_len()).unwrap_or(u32::MAX);
    let mut details = ZendHashTable::with_capacity(capacity);
    for detail in view.details() {
        details
            .push(detail)
            .map_err(|e| PhpException::from_message(e.to_string()))?;
    }
    Ok(details)
}
