//! The token filter that turns the dependencies of a text into pairs of words.
//!
//! A **dependency pair** is one dependency written as a term: the head word
//! of a bunsetsu (文節) with the head word of the bunsetsu it depends on,
//! such as `頭痛>治す` for 頭痛を治す. An index of the pairs of its documents
//! lets a search prefer the documents that state the relation of a query
//! over the ones that only have its words.
//!
//! The filter reads what the token filter `japanese_dependency` wrote on the
//! tokens ([`Token::dependency`]), so it goes after that filter. It replaces
//! the tokens of a text with one token for each bunsetsu that depends on
//! another: nothing of the text itself is left, so the pairs go to a field
//! of their own, next to the field of the text.
//!
//! # The pairs
//!
//! The tokens with the same sentence and bunsetsu are a bunsetsu. Its
//! **word** is the base form of its head word, read as the token filter
//! `japanese_base_form` reads it, so that 治す and 治さ give the same pair.
//! Its **particle** is the surface of its function word, when that word is a
//! particle (助詞). The filter has two forms ([`PairForm`]):
//!
//! | `form` | A pair | Example |
//! | --- | --- | --- |
//! | `word` (the default) | `<word>><head word>` | `頭痛>治す` |
//! | `word_particle` | `<word>/<particle>><head word>` | `頭痛/を>治す` |
//!
//! With `word_particle`, a bunsetsu without a particle gives no pair. A
//! pair without a particle does not tell the roles apart (犬が人を噛んだ and
//! 人が犬を噛んだ have the same), and one with a particle does: two filters,
//! one of each form, for two fields let a search weigh them differently.
//!
//! No pair is made for a bunsetsu that depends on nothing (the last of a
//! sentence), for a bunsetsu without a head word (one of symbols alone), or
//! when the bunsetsu it depends on has no head word. A text that has a pair
//! twice gives it twice. The separators `>` and `/` are written as they
//! are, also when a word holds one of them.
//!
//! # Compound nouns
//!
//! The head word of a compound noun is its last noun: 台風5号が gives 号, and
//! 東西銀行 and 南北銀行 both give 銀行. The argument `compound`
//! ([`PairCompound`]) makes the word of a bunsetsu its **compound**: the
//! surfaces, joined, of the nouns in a row that hold its head word.
//!
//! | `compound` | The word is the compound | 東西銀行の新宿支店が開業した。 |
//! | --- | --- | --- |
//! | `none` (the default) | nowhere | `銀行>支店` and `支店>開業` |
//! | `dependent` | in the dependent, left of `>` | `東西銀行>支店` and `新宿支店>開業` |
//! | `both` | on both sides | `東西銀行>新宿支店` and `新宿支店>開業` |
//!
//! A noun is a token whose part of speech is 名詞, or 接尾辞,名詞的 in UniDic,
//! and whose surface has a letter or a digit: IPADIC tags an unknown symbol
//! as a noun. A bunsetsu where a verb follows the head word is a predicate
//! and keeps its head word: 現行犯逮捕した gives 逮捕. A head word alone, and a
//! head word that is no noun, give the base form as without the argument. A
//! compound is made of surfaces and has no base form.
//!
//! The argument `compound_number` ([`PairCompoundNumber`]) says what becomes
//! of the numbers a compound begins with. `keep` (the default) leaves them:
//! 7議席. With `drop_leading`, a compound that begins with a number loses
//! all up to its last number, and the counter right after that number: 議席,
//! and 容疑者 for 3容疑者. What is then left without its head word gives the
//! head word, as 35歳 gives 歳 and 2014年7月11日 gives 日. 台風5号 does not
//! begin with a number and stays.
//!
//! # The tokens
//!
//! A pair token is the token of the head word of the dependent bunsetsu,
//! changed in four ways: its surface is the pair; its bytes go from the
//! start of the dependent bunsetsu to the end of the bunsetsu it depends on;
//! its position is its number among the pairs, from 0; and its position
//! length is 1. The details, the word ID and the dependency of that token
//! stay: the part of speech is the one of the word, and the `score` of the
//! dependency tells how sure the analysis was.
//!
//! # Without dependencies
//!
//! A token without a dependency is an error: the filter is not after
//! `japanese_dependency`. No token at all gives no token.
//!
//! # Examples
//!
//! ```no_run
//! use lindera_analysis::token_filter::japanese_dependency_pair::{
//!     JapaneseDependencyPairTokenFilter, PairForm,
//! };
//! use lindera_analysis::token_filter::{BoxTokenFilter, TokenFilterLoader};
//! use lindera_analysis::tokenizer::Tokenizer;
//! use lindera_segmenter::dictionary::load_dictionary;
//! use lindera_segmenter::mode::Mode;
//! use lindera_segmenter::segmenter::Segmenter;
//! use serde_json::json;
//!
//! let dictionary = load_dictionary("/path/to/lindera-ipadic")?;
//! let mut tokenizer = Tokenizer::new(Segmenter::new(Mode::Normal, dictionary, None));
//! // `japanese_dependency`, by its name: it is in a build with the feature
//! // `dependency`, and refused with an error in a build without it.
//! let dependency =
//!     TokenFilterLoader::load_from_value("japanese_dependency", &json!({ "model": "ipadic.model" }))?;
//! tokenizer.append_token_filter(dependency);
//! let pairs = JapaneseDependencyPairTokenFilter::new(PairForm::Word);
//! tokenizer.append_token_filter(BoxTokenFilter::from(pairs));
//!
//! // 頭痛>治す and 治す>薬
//! for token in tokenizer.tokenize("頭痛を治す薬。")? {
//!     println!("{}", token.surface);
//! }
//! # Ok::<(), lindera_segmenter::error::LinderaError>(())
//! ```
//!
//! This filter itself is in every build: it reads the tokens, and needs no
//! model.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::str::FromStr;

use serde_json::Value;

use crate::token_filter::TokenFilter;
use crate::token_filter::japanese_base_form::base_form;
use lindera_segmenter::LinderaResult;
use lindera_segmenter::config::{Takes, check_arguments};
use lindera_segmenter::error::{LinderaError, LinderaErrorKind};
use lindera_segmenter::token::{BunsetsuRole, Token};

pub const JAPANESE_DEPENDENCY_PAIR_TOKEN_FILTER_NAME: &str = "japanese_dependency_pair";

pub type JapaneseDependencyPairTokenFilterConfig = Value;

/// The part of speech, in its first level, of a particle. It is the same
/// in IPADIC and in the UniDic dictionaries.
const PARTICLE: &str = "助詞";

/// The part of speech, in its first level, of a noun. It is the same in
/// IPADIC and in the UniDic dictionaries.
const NOUN: &str = "名詞";

/// The part of speech, in its first level, of a verb. It is the same in
/// IPADIC and in the UniDic dictionaries.
const VERB: &str = "動詞";

/// The first two levels of the part of speech of a nominal suffix of the
/// UniDic dictionaries (権 of 出場権). IPADIC has it among the nouns.
const NOMINAL_SUFFIX: [&str; 2] = ["接尾辞", "名詞的"];

/// The second level of the part of speech of a number: IPADIC, and the
/// UniDic dictionaries.
const NUMBERS: [&str; 2] = ["数", "数詞"];

/// The second level of the part of speech of a suffix among the nouns of
/// IPADIC.
const SUFFIX: &str = "接尾";

/// The third level of the part of speech of a counter: a suffix of IPADIC
/// or of the UniDic dictionaries (歳), and a noun of the UniDic dictionaries
/// that can count (号).
const COUNTER: &str = "助数詞";
const CAN_COUNT: &str = "助数詞可能";

/// The form of the pairs a filter gives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PairForm {
    /// `<word>><head word>`, such as `頭痛>治す`.
    #[default]
    Word,
    /// `<word>/<particle>><head word>`, such as `頭痛/を>治す`. A bunsetsu
    /// without a particle gives no pair.
    WordParticle,
}

impl PairForm {
    /// Returns the name of the form in a configuration.
    pub fn as_str(&self) -> &'static str {
        match self {
            PairForm::Word => "word",
            PairForm::WordParticle => "word_particle",
        }
    }
}

impl FromStr for PairForm {
    type Err = LinderaError;

    fn from_str(form: &str) -> Result<Self, Self::Err> {
        match form {
            "word" => Ok(PairForm::Word),
            "word_particle" => Ok(PairForm::WordParticle),
            _ => Err(LinderaErrorKind::Args.with_error(anyhow::anyhow!(
                "{JAPANESE_DEPENDENCY_PAIR_TOKEN_FILTER_NAME}: unknown form {form:?}; \
                 it is \"word\" or \"word_particle\""
            ))),
        }
    }
}

/// Where the word of a pair is the compound noun of its bunsetsu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PairCompound {
    /// Nowhere: the word is the head word, such as `銀行>支店` for
    /// 東西銀行の新宿支店.
    #[default]
    None,
    /// In the dependent, left of `>`: `東西銀行>支店`.
    Dependent,
    /// On both sides: `東西銀行>新宿支店`.
    Both,
}

impl PairCompound {
    /// Returns the name of the value in a configuration.
    pub fn as_str(&self) -> &'static str {
        match self {
            PairCompound::None => "none",
            PairCompound::Dependent => "dependent",
            PairCompound::Both => "both",
        }
    }
}

impl FromStr for PairCompound {
    type Err = LinderaError;

    fn from_str(compound: &str) -> Result<Self, Self::Err> {
        match compound {
            "none" => Ok(PairCompound::None),
            "dependent" => Ok(PairCompound::Dependent),
            "both" => Ok(PairCompound::Both),
            _ => Err(LinderaErrorKind::Args.with_error(anyhow::anyhow!(
                "{JAPANESE_DEPENDENCY_PAIR_TOKEN_FILTER_NAME}: unknown compound {compound:?}; \
                 it is \"none\", \"dependent\" or \"both\""
            ))),
        }
    }
}

/// What becomes of the numbers a compound noun begins with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PairCompoundNumber {
    /// They stay: 7議席.
    #[default]
    Keep,
    /// A compound that begins with a number loses all up to its last
    /// number, and the counter right after that number: 議席.
    DropLeading,
}

impl PairCompoundNumber {
    /// Returns the name of the value in a configuration.
    pub fn as_str(&self) -> &'static str {
        match self {
            PairCompoundNumber::Keep => "keep",
            PairCompoundNumber::DropLeading => "drop_leading",
        }
    }
}

impl FromStr for PairCompoundNumber {
    type Err = LinderaError;

    fn from_str(number: &str) -> Result<Self, Self::Err> {
        match number {
            "keep" => Ok(PairCompoundNumber::Keep),
            "drop_leading" => Ok(PairCompoundNumber::DropLeading),
            _ => Err(LinderaErrorKind::Args.with_error(anyhow::anyhow!(
                "{JAPANESE_DEPENDENCY_PAIR_TOKEN_FILTER_NAME}: unknown compound_number \
                 {number:?}; it is \"keep\" or \"drop_leading\""
            ))),
        }
    }
}

/// Replace the tokens of a text with its dependency pairs.
///
/// See the [module](self) for what a pair is, what a pair token holds, and
/// where the filter goes.
#[derive(Clone, Debug, Default)]
pub struct JapaneseDependencyPairTokenFilter {
    /// The form of the pairs.
    form: PairForm,
    /// Where the word of a pair is a compound noun.
    compound: PairCompound,
    /// What becomes of the numbers a compound noun begins with.
    compound_number: PairCompoundNumber,
}

impl JapaneseDependencyPairTokenFilter {
    /// Makes the filter, whose words are head words.
    ///
    /// # Arguments
    ///
    /// * `form` - The form of the pairs.
    ///
    /// # Returns
    ///
    /// The filter.
    pub fn new(form: PairForm) -> Self {
        Self {
            form,
            compound: PairCompound::default(),
            compound_number: PairCompoundNumber::default(),
        }
    }

    /// Sets where the word of a pair is a compound noun.
    ///
    /// # Arguments
    ///
    /// * `compound` - Nowhere, in the dependent, or on both sides.
    ///
    /// # Returns
    ///
    /// The filter.
    pub fn with_compound(mut self, compound: PairCompound) -> Self {
        self.compound = compound;
        self
    }

    /// Sets what becomes of the numbers a compound noun begins with.
    ///
    /// # Arguments
    ///
    /// * `compound_number` - Whether they stay.
    ///
    /// # Returns
    ///
    /// The filter.
    pub fn with_compound_number(mut self, compound_number: PairCompoundNumber) -> Self {
        self.compound_number = compound_number;
        self
    }

    /// Makes the filter from its configuration.
    ///
    /// # Arguments
    ///
    /// * `config` - The arguments of the filter: `form`, which is `"word"`
    ///   (when it is not given) or `"word_particle"`; `compound`, which is
    ///   `"none"` (when it is not given), `"dependent"` or `"both"`; and
    ///   `compound_number`, which is `"keep"` (when it is not given) or
    ///   `"drop_leading"`.
    ///
    /// # Returns
    ///
    /// The filter, or an error for an argument that is not a string or not
    /// one of its names.
    pub fn from_config(config: &JapaneseDependencyPairTokenFilterConfig) -> LinderaResult<Self> {
        check_arguments(
            "token filter",
            JAPANESE_DEPENDENCY_PAIR_TOKEN_FILTER_NAME,
            config,
            &[
                ("form", Takes::CheckedByReader),
                ("compound", Takes::CheckedByReader),
                ("compound_number", Takes::CheckedByReader),
            ],
        )?;

        Ok(Self::new(argument(config, "form")?)
            .with_compound(argument(config, "compound")?)
            .with_compound_number(argument(config, "compound_number")?))
    }

    /// Returns the form of the pairs.
    pub fn form(&self) -> PairForm {
        self.form
    }

    /// Returns where the word of a pair is a compound noun.
    pub fn compound(&self) -> PairCompound {
        self.compound
    }

    /// Returns what becomes of the numbers a compound noun begins with.
    pub fn compound_number(&self) -> PairCompoundNumber {
        self.compound_number
    }
}

/// Reads an argument of the filter that is one of a set of names.
///
/// # Arguments
///
/// * `config` - The arguments of the filter.
/// * `name` - The name of the argument.
///
/// # Returns
///
/// The value of the argument, its default when it is not given, or an error
/// for a value that is not a string or not one of the names.
fn argument<T>(config: &JapaneseDependencyPairTokenFilterConfig, name: &str) -> LinderaResult<T>
where
    T: Default + FromStr<Err = LinderaError>,
{
    match config.get(name) {
        None => Ok(T::default()),
        Some(value) => {
            let value = value.as_str().ok_or_else(|| {
                LinderaErrorKind::Deserialize.with_error(anyhow::anyhow!(
                    "{JAPANESE_DEPENDENCY_PAIR_TOKEN_FILTER_NAME}: {name} is not a string"
                ))
            })?;
            T::from_str(value)
        }
    }
}

/// What a token is in a compound noun.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Noun {
    /// A number: 5, 2014.
    Number,
    /// A counter: 歳, 年, and in the UniDic dictionaries 号.
    Counter,
    /// Any other noun, and a nominal suffix.
    Other,
}

/// Whether a level of the part of speech of a token is one of some names.
///
/// # Arguments
///
/// * `token` - The token. Its details are loaded when they are not yet.
/// * `level` - The level of the part of speech, from 0.
/// * `names` - The names.
///
/// # Returns
///
/// `true` when the token has that level and it is one of the names.
fn is_tagged(token: &mut Token<'_>, level: usize, names: &[&str]) -> bool {
    token
        .get_detail(level)
        .is_some_and(|tag| names.contains(&tag))
}

/// What a token is in a compound noun, when it can be part of one.
///
/// # Arguments
///
/// * `token` - The token. Its details are loaded when they are not yet.
///
/// # Returns
///
/// `None` for a token that is no noun and no nominal suffix, and for one
/// whose surface has no letter and no digit: IPADIC tags an unknown symbol,
/// a half-width bracket for one, as a noun.
fn noun(token: &mut Token<'_>) -> Option<Noun> {
    if !token.surface.chars().any(char::is_alphanumeric) {
        return None;
    }
    if is_tagged(token, 0, &[NOUN]) {
        if is_tagged(token, 1, &NUMBERS) {
            Some(Noun::Number)
        } else if (is_tagged(token, 1, &[SUFFIX]) && is_tagged(token, 2, &[COUNTER]))
            || is_tagged(token, 2, &[CAN_COUNT])
        {
            Some(Noun::Counter)
        } else {
            Some(Noun::Other)
        }
    } else if is_tagged(token, 0, &NOMINAL_SUFFIX[..1]) && is_tagged(token, 1, &NOMINAL_SUFFIX[1..])
    {
        if is_tagged(token, 2, &[COUNTER]) {
            Some(Noun::Counter)
        } else {
            Some(Noun::Other)
        }
    } else {
        None
    }
}

/// What a pair needs of a bunsetsu.
struct Bunsetsu {
    /// Where its first token starts, in bytes.
    byte_start: usize,
    /// Where its last token ends, in bytes.
    byte_end: usize,
    /// The bunsetsu of its sentence that it depends on.
    head: Option<u32>,
    /// The index of the token of its head word, and the base form of that
    /// word.
    word: Option<(usize, String)>,
    /// The surface of its function word, when that is a particle.
    particle: Option<String>,
    /// The nouns in a row that end at the last token read, when the head
    /// word is not among them yet.
    before: Vec<(String, Noun)>,
    /// The nouns in a row that hold the head word: empty when the head word
    /// is no noun.
    nouns: Vec<(String, Noun)>,
    /// The place of the head word among `nouns`.
    head_at: usize,
    /// Whether a token that is no noun came after the head word.
    closed: bool,
    /// Whether a verb follows the head word: the bunsetsu is a predicate.
    verbal: bool,
}

impl Bunsetsu {
    /// The compound noun of the bunsetsu.
    ///
    /// # Arguments
    ///
    /// * `number` - What becomes of the numbers it begins with.
    ///
    /// # Returns
    ///
    /// The surfaces, joined, of the nouns in a row that hold the head word;
    /// `None` when the bunsetsu is a predicate, and when what is left is
    /// the head word alone or does not hold it: the word is then the base
    /// form of the head word.
    fn compound(&self, number: PairCompoundNumber) -> Option<String> {
        if self.verbal {
            return None;
        }
        let mut start = 0;
        if number == PairCompoundNumber::DropLeading
            && self.nouns.first().is_some_and(|one| one.1 == Noun::Number)
        {
            // All up to the last number, and the counter right after it.
            // Not each number with its counter: IPADIC tags 月 of 7月 as a
            // common noun, which would leave 月11日 of 2014年7月11日.
            let last = self
                .nouns
                .iter()
                .rposition(|one| one.1 == Noun::Number)
                .unwrap_or(0);
            start = last + 1;
            if self
                .nouns
                .get(start)
                .is_some_and(|one| one.1 == Noun::Counter)
            {
                start += 1;
            }
        }
        if start > self.head_at || self.nouns.len() - start < 2 {
            return None;
        }
        Some(
            self.nouns[start..]
                .iter()
                .map(|one| one.0.as_str())
                .collect(),
        )
    }
}

impl TokenFilter for JapaneseDependencyPairTokenFilter {
    fn name(&self) -> &'static str {
        JAPANESE_DEPENDENCY_PAIR_TOKEN_FILTER_NAME
    }

    /// Replaces the tokens with the pairs of their dependencies.
    ///
    /// # Arguments
    ///
    /// * `tokens` - The tokens of a text, with the dependencies that
    ///   `japanese_dependency` wrote.
    ///
    /// # Returns
    ///
    /// `Ok(())`, or an error when a token has no dependency. No token is
    /// changed when there is an error.
    fn apply(&self, tokens: &mut Vec<Token<'_>>) -> LinderaResult<()> {
        // The bunsetsu, by the number of their sentence and their number in
        // it: the order of the text.
        let mut bunsetsu: BTreeMap<(u32, u32), Bunsetsu> = BTreeMap::new();
        let compounds = self.compound != PairCompound::None;
        for (index, token) in tokens.iter_mut().enumerate() {
            let Some(dependency) = token.dependency().cloned() else {
                return Err(LinderaErrorKind::Args.with_error(anyhow::anyhow!(
                    "{JAPANESE_DEPENDENCY_PAIR_TOKEN_FILTER_NAME}: token {index} ({:?}) has no \
                     dependency; put the token filter japanese_dependency before this one",
                    token.surface
                )));
            };
            let one = bunsetsu
                .entry((dependency.sentence, dependency.bunsetsu))
                .or_insert(Bunsetsu {
                    byte_start: token.byte_start,
                    byte_end: token.byte_end,
                    head: dependency.head,
                    word: None,
                    particle: None,
                    before: Vec::new(),
                    nouns: Vec::new(),
                    head_at: 0,
                    closed: false,
                    verbal: false,
                });
            one.byte_end = token.byte_end;
            // The nouns in a row around the head word, for a compound.
            let part = if compounds { noun(token) } else { None };
            if compounds {
                match part {
                    // After the head word, in its row.
                    Some(part) if one.word.is_some() && !one.closed => {
                        if !one.nouns.is_empty() {
                            one.nouns.push((token.surface.to_string(), part));
                        }
                    }
                    Some(part) => one.before.push((token.surface.to_string(), part)),
                    None => {
                        one.before.clear();
                        if one.word.is_some() {
                            one.closed = true;
                            one.verbal |= is_tagged(token, 0, &[VERB]);
                        }
                    }
                }
            }
            match dependency.role {
                BunsetsuRole::Head | BunsetsuRole::HeadAndFunction => {
                    let word = base_form(token).unwrap_or_else(|| token.surface.to_string());
                    one.word = Some((index, word));
                    // The row of the head word: the nouns before it and
                    // itself, or nothing when it is no noun.
                    one.nouns = std::mem::take(&mut one.before);
                    one.head_at = one.nouns.len().saturating_sub(1);
                    one.closed = part.is_none();
                    one.verbal = false;
                }
                BunsetsuRole::Function => {
                    if token.get_detail(0) == Some(PARTICLE) {
                        one.particle = Some(token.surface.to_string());
                    }
                }
                BunsetsuRole::Other => {}
            }
        }

        // The pairs: the token each is made from, its surface and its bytes.
        let mut pairs = Vec::new();
        for (&(sentence, _), one) in &bunsetsu {
            let Some(head) = one.head.and_then(|head| bunsetsu.get(&(sentence, head))) else {
                continue;
            };
            let (Some((index, word)), Some((_, head_word))) = (&one.word, &head.word) else {
                continue;
            };
            let compound = match self.compound {
                PairCompound::None => None,
                PairCompound::Dependent | PairCompound::Both => one.compound(self.compound_number),
            };
            let word = compound.as_ref().unwrap_or(word);
            let head_compound = match self.compound {
                PairCompound::None | PairCompound::Dependent => None,
                PairCompound::Both => head.compound(self.compound_number),
            };
            let head_word = head_compound.as_ref().unwrap_or(head_word);
            let surface = match (self.form, &one.particle) {
                (PairForm::Word, _) => format!("{word}>{head_word}"),
                (PairForm::WordParticle, Some(particle)) => {
                    format!("{word}/{particle}>{head_word}")
                }
                (PairForm::WordParticle, None) => continue,
            };
            pairs.push((*index, surface, one.byte_start, head.byte_end));
        }

        // A head word belongs to one bunsetsu, and a bunsetsu gives one pair
        // at most, so each token is taken once.
        let mut words: Vec<Option<Token<'_>>> =
            std::mem::take(tokens).into_iter().map(Some).collect();
        for (position, (index, surface, byte_start, byte_end)) in pairs.into_iter().enumerate() {
            let Some(mut token) = words[index].take() else {
                continue;
            };
            token.surface = Cow::Owned(surface);
            token.byte_start = byte_start;
            token.byte_end = byte_end;
            token.position = position;
            token.position_length = 1;
            tokens.push(token);
        }
        Ok(())
    }
}

#[cfg(test)]
mod form_tests {
    use std::str::FromStr;

    use serde_json::json;

    use super::*;

    #[test]
    fn the_form_is_read_from_its_name_and_no_other() {
        assert_eq!(PairForm::from_str("word").unwrap(), PairForm::Word);
        assert_eq!(
            PairForm::from_str("word_particle").unwrap(),
            PairForm::WordParticle
        );
        for form in [PairForm::Word, PairForm::WordParticle] {
            assert_eq!(PairForm::from_str(form.as_str()).unwrap(), form);
        }
        let error = PairForm::from_str("particle").unwrap_err().to_string();
        assert!(error.contains("unknown form \"particle\""), "{error}");
    }

    #[test]
    fn a_configuration_without_a_form_gives_the_word_form() {
        let filter = JapaneseDependencyPairTokenFilter::from_config(&json!({})).unwrap();
        assert_eq!(filter.form(), PairForm::Word);
        let filter = JapaneseDependencyPairTokenFilter::from_config(&Value::Null).unwrap();
        assert_eq!(filter.form(), PairForm::Word);
    }

    #[test]
    fn a_configuration_names_the_form() {
        let filter =
            JapaneseDependencyPairTokenFilter::from_config(&json!({ "form": "word_particle" }))
                .unwrap();
        assert_eq!(filter.form(), PairForm::WordParticle);
        let filter =
            JapaneseDependencyPairTokenFilter::from_config(&json!({ "form": "word" })).unwrap();
        assert_eq!(filter.form(), PairForm::Word);
    }

    #[test]
    fn a_form_that_is_not_one_of_the_two_is_refused() {
        let error = JapaneseDependencyPairTokenFilter::from_config(&json!({ "form": "both" }))
            .unwrap_err()
            .to_string();
        assert!(error.contains("unknown form \"both\""), "{error}");
        let error = JapaneseDependencyPairTokenFilter::from_config(&json!({ "form": 1 }))
            .unwrap_err()
            .to_string();
        assert!(error.contains("form is not a string"), "{error}");
    }

    #[test]
    fn the_compound_and_its_numbers_are_read_from_their_names_and_no_other() {
        let compounds = [
            ("none", PairCompound::None),
            ("dependent", PairCompound::Dependent),
            ("both", PairCompound::Both),
        ];
        for (name, compound) in compounds {
            assert_eq!(PairCompound::from_str(name).unwrap(), compound);
            assert_eq!(compound.as_str(), name);
        }
        let error = PairCompound::from_str("left").unwrap_err().to_string();
        assert!(error.contains("unknown compound \"left\""), "{error}");

        let numbers = [
            ("keep", PairCompoundNumber::Keep),
            ("drop_leading", PairCompoundNumber::DropLeading),
        ];
        for (name, number) in numbers {
            assert_eq!(PairCompoundNumber::from_str(name).unwrap(), number);
            assert_eq!(number.as_str(), name);
        }
        let error = PairCompoundNumber::from_str("drop")
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("unknown compound_number \"drop\""),
            "{error}"
        );
    }

    #[test]
    fn a_configuration_without_a_compound_gives_head_words_and_keeps_the_numbers() {
        for config in [json!({}), Value::Null, json!({ "form": "word_particle" })] {
            let filter = JapaneseDependencyPairTokenFilter::from_config(&config).unwrap();
            assert_eq!(filter.compound(), PairCompound::None);
            assert_eq!(filter.compound_number(), PairCompoundNumber::Keep);
        }
        let filter = JapaneseDependencyPairTokenFilter::new(PairForm::Word);
        assert_eq!(filter.compound(), PairCompound::None);
        assert_eq!(filter.compound_number(), PairCompoundNumber::Keep);
    }

    #[test]
    fn a_configuration_names_the_compound_and_its_numbers() {
        let filter = JapaneseDependencyPairTokenFilter::from_config(
            &json!({ "compound": "dependent", "compound_number": "drop_leading" }),
        )
        .unwrap();
        assert_eq!(filter.form(), PairForm::Word);
        assert_eq!(filter.compound(), PairCompound::Dependent);
        assert_eq!(filter.compound_number(), PairCompoundNumber::DropLeading);

        let filter = JapaneseDependencyPairTokenFilter::from_config(
            &json!({ "form": "word_particle", "compound": "both" }),
        )
        .unwrap();
        assert_eq!(filter.form(), PairForm::WordParticle);
        assert_eq!(filter.compound(), PairCompound::Both);
        assert_eq!(filter.compound_number(), PairCompoundNumber::Keep);
    }

    #[test]
    fn a_compound_or_a_number_that_is_no_name_is_refused() {
        let refused = [
            (json!({ "compound": "left" }), "unknown compound \"left\""),
            (json!({ "compound": true }), "compound is not a string"),
            (
                json!({ "compound_number": "drop" }),
                "unknown compound_number \"drop\"",
            ),
            (
                json!({ "compound_number": 1 }),
                "compound_number is not a string",
            ),
        ];
        for (config, message) in refused {
            let error = JapaneseDependencyPairTokenFilter::from_config(&config)
                .unwrap_err()
                .to_string();
            assert!(error.contains(message), "{config}: {error}");
        }
    }
}

#[cfg(all(test, feature = "embed-ipadic"))]
mod tests {
    use lindera_segmenter::dictionary::load_dictionary;
    use lindera_segmenter::mode::Mode;
    use lindera_segmenter::segmenter::Segmenter;
    use lindera_segmenter::token::{BunsetsuRole, Token, TokenDependency};
    use serde_json::json;

    use super::*;
    use crate::token_filter::TokenFilterLoader;
    use crate::tokenizer::Tokenizer;

    use BunsetsuRole::{Function, Head, HeadAndFunction, Other};

    /// A tokenizer of IPADIC without a filter.
    fn tokenizer() -> Tokenizer {
        let dictionary = load_dictionary("embedded://ipadic").unwrap();
        Tokenizer::new(Segmenter::new(Mode::Normal, dictionary, None))
    }

    /// The tokens of a text, with the dependencies written by hand: for each
    /// token, its surface (checked against the tokenizer), its sentence, its
    /// bunsetsu, the head of that bunsetsu and its role.
    fn analyzed<'a>(
        tokenizer: &'a Tokenizer,
        text: &'a str,
        dependencies: &[(&str, u32, u32, Option<u32>, BunsetsuRole)],
    ) -> Vec<Token<'a>> {
        let mut tokens = tokenizer.tokenize(text).unwrap();
        let surfaces: Vec<&str> = tokens.iter().map(|token| token.surface.as_ref()).collect();
        let expected: Vec<&str> = dependencies.iter().map(|one| one.0).collect();
        assert_eq!(surfaces, expected, "the tokens of {text:?}");
        for (token, &(_, sentence, bunsetsu, head, role)) in tokens.iter_mut().zip(dependencies) {
            token.set_dependency(Some(TokenDependency {
                sentence,
                bunsetsu,
                head,
                role,
                score: 0.5,
            }));
        }
        tokens
    }

    /// 頭痛を / 治す / 薬。, each bunsetsu depending on the next.
    const HEADACHE: &str = "頭痛を治す薬。";
    const HEADACHE_DEPENDENCIES: [(&str, u32, u32, Option<u32>, BunsetsuRole); 5] = [
        ("頭痛", 0, 0, Some(1), Head),
        ("を", 0, 0, Some(1), Function),
        ("治す", 0, 1, Some(2), HeadAndFunction),
        ("薬", 0, 2, None, Head),
        ("。", 0, 2, None, Other),
    ];

    /// The surfaces of tokens.
    fn surfaces<'t>(tokens: &'t [Token<'_>]) -> Vec<&'t str> {
        tokens.iter().map(|token| token.surface.as_ref()).collect()
    }

    /// The pairs of a text in a form.
    fn pairs(
        text: &str,
        dependencies: &[(&str, u32, u32, Option<u32>, BunsetsuRole)],
        form: PairForm,
    ) -> Vec<String> {
        let tokenizer = tokenizer();
        let mut tokens = analyzed(&tokenizer, text, dependencies);
        JapaneseDependencyPairTokenFilter::new(form)
            .apply(&mut tokens)
            .unwrap();
        tokens
            .iter()
            .map(|token| token.surface.to_string())
            .collect()
    }

    #[test]
    fn the_word_form_pairs_each_bunsetsu_with_the_one_it_depends_on() {
        assert_eq!(
            pairs(HEADACHE, &HEADACHE_DEPENDENCIES, PairForm::Word),
            ["頭痛>治す", "治す>薬"]
        );
    }

    #[test]
    fn the_word_particle_form_gives_the_bunsetsu_with_a_particle_only() {
        // 治す has no particle, so 治す>薬 has no pair of this form.
        assert_eq!(
            pairs(HEADACHE, &HEADACHE_DEPENDENCIES, PairForm::WordParticle),
            ["頭痛/を>治す"]
        );
    }

    #[test]
    fn a_word_is_the_base_form_and_an_auxiliary_is_no_particle() {
        // 噛ん is 噛む, on the side of the head; 治し is 治す, on the side of
        // the dependent. だ and た are function words, and auxiliaries.
        let bite = [
            ("犬", 0, 0, Some(2), Head),
            ("が", 0, 0, Some(2), Function),
            ("人", 0, 1, Some(2), Head),
            ("を", 0, 1, Some(2), Function),
            ("噛ん", 0, 2, None, Head),
            ("だ", 0, 2, None, Function),
            ("。", 0, 2, None, Other),
        ];
        assert_eq!(
            pairs("犬が人を噛んだ。", &bite, PairForm::Word),
            ["犬>噛む", "人>噛む"]
        );
        assert_eq!(
            pairs("犬が人を噛んだ。", &bite, PairForm::WordParticle),
            ["犬/が>噛む", "人/を>噛む"]
        );

        let cured = [
            ("治し", 0, 0, Some(1), Head),
            ("た", 0, 0, Some(1), Function),
            ("薬", 0, 1, None, Head),
            ("。", 0, 1, None, Other),
        ];
        assert_eq!(pairs("治した薬。", &cured, PairForm::Word), ["治す>薬"]);
        assert_eq!(
            pairs("治した薬。", &cured, PairForm::WordParticle),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_pair_token_is_the_head_word_of_the_dependent_bunsetsu_with_new_bytes_and_position() {
        // 彼の本を is one bunsetsu here, whose head word, 本, is its third
        // token: the pair token is 本 and not 彼, and starts where 彼 does.
        let tokenizer = tokenizer();
        let text = "彼の本を読む。";
        let mut tokens = analyzed(
            &tokenizer,
            text,
            &[
                ("彼", 0, 0, Some(1), Other),
                ("の", 0, 0, Some(1), Other),
                ("本", 0, 0, Some(1), Head),
                ("を", 0, 0, Some(1), Function),
                ("読む", 0, 1, None, Head),
                ("。", 0, 1, None, Other),
            ],
        );
        let book = tokens[2].word_id;
        assert_ne!(book, tokens[0].word_id);
        JapaneseDependencyPairTokenFilter::new(PairForm::WordParticle)
            .apply(&mut tokens)
            .unwrap();

        assert_eq!(surfaces(&tokens), ["本/を>読む"]);
        let token = &mut tokens[0];
        // From the start of 彼 to the end of 読む。.
        assert_eq!((token.byte_start, token.byte_end), (0, text.len()));
        assert_eq!((token.position, token.position_length), (0, 1));
        assert_eq!(token.word_id, book);
        assert_eq!(token.get_detail(1), Some("一般"), "the details of 本");
        assert_eq!(
            token.dependency(),
            Some(&TokenDependency {
                sentence: 0,
                bunsetsu: 0,
                head: Some(1),
                role: Head,
                score: 0.5,
            })
        );
    }

    #[test]
    fn the_bytes_go_to_the_end_of_the_head_and_the_positions_count_the_pairs() {
        let tokenizer = tokenizer();
        let mut tokens = analyzed(&tokenizer, HEADACHE, &HEADACHE_DEPENDENCIES);
        JapaneseDependencyPairTokenFilter::new(PairForm::Word)
            .apply(&mut tokens)
            .unwrap();
        let written: Vec<(&str, &str, usize, usize)> = tokens
            .iter()
            .map(|token| {
                (
                    token.surface.as_ref(),
                    &HEADACHE[token.byte_start..token.byte_end],
                    token.position,
                    token.position_length,
                )
            })
            .collect();
        assert_eq!(
            written,
            [
                ("頭痛>治す", "頭痛を治す", 0, 1),
                ("治す>薬", "治す薬。", 1, 1)
            ]
        );
    }

    #[test]
    fn a_bunsetsu_without_a_head_word_gives_and_takes_no_pair() {
        // 「 alone is a bunsetsu without a head word that depends on 本を;
        // 本を depends on a bunsetsu of symbols, which has none either.
        let none = [
            ("「", 0, 0, Some(1), Other),
            ("本", 0, 1, Some(2), Head),
            ("を", 0, 1, Some(2), Function),
            ("」", 0, 2, None, Other),
            ("。", 0, 2, None, Other),
        ];
        assert_eq!(
            pairs("「本を」。", &none, PairForm::Word),
            Vec::<String>::new()
        );
        assert_eq!(
            pairs("「本を」。", &none, PairForm::WordParticle),
            Vec::<String>::new()
        );
    }

    #[test]
    fn the_bunsetsu_of_two_sentences_are_not_mixed_and_a_pair_twice_is_given_twice() {
        // The numbers of the bunsetsu start again in the second sentence:
        // 猫が depends on 寝る。, and not on 走る。, the bunsetsu 1 of the first.
        let two = [
            ("犬", 0, 0, Some(1), Head),
            ("が", 0, 0, Some(1), Function),
            ("走る", 0, 1, None, Head),
            ("。", 0, 1, None, Other),
            ("猫", 1, 0, Some(1), Head),
            ("が", 1, 0, Some(1), Function),
            ("寝る", 1, 1, None, Head),
            ("。", 1, 1, None, Other),
        ];
        assert_eq!(
            pairs("犬が走る。猫が寝る。", &two, PairForm::Word),
            ["犬>走る", "猫>寝る"]
        );

        let twice = [
            ("犬", 0, 0, Some(1), Head),
            ("が", 0, 0, Some(1), Function),
            ("走る", 0, 1, None, Head),
            ("。", 0, 1, None, Other),
            ("犬", 1, 0, Some(1), Head),
            ("が", 1, 0, Some(1), Function),
            ("走る", 1, 1, None, Head),
            ("。", 1, 1, None, Other),
        ];
        let tokenizer = tokenizer();
        let mut tokens = analyzed(&tokenizer, "犬が走る。犬が走る。", &twice);
        JapaneseDependencyPairTokenFilter::new(PairForm::WordParticle)
            .apply(&mut tokens)
            .unwrap();
        assert_eq!(surfaces(&tokens), ["犬/が>走る", "犬/が>走る"]);
        let positions: Vec<usize> = tokens.iter().map(|token| token.position).collect();
        assert_eq!(positions, [0, 1]);
    }

    #[test]
    fn an_unknown_word_is_its_surface() {
        let tokenizer = tokenizer();
        let mut tokens = analyzed(
            &tokenizer,
            "Linderaを使う。",
            &[
                ("Lindera", 0, 0, Some(1), Head),
                ("を", 0, 0, Some(1), Function),
                ("使う", 0, 1, None, Head),
                ("。", 0, 1, None, Other),
            ],
        );
        assert!(tokens[0].word_id.is_unknown());
        JapaneseDependencyPairTokenFilter::new(PairForm::Word)
            .apply(&mut tokens)
            .unwrap();
        assert_eq!(surfaces(&tokens), ["Lindera>使う"]);
    }

    #[test]
    fn a_token_without_a_dependency_is_an_error_and_nothing_is_changed() {
        let tokenizer = tokenizer();
        // Nothing wrote a dependency: the filter is not after japanese_dependency.
        let mut tokens = tokenizer.tokenize(HEADACHE).unwrap();
        let error = JapaneseDependencyPairTokenFilter::new(PairForm::Word)
            .apply(&mut tokens)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("japanese_dependency_pair: token 0 (\"頭痛\") has no dependency"),
            "{error}"
        );
        assert!(
            error.contains("put the token filter japanese_dependency before this one"),
            "{error}"
        );
        assert_eq!(surfaces(&tokens), ["頭痛", "を", "治す", "薬", "。"]);

        // One token without a dependency is enough, wherever it is.
        let mut tokens = analyzed(&tokenizer, HEADACHE, &HEADACHE_DEPENDENCIES);
        tokens[3].set_dependency(None);
        let error = JapaneseDependencyPairTokenFilter::new(PairForm::Word)
            .apply(&mut tokens)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("token 3 (\"薬\") has no dependency"),
            "{error}"
        );
        assert_eq!(surfaces(&tokens), ["頭痛", "を", "治す", "薬", "。"]);
        let positions: Vec<usize> = tokens.iter().map(|token| token.position).collect();
        assert_eq!(positions, [0, 1, 2, 3, 4]);
    }

    #[test]
    fn no_token_gives_no_token() {
        let mut tokens: Vec<Token<'_>> = Vec::new();
        JapaneseDependencyPairTokenFilter::new(PairForm::Word)
            .apply(&mut tokens)
            .unwrap();
        assert!(tokens.is_empty());
    }

    /// The pairs of a text with a filter.
    fn pairs_of(
        text: &str,
        dependencies: &[(&str, u32, u32, Option<u32>, BunsetsuRole)],
        filter: &JapaneseDependencyPairTokenFilter,
    ) -> Vec<String> {
        let tokenizer = tokenizer();
        let mut tokens = analyzed(&tokenizer, text, dependencies);
        filter.apply(&mut tokens).unwrap();
        tokens
            .iter()
            .map(|token| token.surface.to_string())
            .collect()
    }

    /// A filter with the three arguments.
    fn filter(
        form: PairForm,
        compound: PairCompound,
        number: PairCompoundNumber,
    ) -> JapaneseDependencyPairTokenFilter {
        JapaneseDependencyPairTokenFilter::new(form)
            .with_compound(compound)
            .with_compound_number(number)
    }

    /// 東西銀行の / 新宿支店が / 開業した。, each bunsetsu depending on the next.
    const BRANCH: &str = "東西銀行の新宿支店が開業した。";
    const BRANCH_DEPENDENCIES: [(&str, u32, u32, Option<u32>, BunsetsuRole); 10] = [
        ("東西", 0, 0, Some(1), Other),
        ("銀行", 0, 0, Some(1), Head),
        ("の", 0, 0, Some(1), Function),
        ("新宿", 0, 1, Some(2), Other),
        ("支店", 0, 1, Some(2), Head),
        ("が", 0, 1, Some(2), Function),
        ("開業", 0, 2, None, Head),
        ("し", 0, 2, None, Other),
        ("た", 0, 2, None, Function),
        ("。", 0, 2, None, Other),
    ];

    #[test]
    fn a_compound_is_the_word_of_the_dependent_or_of_both_sides() {
        use PairCompoundNumber::Keep;

        let of =
            |form, compound| pairs_of(BRANCH, &BRANCH_DEPENDENCIES, &filter(form, compound, Keep));
        assert_eq!(
            of(PairForm::Word, PairCompound::None),
            pairs(BRANCH, &BRANCH_DEPENDENCIES, PairForm::Word)
        );
        assert_eq!(
            of(PairForm::Word, PairCompound::None),
            ["銀行>支店", "支店>開業"]
        );
        assert_eq!(
            of(PairForm::Word, PairCompound::Dependent),
            ["東西銀行>支店", "新宿支店>開業"]
        );
        assert_eq!(
            of(PairForm::Word, PairCompound::Both),
            ["東西銀行>新宿支店", "新宿支店>開業"]
        );
        assert_eq!(
            of(PairForm::WordParticle, PairCompound::Dependent),
            ["東西銀行/の>支店", "新宿支店/が>開業"]
        );
    }

    #[test]
    fn a_predicate_keeps_its_head_word() {
        use PairCompoundNumber::Keep;

        // 警察は / 男を / 現行犯逮捕した。: a verb follows the head word 逮捕.
        let arrested = [
            ("警察", 0, 0, Some(2), Head),
            ("は", 0, 0, Some(2), Function),
            ("男", 0, 1, Some(2), Head),
            ("を", 0, 1, Some(2), Function),
            ("現行", 0, 2, None, Other),
            ("犯", 0, 2, None, Other),
            ("逮捕", 0, 2, None, Head),
            ("し", 0, 2, None, Other),
            ("た", 0, 2, None, Function),
            ("。", 0, 2, None, Other),
        ];
        for compound in [PairCompound::Dependent, PairCompound::Both] {
            assert_eq!(
                pairs_of(
                    "警察は男を現行犯逮捕した。",
                    &arrested,
                    &filter(PairForm::Word, compound, Keep)
                ),
                ["警察>逮捕", "男>逮捕"],
                "{compound:?}"
            );
        }

        // 男を / 現行犯逮捕。: no verb follows it, and the head of a pair is a
        // compound with `both` alone.
        let arrest = [
            ("男", 0, 0, Some(1), Head),
            ("を", 0, 0, Some(1), Function),
            ("現行", 0, 1, None, Other),
            ("犯", 0, 1, None, Other),
            ("逮捕", 0, 1, None, HeadAndFunction),
            ("。", 0, 1, None, Other),
        ];
        let of = |compound| {
            pairs_of(
                "男を現行犯逮捕。",
                &arrest,
                &filter(PairForm::Word, compound, Keep),
            )
        };
        assert_eq!(of(PairCompound::Dependent), ["男>逮捕"]);
        assert_eq!(of(PairCompound::Both), ["男>現行犯逮捕"]);
    }

    #[test]
    fn the_numbers_a_compound_begins_with_stay_or_go() {
        use PairCompoundNumber::{DropLeading, Keep};

        // Each text is one noun bunsetsu, then its predicate: the tokens of
        // the first, with the place of its head word, its particle, and the
        // pair with `keep` and with `drop_leading`.
        let cases: [(&[&str], usize, &str, &str, &str); 7] = [
            (&["7", "議席"], 1, "を", "7議席/を>獲得", "議席/を>獲得"),
            (
                &["3", "容疑", "者"],
                2,
                "を",
                "3容疑者/を>獲得",
                "容疑者/を>獲得",
            ),
            (&["35", "歳"], 1, "を", "35歳/を>獲得", "歳/を>獲得"),
            // IPADIC tags this 月 as a common noun and 年 and 日 as counters.
            (
                &["2014", "年", "7", "月", "11", "日"],
                5,
                "に",
                "2014年7月11日/に>獲得",
                "日/に>獲得",
            ),
            (
                &["台風", "5", "号"],
                2,
                "が",
                "台風5号/が>獲得",
                "台風5号/が>獲得",
            ),
            (&["議席"], 0, "を", "議席/を>獲得", "議席/を>獲得"),
            // The counter 年 goes with the number, and 問題 is left alone.
            (
                &["2014", "年", "問題"],
                2,
                "を",
                "2014年問題/を>獲得",
                "問題/を>獲得",
            ),
        ];
        let mut wrong = Vec::new();
        for (nouns, head_at, particle, keep, drop) in cases {
            let text = format!("{}{particle}獲得した。", nouns.concat());
            let mut dependencies: Vec<(&str, u32, u32, Option<u32>, BunsetsuRole)> = nouns
                .iter()
                .enumerate()
                .map(|(at, noun)| {
                    (
                        *noun,
                        0,
                        0,
                        Some(1),
                        if at == head_at { Head } else { Other },
                    )
                })
                .collect();
            dependencies.push((particle, 0, 0, Some(1), Function));
            dependencies.extend([
                ("獲得", 0, 1, None, Head),
                ("し", 0, 1, None, Other),
                ("た", 0, 1, None, Function),
                ("。", 0, 1, None, Other),
            ]);
            for (number, expected) in [(Keep, keep), (DropLeading, drop)] {
                let given = pairs_of(
                    &text,
                    &dependencies,
                    &filter(PairForm::WordParticle, PairCompound::Dependent, number),
                );
                if given != [expected] {
                    wrong.push(format!("{text} {number:?}: {given:?}"));
                }
            }
            // Without a compound the numbers are no matter.
            let none = pairs_of(
                &text,
                &dependencies,
                &filter(PairForm::WordParticle, PairCompound::None, DropLeading),
            );
            let head = format!("{}/{particle}>獲得", nouns[head_at]);
            if none != [head] {
                wrong.push(format!("{text} none: {none:?}"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn a_symbol_ends_the_nouns_and_a_noun_after_the_head_word_is_one_of_them() {
        use PairCompoundNumber::Keep;

        // 台風7号(ヒーゴス)が / 発生した。: IPADIC tags the two half-width
        // brackets, unknown words, as nouns.
        let typhoon = [
            ("台風", 0, 0, Some(1), Other),
            ("7", 0, 0, Some(1), Other),
            ("号", 0, 0, Some(1), Other),
            ("(", 0, 0, Some(1), Other),
            ("ヒーゴス", 0, 0, Some(1), Head),
            (")", 0, 0, Some(1), Other),
            ("が", 0, 0, Some(1), Function),
            ("発生", 0, 1, None, Head),
            ("し", 0, 1, None, Other),
            ("た", 0, 1, None, Function),
            ("。", 0, 1, None, Other),
        ];
        assert_eq!(
            pairs_of(
                "台風7号(ヒーゴス)が発生した。",
                &typhoon,
                &filter(PairForm::WordParticle, PairCompound::Dependent, Keep)
            ),
            ["ヒーゴス/が>発生"]
        );

        // 国際的な / 会議: the suffix 的 is no head word, and follows 国際.
        let international = [
            ("国際", 0, 0, Some(1), Head),
            ("的", 0, 0, Some(1), Other),
            ("な", 0, 0, Some(1), Function),
            ("会議", 0, 1, None, HeadAndFunction),
        ];
        assert_eq!(
            pairs_of(
                "国際的な会議",
                &international,
                &filter(PairForm::Word, PairCompound::Dependent, Keep)
            ),
            ["国際的>会議"]
        );
    }

    #[test]
    fn a_compound_stays_in_its_bunsetsu() {
        // 今日 / 台風が / 来た。: two nouns side by side, of two bunsetsu.
        let today = [
            ("今日", 0, 0, Some(2), HeadAndFunction),
            ("台風", 0, 1, Some(2), Head),
            ("が", 0, 1, Some(2), Function),
            ("来", 0, 2, None, Head),
            ("た", 0, 2, None, Function),
            ("。", 0, 2, None, Other),
        ];
        assert_eq!(
            pairs_of(
                "今日台風が来た。",
                &today,
                &filter(PairForm::Word, PairCompound::Both, PairCompoundNumber::Keep)
            ),
            ["今日>来る", "台風>来る"]
        );
    }

    #[test]
    fn the_nouns_of_ipadic_and_of_unidic_are_told_apart() {
        use lindera_dictionary::viterbi::LexType;
        use lindera_segmenter::dictionary::WordId;

        let dictionary = load_dictionary("embedded://ipadic").unwrap();
        // A surface, the first three levels of its part of speech, and what
        // it is in a compound: IPADIC first, then the UniDic dictionaries.
        let cases: [(&str, [&str; 3], Option<Noun>); 14] = [
            ("台風", ["名詞", "一般", "*"], Some(Noun::Other)),
            ("5", ["名詞", "数", "*"], Some(Noun::Number)),
            ("歳", ["名詞", "接尾", "助数詞"], Some(Noun::Counter)),
            ("号", ["名詞", "接尾", "一般"], Some(Noun::Other)),
            ("(", ["名詞", "サ変接続", "*"], None),
            ("総", ["接頭詞", "名詞接続", "*"], None),
            ("が", ["助詞", "格助詞", "一般"], None),
            ("5", ["名詞", "数詞", "*"], Some(Noun::Number)),
            (
                "号",
                ["名詞", "普通名詞", "助数詞可能"],
                Some(Noun::Counter),
            ),
            ("権", ["接尾辞", "名詞的", "一般"], Some(Noun::Other)),
            ("歳", ["接尾辞", "名詞的", "助数詞"], Some(Noun::Counter)),
            ("的", ["接尾辞", "形状詞的", "*"], None),
            ("総", ["接頭辞", "*", "*"], None),
            ("（", ["補助記号", "括弧開", "*"], None),
        ];
        let wrong: Vec<String> = cases
            .iter()
            .filter_map(|(surface, tags, expected)| {
                let mut token = Token::new(
                    Cow::Borrowed(*surface),
                    0,
                    surface.len(),
                    0,
                    WordId::new(LexType::System, 0),
                    &dictionary,
                    None,
                )
                .with_details(tags.iter().map(|tag| Cow::Borrowed(*tag)).collect());
                let given = noun(&mut token);
                (given != *expected).then(|| format!("{surface} {tags:?}: {given:?}"))
            })
            .collect();
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn the_nouns_end_at_a_token_that_is_no_noun_after_the_head_word() {
        // 山田太郎容疑者（35歳）を / 逮捕した。, with 者 written as the head
        // word: the nouns in the brackets are after a symbol.
        let suspect = [
            ("山田", 0, 0, Some(1), Other),
            ("太郎", 0, 0, Some(1), Other),
            ("容疑", 0, 0, Some(1), Other),
            ("者", 0, 0, Some(1), Head),
            ("（", 0, 0, Some(1), Other),
            ("35", 0, 0, Some(1), Other),
            ("歳", 0, 0, Some(1), Other),
            ("）", 0, 0, Some(1), Other),
            ("を", 0, 0, Some(1), Function),
            ("逮捕", 0, 1, None, Head),
            ("し", 0, 1, None, Other),
            ("た", 0, 1, None, Function),
            ("。", 0, 1, None, Other),
        ];
        assert_eq!(
            pairs_of(
                "山田太郎容疑者（35歳）を逮捕した。",
                &suspect,
                &filter(
                    PairForm::WordParticle,
                    PairCompound::Dependent,
                    PairCompoundNumber::Keep
                )
            ),
            ["山田太郎容疑者/を>逮捕"]
        );
    }

    /// A bunsetsu with these nouns, the head word at `head_at`.
    fn bunsetsu(nouns: &[(&str, Noun)], head_at: usize, verbal: bool) -> Bunsetsu {
        Bunsetsu {
            byte_start: 0,
            byte_end: 0,
            head: None,
            word: None,
            particle: None,
            before: Vec::new(),
            nouns: nouns
                .iter()
                .map(|(surface, noun)| (surface.to_string(), *noun))
                .collect(),
            head_at,
            closed: false,
            verbal,
        }
    }

    #[test]
    fn a_compound_is_several_nouns_that_hold_the_head_word() {
        use PairCompoundNumber::{DropLeading, Keep};

        let two = [("新宿", Noun::Other), ("支店", Noun::Other)];
        // (the nouns, the place of the head word, a predicate, the numbers,
        // the compound)
        let cases = [
            (&two[..], 1, false, Keep, Some("新宿支店")),
            // A predicate, and a bunsetsu whose head word is no noun.
            (&two[..], 1, true, Keep, None),
            (&[][..], 0, false, Keep, None),
            // The head word alone is the word of today, its base form.
            (&two[1..], 0, false, Keep, None),
            // The head word went with the numbers: what follows it is no
            // compound of this bunsetsu.
            (
                &[
                    ("3", Noun::Number),
                    ("的", Noun::Other),
                    ("さ", Noun::Other),
                ][..],
                0,
                false,
                DropLeading,
                None,
            ),
        ];
        let wrong: Vec<String> = cases
            .iter()
            .filter_map(|(nouns, head_at, verbal, number, expected)| {
                let given = bunsetsu(nouns, *head_at, *verbal).compound(*number);
                (given.as_deref() != *expected)
                    .then(|| format!("{nouns:?} {head_at} {verbal} {number:?}: {given:?}"))
            })
            .collect();
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// 10個の / 荷物を / 運んだ。, each bunsetsu depending on the next.
    const PARCELS: &str = "10個の荷物を運んだ。";
    const PARCELS_DEPENDENCIES: [(&str, u32, u32, Option<u32>, BunsetsuRole); 8] = [
        ("10", 0, 0, Some(1), Other),
        ("個", 0, 0, Some(1), Head),
        ("の", 0, 0, Some(1), Function),
        ("荷物", 0, 1, Some(2), Head),
        ("を", 0, 1, Some(2), Function),
        ("運ん", 0, 2, None, Head),
        ("だ", 0, 2, None, Function),
        ("。", 0, 2, None, Other),
    ];

    #[test]
    fn a_token_merged_after_the_analysis_is_the_word_of_its_pair() {
        use crate::token_filter::japanese_compound_word::JapaneseCompoundWordTokenFilter;

        assert_eq!(
            pairs(PARCELS, &PARCELS_DEPENDENCIES, PairForm::WordParticle),
            ["個/の>荷物", "荷物/を>運ぶ"]
        );

        // `japanese_compound_word` between the analysis and this filter joins
        // 10 and 個, and the token it makes is the head word of its
        // bunsetsu: the pair is not lost.
        let tokenizer = tokenizer();
        let mut tokens = analyzed(&tokenizer, PARCELS, &PARCELS_DEPENDENCIES);
        let tags = ["名詞,数", "名詞,接尾,助数詞"]
            .map(String::from)
            .into_iter()
            .collect();
        JapaneseCompoundWordTokenFilter::new(tags, Some("名詞,数".to_string()))
            .apply(&mut tokens)
            .unwrap();
        assert_eq!(
            surfaces(&tokens),
            ["10個", "の", "荷物", "を", "運ん", "だ", "。"]
        );
        JapaneseDependencyPairTokenFilter::new(PairForm::WordParticle)
            .apply(&mut tokens)
            .unwrap();
        assert_eq!(surfaces(&tokens), ["10個/の>荷物", "荷物/を>運ぶ"]);
    }

    #[test]
    fn the_loader_knows_the_filter_by_its_name() {
        let filter = TokenFilterLoader::load_from_value(
            JAPANESE_DEPENDENCY_PAIR_TOKEN_FILTER_NAME,
            &json!({ "form": "word_particle" }),
        )
        .unwrap();
        assert_eq!(filter.name(), "japanese_dependency_pair");
        let tokenizer = tokenizer();
        let mut tokens = analyzed(&tokenizer, HEADACHE, &HEADACHE_DEPENDENCIES);
        filter.apply(&mut tokens).unwrap();
        assert_eq!(surfaces(&tokens), ["頭痛/を>治す"]);

        let error = match TokenFilterLoader::load_from_value(
            JAPANESE_DEPENDENCY_PAIR_TOKEN_FILTER_NAME,
            &json!({ "form": "particle" }),
        ) {
            Ok(_) => panic!("a form that is not one of the two was taken"),
            Err(error) => error.to_string(),
        };
        assert!(error.contains("unknown form \"particle\""), "{error}");
    }
}

/// The filter after `japanese_dependency`, in tokenizers built from a
/// configuration file, with the model file of the other tests: every
/// bunsetsu depends on the next one.
#[cfg(all(test, feature = "embed-ipadic", feature = "dependency"))]
mod with_the_dependency_filter {
    use std::fs;

    use crate::tokenizer::{Tokenizer, TokenizerBuilder};

    const MODEL_FILE: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../resources/dependency/test_model_ipadic.bin"
    );

    /// A tokenizer of IPADIC with the token filters of a configuration file.
    fn tokenizer(token_filters: &str) -> Tokenizer {
        let directory = tempfile::tempdir().unwrap();
        let config = directory.path().join("lindera.yml");
        fs::write(
            &config,
            format!(
                "segmenter:\n  mode: \"normal\"\n  dictionary: \"embedded://ipadic\"\n\
                 token_filters:\n{token_filters}"
            ),
        )
        .unwrap();
        TokenizerBuilder::from_file(&config)
            .unwrap()
            .build()
            .unwrap()
    }

    /// The lines of a configuration for `japanese_dependency`.
    fn dependency() -> String {
        format!("  - kind: \"japanese_dependency\"\n    args:\n      model: \"{MODEL_FILE}\"\n")
    }

    /// The surfaces of the tokens of a text.
    fn surfaces(tokenizer: &Tokenizer, text: &str) -> Vec<String> {
        tokenizer
            .tokenize(text)
            .unwrap()
            .iter()
            .map(|token| token.surface.to_string())
            .collect()
    }

    #[test]
    fn a_configuration_file_gives_the_pairs_of_each_form() {
        // 彼は / 本を / 読んだ。
        let word = tokenizer(&format!(
            "{}  - kind: \"japanese_dependency_pair\"\n",
            dependency()
        ));
        assert_eq!(surfaces(&word, "彼は本を読んだ。"), ["彼>本", "本>読む"]);

        let word_particle = tokenizer(&format!(
            "{}  - kind: \"japanese_dependency_pair\"\n    args:\n      form: \"word_particle\"\n",
            dependency()
        ));
        assert_eq!(
            surfaces(&word_particle, "彼は本を読んだ。"),
            ["彼/は>本", "本/を>読む"]
        );
        // Each sentence has its own pairs.
        assert_eq!(
            surfaces(&word_particle, "彼は本を読んだ。今日は雨だ。"),
            ["彼/は>本", "本/を>読む", "今日/は>雨"]
        );
        assert_eq!(surfaces(&word_particle, ""), Vec::<String>::new());
    }

    #[test]
    fn a_configuration_file_names_the_compound_and_its_numbers() {
        // The test model makes a bunsetsu of each noun, so no text has a
        // compound here. That the file is read shows in two ways: the two
        // arguments are taken (彼は / 本を / 読んだ。 gives the pairs it
        // gives without them), and a value that is no name is refused.
        let compound = tokenizer(&format!(
            "{}  - kind: \"japanese_dependency_pair\"\n    args:\n      form: \"word_particle\"\n      \
             compound: \"dependent\"\n      compound_number: \"drop_leading\"\n",
            dependency()
        ));
        assert_eq!(
            surfaces(&compound, "彼は本を読んだ。"),
            ["彼/は>本", "本/を>読む"]
        );

        let directory = tempfile::tempdir().unwrap();
        let config = directory.path().join("lindera.yml");
        fs::write(
            &config,
            format!(
                "segmenter:\n  mode: \"normal\"\n  dictionary: \"embedded://ipadic\"\n\
                 token_filters:\n{}  - kind: \"japanese_dependency_pair\"\n    args:\n      \
                 compound: \"left\"\n",
                dependency()
            ),
        )
        .unwrap();
        let error = match TokenizerBuilder::from_file(&config).and_then(|builder| builder.build()) {
            Ok(_) => panic!("a compound that is no name was taken"),
            Err(error) => error.to_string(),
        };
        assert!(error.contains("unknown compound \"left\""), "{error}");
    }

    #[test]
    fn a_configuration_with_the_filter_before_the_dependencies_fails_at_the_first_text() {
        // The two filters in the wrong order, and the filter alone.
        for token_filters in [
            format!("  - kind: \"japanese_dependency_pair\"\n{}", dependency()),
            "  - kind: \"japanese_dependency_pair\"\n".to_string(),
        ] {
            let tokenizer = tokenizer(&token_filters);
            let error = match tokenizer.tokenize("彼は本を読んだ。") {
                Ok(_) => panic!("tokens without dependencies gave pairs"),
                Err(error) => error.to_string(),
            };
            assert!(
                error.contains("token 0 (\"彼\") has no dependency"),
                "{error}"
            );
        }
    }
}
