use std::borrow::Cow;

use serde_json::Value;

use crate::token_filter::TokenFilter;
use lindera_segmenter::LinderaResult;
use lindera_segmenter::config::check_arguments;
use lindera_segmenter::token::Token;

pub const JAPANESE_BASE_FORM_TOKEN_FILTER_NAME: &str = "japanese_base_form";

pub type JapaneseBaseFormTokenFilterConfig = Value;

/// Replace the term text with the base form registered in the morphological dictionary.
/// This acts as a lemmatizer for verbs and adjectives.
///
#[derive(Clone, Debug)]
pub struct JapaneseBaseFormTokenFilter {}

impl JapaneseBaseFormTokenFilter {
    pub fn new() -> Self {
        Self {}
    }

    pub fn from_config(config: &JapaneseBaseFormTokenFilterConfig) -> LinderaResult<Self> {
        check_arguments(
            "token filter",
            JAPANESE_BASE_FORM_TOKEN_FILTER_NAME,
            config,
            &[],
        )?;
        Ok(Self::new())
    }
}

impl Default for JapaneseBaseFormTokenFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl TokenFilter for JapaneseBaseFormTokenFilter {
    fn name(&self) -> &'static str {
        JAPANESE_BASE_FORM_TOKEN_FILTER_NAME
    }

    fn apply(&self, tokens: &mut Vec<Token<'_>>) -> LinderaResult<()> {
        for token in tokens.iter_mut() {
            if let Some(base_form) = base_form(token) {
                token.surface = Cow::Owned(base_form);
            }
        }

        Ok(())
    }
}

/// The base form of a token, as its dictionary gives it.
///
/// It is what [`JapaneseBaseFormTokenFilter`] writes as the surface, and the
/// word of a pair of the token filter `japanese_dependency_pair`.
///
/// # Arguments
///
/// * `token` - The token. Its details are loaded when they are not yet.
///
/// # Returns
///
/// The field `orthographic_base_form` when the dictionary has one, and
/// `base_form` otherwise; `None` for an unknown word and for an entry
/// without a base form, whose surface is then the form to use.
pub(crate) fn base_form(token: &mut Token<'_>) -> Option<String> {
    // Skip unknown tokens. Their details come from `unk.def`, so the first
    // one is a real part of speech rather than the `UNK` sentinel this used
    // to test for.
    if token.word_id.is_unknown() {
        return None;
    }

    // `*` is the MeCab placeholder for an absent field, and `details` is
    // padded with it to the schema width, so an entry that carries no base
    // form yields `Some("*")` rather than `None`. The later field wins.
    let mut form = None;
    for field in ["base_form", "orthographic_base_form"] {
        if let Some(value) = token.get(field)
            && value != "*"
        {
            form = Some(value.to_string());
        }
    }
    form
}

#[cfg(test)]
mod tests {
    #[cfg(feature = "embed-ipadic")]
    #[test]
    fn test_japanese_base_form_token_filter_apply_ipadic() {
        use std::borrow::Cow;

        use crate::token_filter::TokenFilter;
        use crate::token_filter::japanese_base_form::JapaneseBaseFormTokenFilter;
        use lindera_dictionary::viterbi::LexType;
        use lindera_segmenter::dictionary::{DictionaryKind, WordId, load_embedded_dictionary};
        use lindera_segmenter::token::Token;

        let filter = JapaneseBaseFormTokenFilter::new();

        let dictionary = load_embedded_dictionary(DictionaryKind::IPADIC).unwrap();

        let mut tokens: Vec<Token> = vec![
            Token::new(
                Cow::Borrowed("羽田空港"),
                0,
                12,
                0,
                WordId::new(LexType::System, 321702),
                &dictionary,
                None,
            )
            .with_details(vec![
                Cow::Borrowed("名詞"),
                Cow::Borrowed("固有名詞"),
                Cow::Borrowed("一般"),
                Cow::Borrowed("*"),
                Cow::Borrowed("*"),
                Cow::Borrowed("*"),
                Cow::Borrowed("羽田空港"),
                Cow::Borrowed("ハネダクウコウ"),
                Cow::Borrowed("ハネダクーコー"),
            ]),
            Token::new(
                Cow::Borrowed("に"),
                12,
                15,
                1,
                WordId::new(LexType::System, 53041),
                &dictionary,
                None,
            )
            .with_details(vec![
                Cow::Borrowed("助詞"),
                Cow::Borrowed("格助詞"),
                Cow::Borrowed("一般"),
                Cow::Borrowed("*"),
                Cow::Borrowed("*"),
                Cow::Borrowed("*"),
                Cow::Borrowed("に"),
                Cow::Borrowed("ニ"),
                Cow::Borrowed("ニ"),
            ]),
            Token::new(
                Cow::Borrowed("あり"),
                15,
                21,
                2,
                WordId::new(LexType::System, 3222),
                &dictionary,
                None,
            )
            .with_details(vec![
                Cow::Borrowed("動詞"),
                Cow::Borrowed("自立"),
                Cow::Borrowed("*"),
                Cow::Borrowed("*"),
                Cow::Borrowed("五段・ラ行"),
                Cow::Borrowed("基本形"),
                Cow::Borrowed("ある"),
                Cow::Borrowed("アリ"),
                Cow::Borrowed("アリ"),
            ]),
            Token::new(
                Cow::Borrowed("ます"),
                21,
                27,
                3,
                WordId::new(LexType::System, 68730),
                &dictionary,
                None,
            )
            .with_details(vec![
                Cow::Borrowed("助動詞"),
                Cow::Borrowed("*"),
                Cow::Borrowed("*"),
                Cow::Borrowed("*"),
                Cow::Borrowed("特殊・マス"),
                Cow::Borrowed("基本形"),
                Cow::Borrowed("ます"),
                Cow::Borrowed("マス"),
                Cow::Borrowed("マス"),
            ]),
        ];

        filter.apply(&mut tokens).unwrap();

        assert_eq!(tokens.len(), 4);
        assert_eq!(tokens[0].surface, "羽田空港");
        assert_eq!(tokens[1].surface, "に");
        assert_eq!(tokens[2].surface, "ある");
        assert_eq!(tokens[3].surface, "ます");
    }

    // A word that is not in the dictionary takes its details from `unk.def`, so
    // its part of speech is a real one and its base form is the placeholder `*`.
    // Neither may be substituted into the surface form.
    #[cfg(feature = "embed-ipadic")]
    #[test]
    fn test_japanese_base_form_token_filter_keeps_surface_without_base_form() {
        use std::borrow::Cow;

        use crate::token_filter::TokenFilter;
        use crate::token_filter::japanese_base_form::JapaneseBaseFormTokenFilter;
        use lindera_dictionary::viterbi::LexType;
        use lindera_segmenter::dictionary::{DictionaryKind, WordId, load_embedded_dictionary};
        use lindera_segmenter::token::Token;

        let filter = JapaneseBaseFormTokenFilter::new();

        let dictionary = load_embedded_dictionary(DictionaryKind::IPADIC).unwrap();

        // The details an out-of-vocabulary word receives from `unk.def`: a real
        // part of speech, then `*` for every remaining field.
        let unknown_details = vec![
            Cow::Borrowed("名詞"),
            Cow::Borrowed("固有名詞"),
            Cow::Borrowed("組織"),
            Cow::Borrowed("*"),
            Cow::Borrowed("*"),
            Cow::Borrowed("*"),
            Cow::Borrowed("*"),
            Cow::Borrowed("*"),
            Cow::Borrowed("*"),
        ];

        let mut tokens: Vec<Token> = vec![
            // Out of vocabulary, so skipped by the unknown-word guard.
            Token::new(
                Cow::Borrowed("asci"),
                0,
                4,
                0,
                WordId::new(LexType::Unknown, 3),
                &dictionary,
                None,
            )
            .with_details(unknown_details.clone()),
            // In the dictionary, but carries no base form, so skipped by the
            // placeholder guard.
            Token::new(
                Cow::Borrowed("("),
                4,
                5,
                1,
                WordId::new(LexType::System, 3),
                &dictionary,
                None,
            )
            .with_details(unknown_details),
        ];

        filter.apply(&mut tokens).unwrap();

        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0].surface, "asci");
        assert_eq!(tokens[1].surface, "(");
    }
}
