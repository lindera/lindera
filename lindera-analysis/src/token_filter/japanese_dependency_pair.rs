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
use lindera_segmenter::error::{LinderaError, LinderaErrorKind};
use lindera_segmenter::token::{BunsetsuRole, Token};

pub const JAPANESE_DEPENDENCY_PAIR_TOKEN_FILTER_NAME: &str = "japanese_dependency_pair";

pub type JapaneseDependencyPairTokenFilterConfig = Value;

/// The part of speech, in its first level, of a particle. It is the same
/// in IPADIC and in the UniDic dictionaries.
const PARTICLE: &str = "助詞";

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

/// Replace the tokens of a text with its dependency pairs.
///
/// See the [module](self) for what a pair is, what a pair token holds, and
/// where the filter goes.
#[derive(Clone, Debug, Default)]
pub struct JapaneseDependencyPairTokenFilter {
    /// The form of the pairs.
    form: PairForm,
}

impl JapaneseDependencyPairTokenFilter {
    /// Makes the filter.
    ///
    /// # Arguments
    ///
    /// * `form` - The form of the pairs.
    ///
    /// # Returns
    ///
    /// The filter.
    pub fn new(form: PairForm) -> Self {
        Self { form }
    }

    /// Makes the filter from its configuration.
    ///
    /// # Arguments
    ///
    /// * `config` - The arguments of the filter: `form`, which is `"word"`
    ///   or `"word_particle"`, and `"word"` when it is not given.
    ///
    /// # Returns
    ///
    /// The filter, or an error for a `form` that is not a string or not one
    /// of the two names.
    pub fn from_config(config: &JapaneseDependencyPairTokenFilterConfig) -> LinderaResult<Self> {
        let form = match config.get("form") {
            None => PairForm::default(),
            Some(form) => {
                let form = form.as_str().ok_or_else(|| {
                    LinderaErrorKind::Deserialize.with_error(anyhow::anyhow!(
                        "{JAPANESE_DEPENDENCY_PAIR_TOKEN_FILTER_NAME}: form is not a string"
                    ))
                })?;
                PairForm::from_str(form)?
            }
        };
        Ok(Self::new(form))
    }

    /// Returns the form of the pairs.
    pub fn form(&self) -> PairForm {
        self.form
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
                });
            one.byte_end = token.byte_end;
            match dependency.role {
                BunsetsuRole::Head | BunsetsuRole::HeadAndFunction => {
                    let word = base_form(token).unwrap_or_else(|| token.surface.to_string());
                    one.word = Some((index, word));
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

    /// 台風5号が / 発生した。, the first bunsetsu depending on the second.
    const TYPHOON: &str = "台風5号が発生した。";
    const TYPHOON_DEPENDENCIES: [(&str, u32, u32, Option<u32>, BunsetsuRole); 8] = [
        ("台風", 0, 0, Some(1), Other),
        ("5", 0, 0, Some(1), Other),
        ("号", 0, 0, Some(1), Head),
        ("が", 0, 0, Some(1), Function),
        ("発生", 0, 1, None, Head),
        ("し", 0, 1, None, Other),
        ("た", 0, 1, None, Function),
        ("。", 0, 1, None, Other),
    ];

    #[test]
    fn a_compound_noun_merged_after_the_analysis_is_the_word_of_its_pair() {
        use crate::token_filter::japanese_compound_word::JapaneseCompoundWordTokenFilter;

        // The head word of 台風5号が is its last noun.
        assert_eq!(
            pairs(TYPHOON, &TYPHOON_DEPENDENCIES, PairForm::WordParticle),
            ["号/が>発生"]
        );

        // `japanese_compound_word` between the analysis and this filter joins
        // 台風, 5 and 号, and the token it makes is the head word.
        let tokenizer = tokenizer();
        let mut tokens = analyzed(&tokenizer, TYPHOON, &TYPHOON_DEPENDENCIES);
        let tags = ["名詞,一般", "名詞,数", "名詞,接尾,一般"]
            .map(String::from)
            .into_iter()
            .collect();
        JapaneseCompoundWordTokenFilter::new(tags, Some("名詞,一般".to_string()))
            .apply(&mut tokens)
            .unwrap();
        assert_eq!(
            surfaces(&tokens),
            ["台風5号", "が", "発生", "し", "た", "。"]
        );
        JapaneseDependencyPairTokenFilter::new(PairForm::WordParticle)
            .apply(&mut tokens)
            .unwrap();
        assert_eq!(surfaces(&tokens), ["台風5号/が>発生"]);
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
