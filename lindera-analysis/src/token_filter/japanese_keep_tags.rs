use std::collections::HashSet;

use serde_json::Value;

use crate::token_filter::TokenFilter;
use crate::token_filter::tags::{
    TagPolicy, apply_tag_filter, normalize_japanese_tags, parse_tags, part_of_speech_offset_of,
    write_japanese_pos_key,
};
use lindera_segmenter::LinderaResult;
use lindera_segmenter::config::{Takes, check_arguments};
use lindera_segmenter::token::Token;

pub const JAPANESE_KEEP_TAGS_TOKEN_FILTER_NAME: &str = "japanese_keep_tags";

pub type JapaneseKeepTagsTokenFilterConfig = Value;

/// Keep only tokens with the specified part-of-speech tag.
///
#[derive(Clone, Debug)]
pub struct JapaneseKeepTagsTokenFilter {
    tags: HashSet<String>,
}

impl JapaneseKeepTagsTokenFilter {
    pub fn new(tags: HashSet<String>) -> Self {
        Self {
            tags: normalize_japanese_tags(tags),
        }
    }

    pub fn from_config(config: &JapaneseKeepTagsTokenFilterConfig) -> LinderaResult<Self> {
        check_arguments(
            "token filter",
            JAPANESE_KEEP_TAGS_TOKEN_FILTER_NAME,
            config,
            &[("tags", Takes::CheckedByReader)],
        )?;

        Ok(Self::new(parse_tags(config)?))
    }
}

impl TokenFilter for JapaneseKeepTagsTokenFilter {
    fn name(&self) -> &'static str {
        JAPANESE_KEEP_TAGS_TOKEN_FILTER_NAME
    }

    /// Filters tokens based on part-of-speech tags and updates the token list.
    ///
    /// # Arguments
    ///
    /// * `tokens` - A mutable reference to a vector of tokens. The tokens will be filtered in place by keeping only those with part-of-speech tags that match the configuration.
    ///
    /// # Returns
    ///
    /// Returns a `LinderaResult<()>` indicating whether the operation was successful.
    ///
    /// # Process
    ///
    /// 1. **Token Filtering**:
    ///    - The function iterates over the tokens and reads the part-of-speech tags from each token's details.
    ///    - The four details starting at the schema's `part_of_speech` field form the tag (the first four when the schema names no such field, as with ko-dic). If the token has fewer, only the available details are used.
    ///
    /// 2. **Tag Matching**:
    ///    - The tag is written into a single buffer reused across tokens, joined with commas, and checked against the set of tags specified in the configuration (`self.tags`).
    ///
    /// 3. **In-Place Retention**:
    ///    - Filtering happens in place over the original tokens vector, preserving order; only the tokens whose tags match the configuration remain.
    ///
    /// # Errors
    ///
    /// If any issue arises during token processing or filtering, the function will return an error in the form of `LinderaResult`.
    fn apply(&self, tokens: &mut Vec<Token<'_>>) -> LinderaResult<()> {
        // The key is the up-to-4 part-of-speech levels joined with `,`, read
        // from where the dictionary schema puts them (resolved once per call)
        // and written into a buffer `apply_tag_filter` reuses across tokens.
        let offset = part_of_speech_offset_of(tokens);
        apply_tag_filter(tokens, &self.tags, TagPolicy::Keep, |token, key| {
            write_japanese_pos_key(token, offset, key)
        });

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg(feature = "embed-ipadic")]
    fn test_japanese_keep_tags_token_filter_config() {
        use crate::token_filter::japanese_keep_tags::JapaneseKeepTagsTokenFilterConfig;

        let config_str = r#"
            {
                "tags": [
                    "名詞",
                    "名詞,一般",
                    "名詞,固有名詞",
                    "名詞,固有名詞,一般",
                    "名詞,固有名詞,人名",
                    "名詞,固有名詞,人名,一般",
                    "名詞,固有名詞,人名,姓",
                    "名詞,固有名詞,人名,名",
                    "名詞,固有名詞,組織",
                    "名詞,固有名詞,地域",
                    "名詞,固有名詞,地域,一般",
                    "名詞,固有名詞,地域,国",
                    "名詞,代名詞",
                    "名詞,代名詞,一般",
                    "名詞,代名詞,縮約",
                    "名詞,副詞可能",
                    "名詞,サ変接続",
                    "名詞,形容動詞語幹",
                    "名詞,数",
                    "名詞,非自立",
                    "名詞,非自立,一般",
                    "名詞,非自立,副詞可能",
                    "名詞,非自立,助動詞語幹",
                    "名詞,非自立,形容動詞語幹",
                    "名詞,特殊",
                    "名詞,特殊,助動詞語幹",
                    "名詞,接尾",
                    "名詞,接尾,一般",
                    "名詞,接尾,人名",
                    "名詞,接尾,地域",
                    "名詞,接尾,サ変接続",
                    "名詞,接尾,助動詞語幹",
                    "名詞,接尾,形容動詞語幹",
                    "名詞,接尾,副詞可能",
                    "名詞,接尾,助数詞",
                    "名詞,接続詞的",
                    "名詞,動詞非自立的",
                    "名詞,引用文字列",
                    "名詞,ナイ形容詞語幹"
                ]
            }
            "#;
        let result: Result<JapaneseKeepTagsTokenFilterConfig, _> = serde_json::from_str(config_str);
        assert!(result.is_ok());
    }

    #[test]
    #[cfg(feature = "embed-ipadic")]
    fn test_japanese_keep_tags_token_filter() {
        use crate::token_filter::japanese_keep_tags::{
            JapaneseKeepTagsTokenFilter, JapaneseKeepTagsTokenFilterConfig,
        };

        let config_str = r#"
            {
                "tags": [
                    "名詞",
                    "名詞,一般",
                    "名詞,固有名詞",
                    "名詞,固有名詞,一般",
                    "名詞,固有名詞,人名",
                    "名詞,固有名詞,人名,一般",
                    "名詞,固有名詞,人名,姓",
                    "名詞,固有名詞,人名,名",
                    "名詞,固有名詞,組織",
                    "名詞,固有名詞,地域",
                    "名詞,固有名詞,地域,一般",
                    "名詞,固有名詞,地域,国",
                    "名詞,代名詞",
                    "名詞,代名詞,一般",
                    "名詞,代名詞,縮約",
                    "名詞,副詞可能",
                    "名詞,サ変接続",
                    "名詞,形容動詞語幹",
                    "名詞,数",
                    "名詞,非自立",
                    "名詞,非自立,一般",
                    "名詞,非自立,副詞可能",
                    "名詞,非自立,助動詞語幹",
                    "名詞,非自立,形容動詞語幹",
                    "名詞,特殊",
                    "名詞,特殊,助動詞語幹",
                    "名詞,接尾",
                    "名詞,接尾,一般",
                    "名詞,接尾,人名",
                    "名詞,接尾,地域",
                    "名詞,接尾,サ変接続",
                    "名詞,接尾,助動詞語幹",
                    "名詞,接尾,形容動詞語幹",
                    "名詞,接尾,副詞可能",
                    "名詞,接尾,助数詞",
                    "名詞,接続詞的",
                    "名詞,動詞非自立的",
                    "名詞,引用文字列",
                    "名詞,ナイ形容詞語幹"
                ]
            }
            "#;
        let config: JapaneseKeepTagsTokenFilterConfig = serde_json::from_str(config_str).unwrap();
        let result = JapaneseKeepTagsTokenFilter::from_config(&config);

        assert!(result.is_ok());
    }

    /// With the SudachiDict schema the part-of-speech hierarchy is details
    /// `1..5` (`display_surface` comes first), and the tags must be matched
    /// there rather than against the leading four details (#997).
    #[test]
    #[cfg(feature = "embed-ipadic")]
    fn test_japanese_keep_tags_token_filter_apply_sudachidict_schema() {
        use std::collections::HashSet;

        use crate::token_filter::TokenFilter;
        use crate::token_filter::japanese_keep_tags::JapaneseKeepTagsTokenFilter;
        use crate::token_filter::tags::test_support::{sudachidict_schema_dictionary, tokens};

        // `令和五年に始まった。` as SudachiDict tokenizes it.
        let rows: [(&str, &[&str]); 7] = [
            (
                "令和",
                &[
                    "令和",
                    "名詞",
                    "固有名詞",
                    "一般",
                    "*",
                    "*",
                    "*",
                    "レイワ",
                    "令和",
                    "*",
                    "A",
                    "*",
                    "*",
                    "*",
                    "*",
                ],
            ),
            (
                "五",
                &[
                    "五", "名詞", "数詞", "*", "*", "*", "*", "ゴ", "五", "*", "A", "*", "*", "*",
                    "017040",
                ],
            ),
            (
                "年",
                &[
                    "年",
                    "名詞",
                    "普通名詞",
                    "助数詞可能",
                    "*",
                    "*",
                    "*",
                    "ネン",
                    "年",
                    "*",
                    "A",
                    "*",
                    "*",
                    "*",
                    "*",
                ],
            ),
            (
                "に",
                &[
                    "に",
                    "助詞",
                    "格助詞",
                    "*",
                    "*",
                    "*",
                    "*",
                    "ニ",
                    "に",
                    "*",
                    "A",
                    "*",
                    "*",
                    "*",
                    "*",
                ],
            ),
            (
                "始まっ",
                &[
                    "始まっ",
                    "動詞",
                    "一般",
                    "*",
                    "*",
                    "五段-ラ行",
                    "連用形-促音便",
                    "ハジマッ",
                    "始まる",
                    "380965",
                    "A",
                    "*",
                    "*",
                    "*",
                    "000378",
                ],
            ),
            (
                "た",
                &[
                    "た",
                    "助動詞",
                    "*",
                    "*",
                    "*",
                    "助動詞-タ",
                    "終止形-一般",
                    "タ",
                    "た",
                    "83558",
                    "A",
                    "*",
                    "*",
                    "*",
                    "*",
                ],
            ),
            (
                "。",
                &[
                    "。",
                    "補助記号",
                    "句点",
                    "*",
                    "*",
                    "*",
                    "*",
                    "。",
                    "。",
                    "*",
                    "A",
                    "*",
                    "*",
                    "*",
                    "*",
                ],
            ),
        ];
        let dictionary = sudachidict_schema_dictionary();

        let filter = JapaneseKeepTagsTokenFilter::new(HashSet::from([
            "名詞,固有名詞,一般".to_string(),
            "名詞,数詞".to_string(),
            "名詞,普通名詞,助数詞可能".to_string(),
        ]));
        let mut kept = tokens(&dictionary, &rows);
        filter.apply(&mut kept).unwrap();
        let surfaces: Vec<&str> = kept.iter().map(|t| t.surface.as_ref()).collect();
        assert_eq!(surfaces, ["令和", "五", "年"]);

        // The key no longer starts at the display surface, so a tag spelled
        // the way the old positional key came out keeps nothing.
        let filter = JapaneseKeepTagsTokenFilter::new(HashSet::from([
            "令和,名詞,固有名詞,一般".to_string(),
            "五,名詞,数詞".to_string(),
        ]));
        let mut none = tokens(&dictionary, &rows);
        filter.apply(&mut none).unwrap();
        assert!(none.is_empty());
    }

    #[test]
    #[cfg(feature = "embed-ipadic")]
    fn test_japanese_keep_tags_token_filter_apply_ipadic() {
        use std::borrow::Cow;

        use crate::token_filter::TokenFilter;
        use crate::token_filter::japanese_keep_tags::{
            JapaneseKeepTagsTokenFilter, JapaneseKeepTagsTokenFilterConfig,
        };
        use lindera_dictionary::viterbi::LexType;
        use lindera_segmenter::dictionary::{DictionaryKind, WordId, load_embedded_dictionary};
        use lindera_segmenter::token::Token;

        let config_str = r#"
            {
                "tags": [
                    "名詞",
                    "名詞,一般",
                    "名詞,固有名詞",
                    "名詞,固有名詞,一般",
                    "名詞,固有名詞,人名",
                    "名詞,固有名詞,人名,一般",
                    "名詞,固有名詞,人名,姓",
                    "名詞,固有名詞,人名,名",
                    "名詞,固有名詞,組織",
                    "名詞,固有名詞,地域",
                    "名詞,固有名詞,地域,一般",
                    "名詞,固有名詞,地域,国",
                    "名詞,代名詞",
                    "名詞,代名詞,一般",
                    "名詞,代名詞,縮約",
                    "名詞,副詞可能",
                    "名詞,サ変接続",
                    "名詞,形容動詞語幹",
                    "名詞,数",
                    "名詞,非自立",
                    "名詞,非自立,一般",
                    "名詞,非自立,副詞可能",
                    "名詞,非自立,助動詞語幹",
                    "名詞,非自立,形容動詞語幹",
                    "名詞,特殊",
                    "名詞,特殊,助動詞語幹",
                    "名詞,接尾",
                    "名詞,接尾,一般",
                    "名詞,接尾,人名",
                    "名詞,接尾,地域",
                    "名詞,接尾,サ変接続",
                    "名詞,接尾,助動詞語幹",
                    "名詞,接尾,形容動詞語幹",
                    "名詞,接尾,副詞可能",
                    "名詞,接尾,助数詞",
                    "名詞,接続詞的",
                    "名詞,動詞非自立的",
                    "名詞,引用文字列",
                    "名詞,ナイ形容詞語幹"
                ]
            }
            "#;
        let config: JapaneseKeepTagsTokenFilterConfig = serde_json::from_str(config_str).unwrap();
        let filter = JapaneseKeepTagsTokenFilter::from_config(&config).unwrap();

        let dictionary = load_embedded_dictionary(DictionaryKind::IPADIC).unwrap();

        let mut tokens: Vec<Token> = vec![
            Token::new(
                Cow::Borrowed("すもも"),
                0,
                9,
                0,
                WordId::new(LexType::System, 36165),
                &dictionary,
                None,
            )
            .with_details(vec![
                Cow::Borrowed("名詞"),
                Cow::Borrowed("一般"),
                Cow::Borrowed("*"),
                Cow::Borrowed("*"),
                Cow::Borrowed("*"),
                Cow::Borrowed("*"),
                Cow::Borrowed("すもも"),
                Cow::Borrowed("スモモ"),
                Cow::Borrowed("スモモ"),
            ]),
            Token::new(
                Cow::Borrowed("も"),
                9,
                12,
                1,
                WordId::new(LexType::System, 73246),
                &dictionary,
                None,
            )
            .with_details(vec![
                Cow::Borrowed("助詞"),
                Cow::Borrowed("係助詞"),
                Cow::Borrowed("*"),
                Cow::Borrowed("*"),
                Cow::Borrowed("*"),
                Cow::Borrowed("*"),
                Cow::Borrowed("も"),
                Cow::Borrowed("モ"),
                Cow::Borrowed("モ"),
            ]),
            Token::new(
                Cow::Borrowed("もも"),
                12,
                18,
                2,
                WordId::new(LexType::System, 74990),
                &dictionary,
                None,
            )
            .with_details(vec![
                Cow::Borrowed("名詞"),
                Cow::Borrowed("一般"),
                Cow::Borrowed("*"),
                Cow::Borrowed("*"),
                Cow::Borrowed("*"),
                Cow::Borrowed("*"),
                Cow::Borrowed("もも"),
                Cow::Borrowed("モモ"),
                Cow::Borrowed("モモ"),
            ]),
            Token::new(
                Cow::Borrowed("も"),
                18,
                21,
                3,
                WordId::new(LexType::System, 73246),
                &dictionary,
                None,
            )
            .with_details(vec![
                Cow::Borrowed("助詞"),
                Cow::Borrowed("係助詞"),
                Cow::Borrowed("*"),
                Cow::Borrowed("*"),
                Cow::Borrowed("*"),
                Cow::Borrowed("*"),
                Cow::Borrowed("も"),
                Cow::Borrowed("モ"),
                Cow::Borrowed("モ"),
            ]),
            Token::new(
                Cow::Borrowed("もも"),
                21,
                27,
                4,
                WordId::new(LexType::System, 74990),
                &dictionary,
                None,
            )
            .with_details(vec![
                Cow::Borrowed("名詞"),
                Cow::Borrowed("一般"),
                Cow::Borrowed("*"),
                Cow::Borrowed("*"),
                Cow::Borrowed("*"),
                Cow::Borrowed("*"),
                Cow::Borrowed("もも"),
                Cow::Borrowed("モモ"),
                Cow::Borrowed("モモ"),
            ]),
            Token::new(
                Cow::Borrowed("の"),
                27,
                30,
                5,
                WordId::new(LexType::System, 55831),
                &dictionary,
                None,
            )
            .with_details(vec![
                Cow::Borrowed("助詞"),
                Cow::Borrowed("連体化"),
                Cow::Borrowed("*"),
                Cow::Borrowed("*"),
                Cow::Borrowed("*"),
                Cow::Borrowed("*"),
                Cow::Borrowed("の"),
                Cow::Borrowed("ノ"),
                Cow::Borrowed("ノ"),
            ]),
            Token::new(
                Cow::Borrowed("うち"),
                30,
                36,
                6,
                WordId::new(LexType::System, 8029),
                &dictionary,
                None,
            )
            .with_details(vec![
                Cow::Borrowed("名詞"),
                Cow::Borrowed("非自立"),
                Cow::Borrowed("副詞可能"),
                Cow::Borrowed("*"),
                Cow::Borrowed("*"),
                Cow::Borrowed("*"),
                Cow::Borrowed("うち"),
                Cow::Borrowed("ウチ"),
                Cow::Borrowed("ウチ"),
            ]),
        ];

        filter.apply(&mut tokens).unwrap();

        assert_eq!(tokens.len(), 4);
        assert_eq!(&tokens[0].surface, "すもも");
        assert_eq!(&tokens[1].surface, "もも");
        assert_eq!(&tokens[2].surface, "もも");
        assert_eq!(&tokens[3].surface, "うち");
    }
}
