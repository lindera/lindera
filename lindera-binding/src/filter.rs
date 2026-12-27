//! The filters as objects of their own, for the bindings (#1699).
//!
//! In Rust a filter is an object: it is made on its own, applied on its own,
//! and appended to a tokenizer. This module gives the bindings the same, on
//! the plain values they have: [`CoreCharacterFilter`] with the
//! [`CoreFilteredText`] it returns, and [`CoreTokenFilter`], which takes and
//! returns [`TokenView`]s.
//!
//! A filter alone gives what it gives in a tokenizer, when the parts are
//! applied in the order of the tokenizer: the character filters, the
//! tokenizer without filters, the token filters, and then the correction of
//! the offsets, from the last character filter to the first.

use std::borrow::{Borrow, Cow};

use serde_json::Value;

use lindera::analysis::character_filter::{
    BoxCharacterFilter, CharacterFilterLoader, OffsetMapping,
};
use lindera::analysis::token_filter::{BoxTokenFilter, TokenFilterLoader};
use lindera::dictionary::{Dictionary, LexType, WordId};
use lindera::token::{Token, TokenDependency};

use crate::error::{CoreError, CoreResult};
use crate::token::TokenView;

/// What the offsets of a text and of its tokens count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OffsetUnit {
    /// Bytes of UTF-8, as in Rust and in most of the bindings.
    Utf8,
    /// Code units of UTF-16, the index of a string of Java and of .NET.
    Utf16,
}

/// A character filter on its own.
///
/// It does not change after it is made: several threads can apply one filter
/// at the same time, and one filter can be appended to several builders.
pub struct CoreCharacterFilter {
    filter: BoxCharacterFilter,
}

impl CoreCharacterFilter {
    /// Makes a character filter.
    ///
    /// # Arguments
    ///
    /// * `kind` - The name of the filter, as the builder and a configuration
    ///   file take it.
    /// * `args` - The arguments of the filter: an object, or `null` for none.
    ///
    /// # Returns
    ///
    /// The filter, or an error for a name that is not a character filter and
    /// for arguments the filter does not take.
    pub fn new(kind: &str, args: &Value) -> CoreResult<Self> {
        let filter = CharacterFilterLoader::load_from_value(kind, args)?;
        Ok(Self { filter })
    }

    /// Applies the filter to a text.
    ///
    /// # Arguments
    ///
    /// * `text` - The text.
    ///
    /// # Returns
    ///
    /// The filtered text, which corrects offsets to `text`, or an error the
    /// filter reports.
    pub fn apply(&self, text: &str) -> CoreResult<CoreFilteredText> {
        let mut filtered = text.to_string();
        let mapping = self.filter.apply(&mut filtered)?;
        Ok(CoreFilteredText {
            text: filtered,
            mapping,
        })
    }

    /// The filter for a builder
    /// ([`CoreTokenizerBuilder::append_character_filter_instance`](crate::CoreTokenizerBuilder::append_character_filter_instance)).
    ///
    /// # Returns
    ///
    /// A copy of the filter, which leaves this one usable.
    pub fn instance(&self) -> BoxCharacterFilter {
        self.filter.box_clone()
    }
}

/// What a character filter made of a text, with the offsets of that text.
#[derive(Debug, Clone)]
pub struct CoreFilteredText {
    text: String,
    mapping: OffsetMapping,
}

/// From where on the offsets of a filtered text are corrected by one
/// difference ([`CoreFilteredText::corrections`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OffsetCorrection {
    /// An offset in the filtered text.
    pub offset: usize,
    /// That offset in the text before the filter, for the start of a token.
    pub start: usize,
    /// The same for the end of a token.
    pub end: usize,
}

impl CoreFilteredText {
    /// The filtered text.
    ///
    /// # Returns
    ///
    /// The text, borrowed.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Corrects an offset in bytes of UTF-8, as a tokenizer with the filter
    /// corrects the offsets of its tokens.
    ///
    /// The result never decreases while `offset` increases. It can be inside
    /// a character of the text before the filter, when the filter replaced a
    /// range and `offset` is inside the replacement.
    ///
    /// # Arguments
    ///
    /// * `offset` - An offset in the filtered text. One past the end is taken
    ///   as the end.
    ///
    /// # Returns
    ///
    /// The offset in the text before the filter.
    pub fn correct_offset(&self, offset: usize) -> usize {
        let length = self.text.len();
        self.mapping.correct_offset(offset.min(length), length)
    }

    /// The correction of every offset, as a table, for the bindings that
    /// count in UTF-16 or whose filtered text is a plain value.
    ///
    /// An offset in the filtered text belongs to the last entry whose
    /// `offset` is not greater. With `distance` as the difference of the two,
    /// it is `start + distance` in the text before the filter for the start
    /// of a token, and `end + distance` for the end of one. The first entry
    /// has the offset 0. The table does not know where the filtered text
    /// ends: an offset past the end has to be taken as the end first.
    ///
    /// In UTF-8 `start` and `end` are the same, and the table gives what
    /// [`Self::correct_offset`] gives. UTF-16 cannot point inside a
    /// character: a start inside one is moved to its start, and an end to
    /// its end, as the bindings do with the tokens of a tokenizer. An offset
    /// between the two units of a character of the filtered text, which no
    /// token has, is one more than that of the character, or that of the
    /// next one if this is less. Neither of the two ever decreases.
    ///
    /// # Arguments
    ///
    /// * `original` - The text the filter was applied to.
    /// * `unit` - What the offsets count, those of `original` as well.
    ///
    /// # Returns
    ///
    /// The entries, by their offsets.
    pub fn corrections(&self, original: &str, unit: OffsetUnit) -> Vec<OffsetCorrection> {
        let mut table = Vec::new();
        let mut add = |offset: usize, start: usize, end: usize| {
            let same = table.last().is_some_and(|last: &OffsetCorrection| {
                let distance = offset - last.offset;
                (last.start + distance, last.end + distance) == (start, end)
            });
            if !same {
                table.push(OffsetCorrection { offset, start, end });
            }
        };
        // The filters do not record a replacement of as many bytes, which can
        // still have another number of units: `…` and `...`.
        let unchanged = match unit {
            OffsetUnit::Utf8 => self.mapping.is_empty(),
            OffsetUnit::Utf16 => self.text == original,
        };
        if unchanged {
            add(0, 0, 0);
            return table;
        }
        match unit {
            OffsetUnit::Utf8 => {
                // Between two replaced ranges the difference stays what it is
                // right after the first of them.
                let mut next = 0;
                let replaced = self.mapping.transformations.iter();
                for (first, last) in std::iter::once((0, 0))
                    .chain(replaced.map(|range| (range.filtered_start, range.filtered_end + 1)))
                {
                    let last = last.min(self.text.len());
                    for offset in next.max(first)..=last {
                        let corrected = self.correct_offset(offset);
                        add(offset, corrected, corrected);
                    }
                    next = next.max(last + 1);
                }
            }
            OffsetUnit::Utf16 => {
                let mut original = Utf16Cursor::new(original);
                let mut at = 0;
                let mut bounds = original.bounds(self.correct_offset(0));
                add(at, bounds.0, bounds.1);
                for (byte, ch) in self.text.char_indices() {
                    let next = original.bounds(self.correct_offset(byte + ch.len_utf8()));
                    if ch.len_utf16() == 2 {
                        add(at + 1, next.0.min(bounds.0 + 1), next.1.min(bounds.1 + 1));
                    }
                    at += ch.len_utf16();
                    add(at, next.0, next.1);
                    bounds = next;
                }
            }
        }
        table
    }
}

/// Counts the UTF-16 code units of a text up to byte offsets that go
/// forward, in one pass over the text.
struct Utf16Cursor<'a> {
    text: &'a str,
    /// The start of a character, or the end of the text.
    byte: usize,
    /// The UTF-16 offset of `byte`.
    unit: usize,
}

impl<'a> Utf16Cursor<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            text,
            byte: 0,
            unit: 0,
        }
    }

    /// The UTF-16 offsets of a byte offset. An offset past the text is the
    /// end of the text.
    ///
    /// # Arguments
    ///
    /// * `offset` - The byte offset.
    ///
    /// # Returns
    ///
    /// The offset twice, or, for one inside a character, the start and the
    /// end of the character.
    fn bounds(&mut self, offset: usize) -> (usize, usize) {
        if offset < self.byte {
            // The corrected offsets never decrease, so this is for a mapping
            // that breaks its promise: slower, and still right.
            *self = Self::new(self.text);
        }
        while let Some(ch) = self.text[self.byte..].chars().next() {
            let next = self.byte + ch.len_utf8();
            if offset < next {
                let end = if offset == self.byte {
                    self.unit
                } else {
                    self.unit + ch.len_utf16()
                };
                return (self.unit, end);
            }
            self.byte = next;
            self.unit += ch.len_utf16();
        }
        (self.unit, self.unit)
    }
}

/// A token filter on its own.
///
/// It does not change after it is made: several threads can apply one filter
/// at the same time, and one filter can be appended to several builders.
pub struct CoreTokenFilter {
    filter: BoxTokenFilter,
}

impl CoreTokenFilter {
    /// Makes a token filter.
    ///
    /// # Arguments
    ///
    /// * `kind` - The name of the filter, as the builder and a configuration
    ///   file take it.
    /// * `args` - The arguments of the filter: an object, or `null` for none.
    ///
    /// # Returns
    ///
    /// The filter, or an error for a name that is not a token filter and for
    /// arguments the filter does not take.
    pub fn new(kind: &str, args: &Value) -> CoreResult<Self> {
        let filter = TokenFilterLoader::load_from_value(kind, args)?;
        Ok(Self { filter })
    }

    /// Makes the token filter `japanese_dependency` with a model given as
    /// bytes, where a path cannot be read (a browser) or the model does not
    /// come from a file.
    ///
    /// # Arguments
    ///
    /// * `model` - The bytes of a model file of `lindera-dependency`.
    ///
    /// # Returns
    ///
    /// The filter, or an error for bytes that are not a model with a chunker
    /// and a parser.
    #[cfg(feature = "dependency")]
    pub fn from_dependency_model(model: Vec<u8>) -> CoreResult<Self> {
        use lindera::analysis::token_filter::japanese_dependency::JapaneseDependencyTokenFilter;

        let filter = JapaneseDependencyTokenFilter::from_bytes(model)?;
        Ok(Self {
            filter: BoxTokenFilter::from(filter),
        })
    }

    /// Applies the filter to tokens whose offsets count bytes of UTF-8.
    ///
    /// # Arguments
    ///
    /// * `tokens` - The tokens, or references to them, of a tokenizer or made
    ///   by a program, in the order of the text. Their details are taken as
    ///   they are: a word is
    ///   never looked up again, and a token without details is one that has
    ///   none.
    /// * `dictionary` - The dictionary of the tokens. The filters read its
    ///   schema, which names the details, and its name.
    ///
    /// # Returns
    ///
    /// The filtered tokens, or an invalid-argument error for a token whose
    /// range or position length cannot be one, or an error the filter
    /// reports. `tokens` stay as they are.
    pub fn apply<T: Borrow<TokenView>>(
        &self,
        tokens: &[T],
        dictionary: &Dictionary,
    ) -> CoreResult<Vec<TokenView>> {
        self.apply_with(tokens, dictionary, OffsetUnit::Utf8, |tokens| {
            tokens.into_iter().map(TokenView::from_token).collect()
        })
    }

    /// Applies the filter as [`Self::apply`] does, for tokens whose offsets
    /// count `unit`, and hands the filtered tokens to a function.
    ///
    /// The offsets of a token are carried as they are given, also when they
    /// do not fit its surface: tokens may leave gaps, overlap, or have a
    /// surface an earlier filter wrote. A joined token has the start of the
    /// first and the end of the last, and `korean_decompound` gives each part
    /// a range of its own when the surface is as long as the range, counted
    /// in `unit`.
    ///
    /// # Arguments
    ///
    /// * `tokens` - The tokens, or references to them. `byte_start` and
    ///   `byte_end` count `unit`.
    /// * `dictionary` - The dictionary of the tokens.
    /// * `unit` - What the offsets count.
    /// * `convert` - Makes the result from the filtered tokens, whose
    ///   `byte_start` and `byte_end` count `unit` as well.
    ///
    /// # Returns
    ///
    /// What `convert` returned, or an error as [`Self::apply`] reports it.
    pub fn apply_with<T: Borrow<TokenView>, R>(
        &self,
        tokens: &[T],
        dictionary: &Dictionary,
        unit: OffsetUnit,
        convert: impl FnOnce(Vec<Token<'_>>) -> R,
    ) -> CoreResult<R> {
        for (index, token) in tokens.iter().enumerate() {
            check(index, token.borrow(), unit)?;
        }
        let bytes = match unit {
            OffsetUnit::Utf8 => None,
            OffsetUnit::Utf16 => Some(Utf16Bytes::new(tokens)),
        };
        let mut filtered: Vec<Token<'_>> = tokens
            .iter()
            .map(|token| {
                let mut token = to_token(token.borrow(), dictionary);
                if let Some(bytes) = &bytes {
                    token.byte_start = bytes.byte(token.byte_start);
                    token.byte_end = bytes.byte(token.byte_end);
                }
                token
            })
            .collect();
        self.filter.apply(&mut filtered)?;
        if let Some(bytes) = &bytes {
            for token in &mut filtered {
                token.byte_start = bytes.unit(token.byte_start);
                token.byte_end = bytes.unit(token.byte_end);
            }
        }
        Ok(convert(filtered))
    }

    /// The filter for a builder
    /// ([`CoreTokenizerBuilder::append_token_filter_instance`](crate::CoreTokenizerBuilder::append_token_filter_instance)).
    ///
    /// # Returns
    ///
    /// A copy of the filter, which leaves this one usable.
    pub fn instance(&self) -> BoxTokenFilter {
        self.filter.box_clone()
    }
}

/// The largest offset in UTF-16: the strings of Java and of .NET are not
/// longer.
const MAX_UTF16_OFFSET: usize = i32::MAX as usize;

/// Checks a token of a program: a tokenizer gives none that fails.
///
/// # Arguments
///
/// * `index` - The index of the token among the tokens, for the message.
/// * `token` - The token.
/// * `unit` - What its offsets count.
///
/// # Returns
///
/// `Ok(())`, or an invalid-argument error that names the token.
fn check(index: usize, token: &TokenView, unit: OffsetUnit) -> CoreResult<()> {
    let error = |what: String| {
        CoreError::invalid_argument(format!("token {index} ({:?}) {what}", token.surface()))
    };
    if token.byte_end < token.byte_start {
        return Err(error(format!(
            "ends at {}, before its start at {}",
            token.byte_end, token.byte_start
        )));
    }
    if unit == OffsetUnit::Utf16 && token.byte_end > MAX_UTF16_OFFSET {
        return Err(error(format!(
            "ends at {}, past the largest offset {MAX_UTF16_OFFSET}",
            token.byte_end
        )));
    }
    if token.position_length == 0 {
        return Err(error("has the position length 0".to_string()));
    }
    Ok(())
}

/// Makes a token of Rust from a view.
///
/// # Arguments
///
/// * `view` - The view.
/// * `dictionary` - The dictionary the token refers to.
///
/// # Returns
///
/// The token. It has details, if only an empty list, so nothing looks its
/// word up in `dictionary`, which need not have it (a word of a user
/// dictionary, or one of a program).
fn to_token<'a>(view: &'a TokenView, dictionary: &'a Dictionary) -> Token<'a> {
    let lex_type = if view.is_unknown {
        LexType::Unknown
    } else {
        LexType::System
    };
    let mut token = Token::new(
        Cow::Borrowed(view.surface()),
        view.byte_start,
        view.byte_end,
        view.position,
        WordId::new(lex_type, view.word_id),
        dictionary,
        None,
    )
    .with_position_length(view.position_length)
    .with_details(view.details().map(Cow::Borrowed).collect());
    token.set_dependency(view.dependency.as_ref().map(|dependency| TokenDependency {
        sentence: dependency.sentence,
        bunsetsu: dependency.bunsetsu,
        head: dependency.head,
        role: dependency.role,
        score: dependency.score,
    }));
    token
}

/// Byte offsets for tokens whose offsets count UTF-16 code units.
///
/// The filters count bytes, and the text the units belong to is not there,
/// only the surfaces. So each unit is a byte, except for the last unit of a
/// character of a token whose surface is as long as its range: that unit
/// takes the rest of the character's bytes. The bytes always increase with
/// the units, so an offset that went to bytes comes back as it was. The range
/// of such a surface has the length of the surface in bytes, which
/// `korean_decompound` compares before it gives the parts their ranges. Only
/// a token on top of one with other characters, which one text cannot give,
/// can have a longer range: its parts take the range of the whole.
struct Utf16Bytes {
    /// The units that take more than one byte, by their offsets, each with
    /// the number of the bytes added up to it, itself included.
    wide: Vec<(usize, usize)>,
}

impl Utf16Bytes {
    fn new<T: Borrow<TokenView>>(tokens: &[T]) -> Self {
        let mut wide = Vec::new();
        for token in tokens {
            let token = token.borrow();
            let surface = token.surface();
            if surface.encode_utf16().count() != token.byte_end - token.byte_start {
                continue;
            }
            let mut unit = token.byte_start;
            for ch in surface.chars() {
                unit += ch.len_utf16();
                let added = ch.len_utf8() - ch.len_utf16();
                if added > 0 {
                    wide.push((unit - 1, added));
                }
            }
        }
        // Tokens on top of each other give a unit more than once, and the
        // first one counts (the sort is stable).
        wide.sort_by_key(|(unit, _)| *unit);
        wide.dedup_by_key(|(unit, _)| *unit);
        let mut total = 0;
        for (_, added) in &mut wide {
            total += *added;
            *added = total;
        }
        Self { wide }
    }

    /// The number of bytes added by the first units of `wide`.
    fn added(&self, count: usize) -> usize {
        count.checked_sub(1).map_or(0, |last| self.wide[last].1)
    }

    /// The byte offset of an offset in units.
    fn byte(&self, unit: usize) -> usize {
        let before = self.wide.partition_point(|(wide, _)| *wide < unit);
        unit + self.added(before)
    }

    /// The offset in units of a byte offset. One inside a character is moved
    /// to its end.
    fn unit(&self, byte: usize) -> usize {
        let before = self
            .wide
            .partition_point(|(wide, added)| wide + 1 + added <= byte);
        let unit = byte - self.added(before);
        match self.wide.get(before) {
            Some((wide, _)) if unit > *wide => wide + 1,
            _ => unit,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// A token with a surface and a range.
    fn token(surface: &str, range: (usize, usize)) -> TokenView {
        let mut view = TokenView::from_strings(surface, ["名詞"]);
        (view.byte_start, view.byte_end) = range;
        view
    }

    #[test]
    fn the_filters_can_be_shared_between_threads() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<CoreCharacterFilter>();
        assert_send_sync::<CoreFilteredText>();
        assert_send_sync::<CoreTokenFilter>();
    }

    #[test]
    fn an_offset_past_the_end_is_the_end() {
        // The first filter changes the text, and the second does not.
        for (pattern, end) in [("b", 5), ("x", 4)] {
            let filter = match CoreCharacterFilter::new(
                "regex",
                &json!({"pattern": pattern, "replacement": "bb"}),
            ) {
                Ok(filter) => filter,
                Err(error) => panic!("{error}"),
            };
            let filtered = match filter.apply("abca") {
                Ok(filtered) => filtered,
                Err(error) => panic!("{error}"),
            };
            assert_eq!(filtered.text().len(), end);
            assert_eq!(filtered.correct_offset(end), 4);
            assert_eq!(filtered.correct_offset(end + 1), 4);
            assert_eq!(filtered.correct_offset(usize::MAX), 4);
        }
    }

    #[test]
    fn a_text_a_filter_left_alone_has_one_correction() {
        let filtered = CoreFilteredText {
            text: "𠮷野家".to_string(),
            mapping: OffsetMapping::new(),
        };
        let same = OffsetCorrection {
            offset: 0,
            start: 0,
            end: 0,
        };
        for unit in [OffsetUnit::Utf8, OffsetUnit::Utf16] {
            assert_eq!(filtered.corrections("𠮷野家", unit), [same]);
        }
    }

    /// The offsets of the tokens come back as they were given, and a surface
    /// as long as its range takes its length in bytes.
    #[test]
    fn utf16_offsets_go_to_bytes_and_back() {
        let far = MAX_UTF16_OFFSET - 4;
        let tokens = [
            // In order, with every width of a character, and a gap.
            token("aé猫𠮷", (0, 5)),
            token("猫", (7, 8)),
            // A surface that a filter made longer, and one it made shorter,
            // each before one that fits.
            token("ネコカフェ", (8, 10)),
            token("ab", (10, 12)),
            token("猫", (12, 16)),
            token("月", (16, 17)),
            // On top of each other, with other characters.
            token("猫a", (20, 22)),
            token("a猫", (20, 22)),
            token("猫", (21, 22)),
            // Before the others, without a surface, and far into a text.
            token("é", (6, 7)),
            token("", (30, 30)),
            token("𠮷野", (far, far + 3)),
        ];
        let bytes = Utf16Bytes::new(&tokens);
        for token in &tokens {
            for offset in [token.byte_start, token.byte_end] {
                assert_eq!(bytes.unit(bytes.byte(offset)), offset, "{token:?}");
            }
        }
        for (index, length) in [
            (0, 10),
            (1, 3),
            (3, 2),
            (5, 3),
            (8, 3),
            (9, 2),
            (10, 0),
            (11, 7),
        ] {
            let token = &tokens[index];
            assert_eq!(token.surface().len(), length);
            assert_eq!(
                bytes.byte(token.byte_end) - bytes.byte(token.byte_start),
                length,
                "{token:?}"
            );
        }
        // Both directions never decrease, and a byte inside a character is
        // the end of the character.
        let offsets: Vec<usize> = (0..40).map(|unit| bytes.byte(unit)).collect();
        assert!(offsets.windows(2).all(|pair| pair[0] < pair[1]));
        let units: Vec<usize> = (0..60).map(|byte| bytes.unit(byte)).collect();
        assert!(units.is_sorted(), "{units:?}");
        assert_eq!(units[..11], [0, 1, 2, 2, 3, 3, 3, 4, 5, 5, 5]);
    }

    #[cfg(feature = "embed-ipadic")]
    mod with_ipadic {
        use super::*;

        fn ipadic() -> Dictionary {
            match lindera::dictionary::load_dictionary("embedded://ipadic") {
                Ok(dictionary) => dictionary,
                Err(error) => panic!("{error}"),
            }
        }

        fn lowercase() -> CoreTokenFilter {
            match CoreTokenFilter::new("lowercase", &Value::Null) {
                Ok(filter) => filter,
                Err(error) => panic!("{error}"),
            }
        }

        /// The message of an invalid argument.
        fn message<T>(result: CoreResult<T>) -> String {
            match result {
                Ok(_) => panic!("the call was accepted"),
                Err(error) => {
                    assert_eq!(error.kind(), crate::ErrorKind::InvalidArgument);
                    error.to_string()
                }
            }
        }

        /// A token a tokenizer cannot give is refused by its index.
        #[test]
        fn a_token_that_cannot_be_is_refused() {
            let (dictionary, filter) = (ipadic(), lowercase());
            let good = token("A", (0, 1));
            for unit in [OffsetUnit::Utf8, OffsetUnit::Utf16] {
                let apply = |bad: TokenView| {
                    message(
                        filter.apply_with(&[good.clone(), bad], &dictionary, unit, |tokens| {
                            tokens.len()
                        }),
                    )
                };
                assert_eq!(
                    apply(token("B", (3, 2))),
                    "token 1 (\"B\") ends at 2, before its start at 3"
                );
                let mut none = token("B", (1, 2));
                none.position_length = 0;
                assert_eq!(apply(none), "token 1 (\"B\") has the position length 0");
            }
            let far = token("B", (0, MAX_UTF16_OFFSET + 1));
            assert_eq!(
                message(
                    filter.apply_with(&[far], &dictionary, OffsetUnit::Utf16, |tokens| {
                        tokens.len()
                    })
                ),
                "token 0 (\"B\") ends at 2147483648, past the largest offset 2147483647"
            );
        }

        /// The words of the dictionary are not looked up: a token without
        /// details stays without them, whatever its word ID is.
        #[test]
        fn a_word_is_never_looked_up() {
            let dictionary = ipadic();
            for (word_id, is_unknown) in [(0, false), (0, true), (u32::MAX, false)] {
                let mut view = TokenView::from_strings("A", std::iter::empty::<&str>());
                (view.word_id, view.is_unknown) = (word_id, is_unknown);
                let views = match lowercase().apply(&[view], &dictionary) {
                    Ok(views) => views,
                    Err(error) => panic!("{error}"),
                };
                assert_eq!(views[0].surface(), "a");
                assert_eq!(views[0].details_len(), 0);
                assert_eq!(
                    (views[0].word_id, views[0].is_unknown),
                    (word_id, is_unknown)
                );
            }
        }

        #[cfg(feature = "dependency")]
        #[test]
        fn a_dependency_filter_is_made_from_the_bytes_of_a_model() {
            use crate::{CoreTokenizerBuilder, DependencyView};

            let path = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../resources/dependency/test_model_ipadic.bin"
            );
            let model = std::fs::read(path).expect("model file");
            let mut builder = CoreTokenizerBuilder::new().expect("builder");
            builder.set_dictionary("embedded://ipadic");
            let tokens = builder
                .build()
                .expect("tokenizer")
                .tokenize("彼は本を読んだ。")
                .expect("tokens");
            let dependencies = |filter: CoreResult<CoreTokenFilter>| -> Vec<DependencyView> {
                let views = filter
                    .and_then(|filter| filter.apply(&tokens, &ipadic()))
                    .expect("tokens");
                views
                    .into_iter()
                    .filter_map(|view| view.dependency)
                    .collect()
            };
            let from_bytes = dependencies(CoreTokenFilter::from_dependency_model(model));
            assert_eq!(from_bytes.len(), tokens.len());
            assert_eq!(
                from_bytes,
                dependencies(CoreTokenFilter::new(
                    "japanese_dependency",
                    &json!({ "model": path })
                ))
            );
            assert!(CoreTokenFilter::from_dependency_model(b"not a model".to_vec()).is_err());
        }
    }
}
