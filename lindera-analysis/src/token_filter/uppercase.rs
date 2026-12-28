use std::borrow::Cow;

use serde_json::Value;

use crate::token_filter::TokenFilter;
use crate::token_filter::case::changes_in_uppercase;
use lindera_segmenter::LinderaResult;
use lindera_segmenter::config::check_arguments;
use lindera_segmenter::token::Token;

pub const UPPERCASE_TOKEN_FILTER_NAME: &str = "uppercase";

pub type UppercaseTokenFilterConfig = Value;

/// Normalizes token text to uppercase.
///
#[derive(Clone, Debug)]
pub struct UppercaseTokenFilter {}

impl UppercaseTokenFilter {
    pub fn new() -> Self {
        Self {}
    }

    pub fn from_config(config: &UppercaseTokenFilterConfig) -> LinderaResult<Self> {
        check_arguments("token filter", UPPERCASE_TOKEN_FILTER_NAME, config, &[])?;
        Ok(Self::new())
    }
}

impl Default for UppercaseTokenFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl TokenFilter for UppercaseTokenFilter {
    fn name(&self) -> &'static str {
        UPPERCASE_TOKEN_FILTER_NAME
    }

    fn apply(&self, tokens: &mut Vec<Token<'_>>) -> LinderaResult<()> {
        for token in tokens.iter_mut() {
            // Skip the allocating conversion for tokens that it does not change
            // (e.g. any CJK-only token).
            if token.surface.chars().any(changes_in_uppercase) {
                token.surface = Cow::Owned(token.surface.to_uppercase());
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg(feature = "embed-ipadic")]
    fn test_uppercase_token_filter_apply() {
        use std::borrow::Cow;

        use crate::token_filter::TokenFilter;
        use crate::token_filter::uppercase::UppercaseTokenFilter;
        use lindera_dictionary::viterbi::LexType;
        use lindera_segmenter::dictionary::{DictionaryKind, WordId, load_embedded_dictionary};
        use lindera_segmenter::token::Token;

        let filter = UppercaseTokenFilter::new();

        let dictionary = load_embedded_dictionary(DictionaryKind::IPADIC).unwrap();

        let mut tokens: Vec<Token> = vec![
            Token::new(
                Cow::Borrowed("Rust"),
                0,
                4,
                0,
                WordId::new(LexType::System, 4294967295),
                &dictionary,
                None,
            )
            .with_details(vec![Cow::Borrowed("UNK")]),
        ];

        filter.apply(&mut tokens).unwrap();

        assert_eq!(tokens.len(), 1);
        assert_eq!(&tokens[0].surface, "RUST");
    }

    #[test]
    #[cfg(feature = "embed-ipadic")]
    fn test_uppercase_token_filter_apply_cjk_no_alloc() {
        use std::borrow::Cow;

        use crate::token_filter::TokenFilter;
        use crate::token_filter::uppercase::UppercaseTokenFilter;
        use lindera_dictionary::viterbi::LexType;
        use lindera_segmenter::dictionary::{DictionaryKind, WordId, load_embedded_dictionary};
        use lindera_segmenter::token::Token;

        let filter = UppercaseTokenFilter::new();

        let dictionary = load_embedded_dictionary(DictionaryKind::IPADIC).unwrap();

        let mut tokens: Vec<Token> = vec![
            Token::new(
                Cow::Borrowed("東京"),
                0,
                6,
                0,
                WordId::new(LexType::System, 4294967295),
                &dictionary,
                None,
            )
            .with_details(vec![Cow::Borrowed("UNK")]),
        ];

        filter.apply(&mut tokens).unwrap();

        assert_eq!(&tokens[0].surface, "東京");
        // The fast path must leave CJK-only tokens untouched (no reallocation).
        assert!(matches!(tokens[0].surface, Cow::Borrowed(_)));
    }

    /// The surfaces that the filter gives for texts, each as a token of its own.
    #[cfg(feature = "embed-ipadic")]
    fn surfaces<'a>(
        dictionary: &'a lindera_segmenter::dictionary::Dictionary,
        texts: &'a [String],
    ) -> Vec<std::borrow::Cow<'a, str>> {
        use std::borrow::Cow;

        use crate::token_filter::TokenFilter;
        use crate::token_filter::uppercase::UppercaseTokenFilter;
        use lindera_dictionary::viterbi::LexType;
        use lindera_segmenter::dictionary::WordId;
        use lindera_segmenter::token::Token;

        let mut tokens: Vec<Token> = texts
            .iter()
            .map(|text| {
                Token::new(
                    Cow::Borrowed(text.as_str()),
                    0,
                    text.len(),
                    0,
                    WordId::new(LexType::System, 4294967295),
                    dictionary,
                    None,
                )
            })
            .collect();

        UppercaseTokenFilter::new().apply(&mut tokens).unwrap();

        tokens
            .iter_mut()
            .map(|token| std::mem::take(&mut token.surface))
            .collect()
    }

    /// A titlecase letter changes, alone and in a word, as every letter with a mapping does (#1723).
    #[test]
    #[cfg(feature = "embed-ipadic")]
    fn test_uppercase_token_filter_apply_titlecase() {
        use lindera_segmenter::dictionary::{DictionaryKind, load_embedded_dictionary};

        let dictionary = load_embedded_dictionary(DictionaryKind::IPADIC).unwrap();
        let cases = [
            ("ǅ", "Ǆ"),
            ("ǅUNGLA", "ǄUNGLA"),
            ("ᾈ", "ἈΙ"),
            ("οδος", "ΟΔΟΣ"),
            ("straße", "STRASSE"),
        ];
        let texts: Vec<String> = cases.iter().map(|(text, _)| text.to_string()).collect();

        let expected: Vec<&str> = cases.iter().map(|(_, expected)| *expected).collect();
        assert_eq!(surfaces(&dictionary, &texts), expected);
    }

    /// The filter gives what `str::to_uppercase` gives, and allocates only for a text that changes.
    #[test]
    #[cfg(feature = "embed-ipadic")]
    fn test_uppercase_token_filter_apply_every_character() {
        use std::borrow::Cow;

        use lindera_segmenter::dictionary::{DictionaryKind, load_embedded_dictionary};

        let dictionary = load_embedded_dictionary(DictionaryKind::IPADIC).unwrap();
        let texts: Vec<String> = (char::MIN..=char::MAX).map(String::from).collect();
        assert_eq!(texts.len(), 0x110000 - 0x800);

        let mut wrong = Vec::new();
        for texts in texts.chunks(0x1000) {
            for (text, surface) in texts.iter().zip(surfaces(&dictionary, texts)) {
                let expected = text.to_uppercase();
                let allocated = matches!(surface, Cow::Owned(_));
                if surface != expected || allocated != (*text != expected) {
                    wrong.push((text, surface, allocated));
                }
            }
        }
        assert!(wrong.is_empty(), "{}: {wrong:?}", wrong.len());
    }
}
