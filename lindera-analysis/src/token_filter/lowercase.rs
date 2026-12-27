use std::borrow::Cow;

use serde_json::Value;

use crate::token_filter::TokenFilter;
use lindera_segmenter::LinderaResult;
use lindera_segmenter::token::Token;

pub const LOWERCASE_TOKEN_FILTER_NAME: &str = "lowercase";

pub type LowercaseTokenFilterConfig = Value;

/// Normalizes token text to lowercase.
///
#[derive(Clone, Debug)]
pub struct LowercaseTokenFilter {}

impl LowercaseTokenFilter {
    pub fn new() -> Self {
        Self {}
    }

    pub fn from_config(_config: &LowercaseTokenFilterConfig) -> LinderaResult<Self> {
        Ok(Self::new())
    }
}

impl Default for LowercaseTokenFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl TokenFilter for LowercaseTokenFilter {
    fn name(&self) -> &'static str {
        LOWERCASE_TOKEN_FILTER_NAME
    }

    fn apply(&self, tokens: &mut Vec<Token<'_>>) -> LinderaResult<()> {
        for token in tokens.iter_mut() {
            // Skip the allocating case-fold for tokens that folding leaves
            // unchanged (e.g. any CJK-only token). The per-character check
            // mirrors str::to_lowercase, including titlecase letters and
            // multi-character mappings, so the fast path is taken only when
            // the conversion is a no-op.
            if token
                .surface
                .chars()
                .any(|c| !c.to_lowercase().eq(std::iter::once(c)))
            {
                token.surface = Cow::Owned(token.surface.to_lowercase());
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg(feature = "embed-ipadic")]
    fn test_lowercase_token_filter_apply_ipadic() {
        use std::borrow::Cow;

        use crate::token_filter::TokenFilter;
        use crate::token_filter::lowercase::LowercaseTokenFilter;
        use lindera_dictionary::viterbi::LexType;
        use lindera_segmenter::dictionary::{DictionaryKind, WordId, load_embedded_dictionary};
        use lindera_segmenter::token::Token;

        let filter = LowercaseTokenFilter::new();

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
        assert_eq!(&tokens[0].surface, "rust");
    }

    #[test]
    #[cfg(feature = "embed-ipadic")]
    fn test_lowercase_token_filter_apply_cjk_no_alloc() {
        use std::borrow::Cow;

        use crate::token_filter::TokenFilter;
        use crate::token_filter::lowercase::LowercaseTokenFilter;
        use lindera_dictionary::viterbi::LexType;
        use lindera_segmenter::dictionary::{DictionaryKind, WordId, load_embedded_dictionary};
        use lindera_segmenter::token::Token;

        let filter = LowercaseTokenFilter::new();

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

    #[test]
    #[cfg(feature = "embed-ipadic")]
    fn test_lowercase_token_filter_apply_titlecase() {
        use std::borrow::Cow;

        use crate::token_filter::TokenFilter;
        use crate::token_filter::lowercase::LowercaseTokenFilter;
        use lindera_dictionary::viterbi::LexType;
        use lindera_segmenter::dictionary::{DictionaryKind, WordId, load_embedded_dictionary};
        use lindera_segmenter::token::Token;

        let filter = LowercaseTokenFilter::new();

        let dictionary = load_embedded_dictionary(DictionaryKind::IPADIC).unwrap();

        // Titlecase letters are neither uppercase nor lowercase, but
        // str::to_lowercase changes them (issue #1723).
        let cases = [("ǅ", "ǆ"), ("ǅungla", "ǆungla"), ("ᾈ", "ᾀ")];
        let mut tokens: Vec<Token> = cases
            .iter()
            .map(|(surface, _)| {
                Token::new(
                    Cow::Borrowed(*surface),
                    0,
                    surface.len(),
                    0,
                    WordId::new(LexType::System, 4294967295),
                    &dictionary,
                    None,
                )
                .with_details(vec![Cow::Borrowed("UNK")])
            })
            .collect();

        filter.apply(&mut tokens).unwrap();

        assert_eq!(tokens.len(), cases.len());
        for (token, (_, expected)) in tokens.iter().zip(cases.iter()) {
            assert_eq!(&token.surface, expected);
        }
    }

    #[test]
    #[cfg(feature = "embed-ipadic")]
    fn test_lowercase_token_filter_matches_str_to_lowercase_for_all_scalars() {
        use std::borrow::Cow;

        use crate::token_filter::TokenFilter;
        use crate::token_filter::lowercase::LowercaseTokenFilter;
        use lindera_dictionary::viterbi::LexType;
        use lindera_segmenter::dictionary::{DictionaryKind, WordId, load_embedded_dictionary};
        use lindera_segmenter::token::Token;

        let filter = LowercaseTokenFilter::new();

        let dictionary = load_embedded_dictionary(DictionaryKind::IPADIC).unwrap();

        for codepoint in 0..=0x10FFFF {
            let Some(scalar) = char::from_u32(codepoint) else {
                continue;
            };
            let surface = scalar.to_string();
            let expected = surface.to_lowercase();
            let unchanged = expected == surface;

            let mut tokens: Vec<Token> = vec![
                Token::new(
                    Cow::Borrowed(&surface),
                    0,
                    surface.len(),
                    0,
                    WordId::new(LexType::System, 4294967295),
                    &dictionary,
                    None,
                )
                .with_details(vec![Cow::Borrowed("UNK")]),
            ];

            filter.apply(&mut tokens).unwrap();

            assert_eq!(
                &tokens[0].surface, &expected,
                "lowercase filter must match str::to_lowercase for U+{codepoint:04X}"
            );
            if unchanged {
                assert!(
                    matches!(tokens[0].surface, Cow::Borrowed(_)),
                    "unchanged scalar U+{codepoint:04X} must not be reallocated"
                );
            }
        }
    }
}
