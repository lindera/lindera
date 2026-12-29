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
use std::collections::VecDeque;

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
    /// for arguments the filter cannot work with. Some mistakes, such as an
    /// argument that the filter does not know, are ignored with a warning in
    /// v7, and will be errors in v8.0.0.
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

    /// Corrects the start of a token, in bytes of UTF-8, as a tokenizer with
    /// the filter corrects the starts of its tokens.
    ///
    /// Where the filter deleted characters, it is the offset after them, as
    /// the token starts after them, and [`Self::correct_end_offset`] gives the
    /// one before them. Everywhere else the two are the same.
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
    pub fn correct_start_offset(&self, offset: usize) -> usize {
        let length = self.text.len();
        self.mapping
            .correct_start_offset(offset.min(length), length)
    }

    /// Corrects the end of a token, in bytes of UTF-8, as a tokenizer with the
    /// filter corrects the ends of its tokens.
    ///
    /// Where the filter deleted characters, it is the offset before them. The
    /// rest is as in [`Self::correct_start_offset`].
    ///
    /// The two methods can turn an empty range around, which ends where it
    /// starts: a tokenizer takes the corrected start for both.
    ///
    /// # Arguments
    ///
    /// * `offset` - An offset in the filtered text. One past the end is taken
    ///   as the end.
    ///
    /// # Returns
    ///
    /// The offset in the text before the filter.
    pub fn correct_end_offset(&self, offset: usize) -> usize {
        let length = self.text.len();
        self.mapping.correct_end_offset(offset.min(length), length)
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
    /// In UTF-8 the table gives what [`Self::correct_start_offset`] and
    /// [`Self::correct_end_offset`] give: `start` is more than `end` where the
    /// filter deleted characters, and the same everywhere else. UTF-16 cannot
    /// point inside a character: a start inside one is moved to its start, and
    /// an end to its end, as the bindings do with the tokens of a tokenizer.
    /// An offset between the two units of a character of the filtered text,
    /// which no token has, is one more than that of the character, or that of
    /// the next one if this is less. Neither of the two ever decreases.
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
                        add(
                            offset,
                            self.correct_start_offset(offset),
                            self.correct_end_offset(offset),
                        );
                    }
                    next = next.max(last + 1);
                }
            }
            OffsetUnit::Utf16 => {
                let mut original = Utf16Cursor::new(original);
                // The end first, which is the smaller of the two at a
                // deletion: the cursor goes forward.
                let mut bounds = |offset: usize| {
                    let (_, end) = original.bounds(self.correct_end_offset(offset));
                    (original.bounds(self.correct_start_offset(offset)), end)
                };
                let mut at = 0;
                let (mut character, end) = bounds(0);
                add(at, character.0, end);
                for (byte, ch) in self.text.char_indices() {
                    let (next, end) = bounds(byte + ch.len_utf8());
                    if ch.len_utf16() == 2 {
                        // Inside the character, so after what was deleted
                        // before it.
                        add(
                            at + 1,
                            next.0.min(character.0 + 1),
                            end.min(character.1 + 1),
                        );
                    }
                    at += ch.len_utf16();
                    add(at, next.0, end);
                    character = next;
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
    /// arguments the filter cannot work with. Some mistakes, such as an
    /// argument that the filter does not know, are ignored with a warning in
    /// v7, and will be errors in v8.0.0.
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
        self.apply_with(tokens, dictionary, |tokens| {
            tokens.into_iter().map(TokenView::from_token).collect()
        })
    }

    /// Applies the filter as [`Self::apply`] does, and hands the filtered
    /// tokens to a function.
    ///
    /// The offsets of a token are carried as they are given, also when they
    /// do not fit its surface: tokens may leave gaps, overlap, or have a
    /// surface an earlier filter wrote. A joined token has the start of the
    /// first and the end of the last, and `korean_decompound` gives each part
    /// a range of its own when the surface is as long as the range.
    ///
    /// # Arguments
    ///
    /// * `tokens` - The tokens, or references to them.
    /// * `dictionary` - The dictionary of the tokens.
    /// * `convert` - Makes the result from the filtered tokens.
    ///
    /// # Returns
    ///
    /// What `convert` returned, or an error as [`Self::apply`] reports it.
    pub fn apply_with<T: Borrow<TokenView>, R>(
        &self,
        tokens: &[T],
        dictionary: &Dictionary,
        convert: impl FnOnce(Vec<Token<'_>>) -> R,
    ) -> CoreResult<R> {
        let mut filtered = Vec::with_capacity(tokens.len());
        for (index, token) in tokens.iter().enumerate() {
            let token = token.borrow();
            check(index, token, (token.byte_start, token.byte_end))?;
            filtered.push(to_token(token, dictionary));
        }
        self.filter.apply(&mut filtered)?;
        Ok(convert(filtered))
    }

    /// Applies the filter as [`Self::apply_with`] does, for the bindings
    /// whose strings count UTF-16: each token has its offsets in UTF-16 next
    /// to those in bytes, and keeps both.
    ///
    /// The filter gives what it gives with the offsets in bytes. A token a
    /// program made can have none ([`NO_OFFSET`]); it is then its offsets in
    /// UTF-16 that say whether it overlaps another token and whether its
    /// surface is as long as its range. A token that starts before the one
    /// before it in UTF-16, as the first of the next text does, counts as
    /// one that overlaps it.
    ///
    /// # Arguments
    ///
    /// * `tokens` - The tokens, or references to them. `byte_start` and
    ///   `byte_end` are [`NO_OFFSET`] when they are not known.
    /// * `ranges` - The offsets of each token in UTF-16.
    /// * `dictionary` - The dictionary of the tokens.
    /// * `convert` - Makes the result from the filtered tokens and their
    ///   offsets in UTF-16. The `byte_start` and `byte_end` of a filtered
    ///   token are those of the tokens it was made from, or [`NO_OFFSET`]
    ///   when one of them is not known.
    ///
    /// # Returns
    ///
    /// What `convert` returned, or an error as [`Self::apply`] reports it.
    pub fn apply_utf16<T: Borrow<TokenView>, R>(
        &self,
        tokens: &[T],
        ranges: &[Utf16Range],
        dictionary: &Dictionary,
        convert: impl FnOnce(Vec<Token<'_>>, Vec<Utf16Range>) -> R,
    ) -> CoreResult<R> {
        if tokens.len() != ranges.len() {
            return Err(CoreError::invalid_argument(format!(
                "{} tokens have {} ranges",
                tokens.len(),
                ranges.len()
            )));
        }
        let mut slots = Slots::new(tokens);
        let mut filtered = Vec::with_capacity(tokens.len());
        for (index, (token, range)) in tokens.iter().zip(ranges).enumerate() {
            let token = token.borrow();
            check(index, token, (range.start, range.end))?;
            let bytes = (token.byte_start != NO_OFFSET && token.byte_end != NO_OFFSET)
                .then_some((token.byte_start, token.byte_end));
            if let Some(bytes) = bytes {
                check(index, token, bytes)?;
            }
            let mut token_in_slot = to_token(token, dictionary);
            (token_in_slot.byte_start, token_in_slot.byte_end) =
                slots.add(token.surface(), bytes, *range);
            filtered.push(token_in_slot);
        }
        self.filter.apply(&mut filtered)?;
        let ranges = filtered
            .iter_mut()
            .map(|token| {
                let (start, end) = (slots.start(token.byte_start)?, slots.end(token.byte_end)?);
                (token.byte_start, token.byte_end) =
                    start.0.zip(end.0).unwrap_or((NO_OFFSET, NO_OFFSET));
                Some(Utf16Range {
                    start: start.1,
                    end: end.1,
                })
            })
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| CoreError::runtime("the filter gave an offset that no token has"))?;
        Ok(convert(filtered, ranges))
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

/// The `byte_start` and the `byte_end` of a token whose offsets in bytes are
/// not known ([`CoreTokenFilter::apply_utf16`]).
pub const NO_OFFSET: usize = usize::MAX;

/// Where a token is in its text, in code units of UTF-16.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Utf16Range {
    /// Where the token starts.
    pub start: usize,
    /// Where the token ends (exclusive).
    pub end: usize,
}

/// Checks a token of a program: a tokenizer gives none that fails.
///
/// # Arguments
///
/// * `index` - The index of the token among the tokens, for the message.
/// * `token` - The token.
/// * `range` - Its offsets, in either unit.
///
/// # Returns
///
/// `Ok(())`, or an invalid-argument error that names the token.
fn check(index: usize, token: &TokenView, range: (usize, usize)) -> CoreResult<()> {
    let error = |what: String| {
        CoreError::invalid_argument(format!("token {index} ({:?}) {what}", token.surface()))
    };
    if range.1 < range.0 {
        return Err(error(format!(
            "ends at {}, before its start at {}",
            range.1, range.0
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

/// The offsets the tokens have while a filter runs that does not know their
/// offsets in UTF-16.
///
/// A token of the filters has one pair of offsets. So each token gets a slot,
/// a range of its own that no other token touches, and the offsets a filter
/// gives lead back to the tokens they are from, with all their offsets. This
/// needs no text, and the tokens can be from several.
///
/// The filters do two things with offsets besides copying them, and the slots
/// give what the offsets of the tokens give:
///
/// * `korean_decompound` compares the length of the range with that of the
///   surface, and counts the ranges of the parts from the start. The slot of
///   a token whose surface is as long as its range has that length, and the
///   slot of any other token has another.
/// * The filters for compound words do not join a token to one that ends
///   after its start. The slot of such a token is before all the slots so
///   far, and any other slot is after them. So is that of a token whose start
///   in UTF-16 is before the start of the token before it: the two are of
///   different texts, and what is joined of them would end before its start.
struct Slots<'a> {
    /// By their places. There is a gap between any two, so that the end of
    /// one is not the start of another.
    slots: VecDeque<Slot<'a>>,
    /// Where the first slot starts.
    first: usize,
    /// Where the next slot after all the others starts.
    next: usize,
    /// Where the token that was added last ends in bytes, when it is known,
    /// and its offsets in UTF-16.
    previous: Option<(Option<usize>, Utf16Range)>,
}

/// The slot of a token ([`Slots`]).
struct Slot<'a> {
    /// Where the slot starts.
    at: usize,
    /// How long it is.
    length: usize,
    /// The surface of the token.
    surface: &'a str,
    /// The offsets of the token in bytes, when they are known.
    bytes: Option<(usize, usize)>,
    /// The offsets of the token in UTF-16.
    range: Utf16Range,
}

/// An offset of a text in bytes, when it is known, and in UTF-16.
type BothOffsets = (Option<usize>, usize);

/// The number of UTF-16 code units of a text.
fn units(text: &str) -> usize {
    text.chars().map(char::len_utf16).sum()
}

impl<'a> Slots<'a> {
    /// Makes room for the slots of some tokens, on both sides of a place.
    ///
    /// # Arguments
    ///
    /// * `tokens` - The tokens, which are then added one by one.
    ///
    /// # Returns
    ///
    /// No slots yet.
    fn new<T: Borrow<TokenView>>(tokens: &[T]) -> Self {
        // A slot is at most one longer than the surface, and has a gap.
        let room = tokens
            .iter()
            .map(|token| token.borrow().surface().len() + 2)
            .sum();
        Self {
            slots: VecDeque::with_capacity(tokens.len()),
            first: room,
            next: room,
            previous: None,
        }
    }

    /// Adds the slot of the next token.
    ///
    /// # Arguments
    ///
    /// * `surface` - The surface of the token.
    /// * `bytes` - Its offsets in bytes, when they are known.
    /// * `range` - Its offsets in UTF-16.
    ///
    /// # Returns
    ///
    /// The start and the end of the slot.
    fn add(
        &mut self,
        surface: &'a str,
        bytes: Option<(usize, usize)>,
        range: Utf16Range,
    ) -> (usize, usize) {
        let fits = match bytes {
            Some((start, end)) => end - start == surface.len(),
            None => range.end - range.start == units(surface),
        };
        let length = surface.len() + usize::from(!fits);
        let goes_back = self.previous.is_some_and(|(end, previous)| {
            let overlaps = match (end, bytes) {
                (Some(end), Some((start, _))) => start < end,
                _ => range.start < previous.end,
            };
            overlaps || range.start < previous.start
        });
        let at = if goes_back {
            self.first -= length + 1;
            self.first
        } else {
            self.next += length + 1;
            self.next - length - 1
        };
        let slot = Slot {
            at,
            length,
            surface,
            bytes,
            range,
        };
        if goes_back {
            self.slots.push_front(slot);
        } else {
            self.slots.push_back(slot);
        }
        self.previous = Some((bytes.map(|(_, end)| end), range));
        (at, at + length)
    }

    /// The offset of a text that the start of a filtered token stands for.
    ///
    /// # Arguments
    ///
    /// * `offset` - The start a filter gave a token.
    ///
    /// # Returns
    ///
    /// The start of a token, or an offset inside one, or `None` when the
    /// offset is in no slot.
    fn start(&self, offset: usize) -> Option<BothOffsets> {
        let (slot, distance) = self.find(offset)?;
        if distance == 0 {
            return Some((slot.bytes.map(|(start, _)| start), slot.range.start));
        }
        slot.inside(distance, slot.range.start)
    }

    /// The offset of a text that the end of a filtered token stands for, as
    /// [`Self::start`].
    fn end(&self, offset: usize) -> Option<BothOffsets> {
        let (slot, distance) = self.find(offset)?;
        if distance == slot.length {
            return Some((slot.bytes.map(|(_, end)| end), slot.range.end));
        }
        slot.inside(distance, slot.range.end)
    }

    /// The slot an offset is in, and how far from its start.
    fn find(&self, offset: usize) -> Option<(&Slot<'a>, usize)> {
        let after = self.slots.partition_point(|slot| slot.at <= offset);
        let slot = self.slots.get(after.checked_sub(1)?)?;
        let distance = offset - slot.at;
        (distance <= slot.length).then_some((slot, distance))
    }
}

impl Slot<'_> {
    /// An offset between the start and the end of the token, which a filter
    /// counts in bytes of the surface.
    ///
    /// # Arguments
    ///
    /// * `distance` - How far it is from the start.
    /// * `outer` - The offset in UTF-16 when the surface is as long as the
    ///   range in bytes, and not in UTF-16: the start or the end of the token.
    ///
    /// # Returns
    ///
    /// The offset, or `None` when it cannot be counted in the surface.
    fn inside(&self, distance: usize, outer: usize) -> Option<BothOffsets> {
        if self.length != self.surface.len() {
            return None;
        }
        let before = units(self.surface.get(..distance)?);
        let fits = self.range.end - self.range.start == units(self.surface);
        Some((
            self.bytes.map(|(start, _)| start + distance),
            if fits {
                self.range.start + before
            } else {
                outer
            },
        ))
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
            for offset in [end, end + 1, usize::MAX] {
                assert_eq!(filtered.correct_start_offset(offset), 4);
                assert_eq!(filtered.correct_end_offset(offset), 4);
            }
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

    /// Tokens as they can come: their surfaces, and their offsets in bytes,
    /// when they are known, and in UTF-16.
    type Given = (&'static str, Option<(usize, usize)>, (usize, usize));

    const GIVEN: [Given; 15] = [
        // In order, with every width of a character, and a gap.
        ("aé猫𠮷", Some((0, 10)), (0, 5)),
        ("猫", Some((13, 16)), (7, 8)),
        // Surfaces that a filter made longer and shorter.
        ("ネコカフェ", Some((16, 22)), (8, 10)),
        ("猫", Some((22, 34)), (10, 14)),
        // Two parts of one character, which overlap in UTF-16 alone.
        ("m", Some((34, 36)), (14, 15)),
        ("2", Some((36, 37)), (14, 15)),
        // On top of the one before it, with other characters.
        ("aé猫𠮷", Some((13, 23)), (7, 12)),
        ("é猫𠮷", Some((14, 23)), (8, 12)),
        // The next text, whose offsets start again. The first surface is as
        // long as its range in bytes only, the second in UTF-16 only.
        ("㌢", Some((0, 3)), (0, 3)),
        ("猫", Some((3, 5)), (3, 4)),
        // Another text, which starts again in UTF-16 alone.
        ("猫", Some((6, 9)), (2, 3)),
        // Without offsets in bytes: one that fits, one that does not, one
        // without a surface, and one that is empty.
        ("猫𠮷", None, (4, 7)),
        ("猫", None, (6, 9)),
        ("", None, (9, 10)),
        ("", None, (10, 10)),
    ];

    /// The slots of the tokens, and where each is.
    fn slots() -> (Slots<'static>, Vec<(usize, usize)>) {
        let mut slots = Slots::new(&GIVEN.map(|(surface, _, range)| token(surface, range)));
        let places = GIVEN
            .iter()
            .map(|(surface, bytes, (start, end))| {
                let range = Utf16Range {
                    start: *start,
                    end: *end,
                };
                slots.add(surface, *bytes, range)
            })
            .collect();
        (slots, places)
    }

    /// Both ends of a slot lead back to the offsets of its token, and no
    /// other offset does.
    #[test]
    fn the_slot_of_a_token_leads_back_to_it() {
        let (slots, places) = slots();
        for ((surface, bytes, (start, end)), (first, last)) in GIVEN.iter().zip(&places) {
            assert_eq!(
                slots.start(*first),
                Some((bytes.map(|(start, _)| start), *start)),
                "{surface:?}"
            );
            assert_eq!(
                slots.end(*last),
                Some((bytes.map(|(_, end)| end), *end)),
                "{surface:?}"
            );
        }
        let mut taken: Vec<(usize, usize)> = places;
        taken.sort_unstable();
        assert!(taken.windows(2).all(|pair| pair[0].1 < pair[1].0));
        for offset in [taken[0].0 - 1, taken[taken.len() - 1].1 + 1] {
            assert_eq!((slots.start(offset), slots.end(offset)), (None, None));
        }
    }

    /// What the filters compare is the same for the slots: the length with
    /// that of the surface, and the start with the end of the token before.
    /// Only a token of another text, which starts before it in UTF-16 alone,
    /// does not follow it.
    #[test]
    fn the_slots_compare_as_the_offsets_do() {
        let (_, places) = slots();
        let fits: Vec<bool> = GIVEN
            .iter()
            .zip(&places)
            .map(|((surface, ..), (first, last))| last - first == surface.len())
            .collect();
        assert_eq!(
            fits,
            [
                true, true, false, false, false, true, true, true, true, false, true, true, false,
                false, true
            ]
        );
        let follows: Vec<bool> = places
            .windows(2)
            .map(|pair| pair[1].0 >= pair[0].1)
            .collect();
        assert_eq!(
            follows,
            [
                true, true, true, true, true, false, false, false, true, false, true, false, true,
                true
            ]
        );
    }

    /// A part of a token has the offsets of its characters, in both units.
    #[test]
    fn an_offset_inside_a_slot_is_one_inside_the_token() {
        let (slots, places) = slots();
        let at = places[0].0;
        // `aé猫𠮷`
        for (distance, unit) in [(1, 1), (3, 2), (6, 3)] {
            let inside = Some((Some(distance), unit));
            assert_eq!(slots.start(at + distance), inside);
            assert_eq!(slots.end(at + distance), inside);
        }
        // Without the offsets in bytes: `猫𠮷`.
        assert_eq!(slots.start(places[11].0 + 3), Some((None, 5)));
        // An offset inside a character is none.
        assert_eq!(slots.start(at + 2), None);
        // Nor is one inside a token whose surface is not as long as its
        // range: no filter counts there.
        assert_eq!(slots.end(places[2].0 + 3), None);
    }

    /// A surface as long as its range in bytes alone: its parts have offsets
    /// in bytes, and the range of the whole in UTF-16.
    #[test]
    fn a_part_that_utf16_cannot_place_has_the_range_of_the_whole() {
        let mut slots = Slots::new(&[token("ab猫", (0, 5))]);
        let (at, _) = slots.add("ab猫", Some((4, 9)), Utf16Range { start: 2, end: 4 });
        assert_eq!(slots.start(at + 2), Some((Some(6), 2)));
        assert_eq!(slots.end(at + 2), Some((Some(6), 4)));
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

        /// The surface of a token, with its offsets in bytes and in UTF-16.
        type InBoth = (String, (usize, usize), (usize, usize));

        /// Applies a filter to tokens with their offsets in UTF-16, and
        /// gives the surfaces with the offsets.
        fn in_utf16(
            filter: &CoreTokenFilter,
            tokens: &[(TokenView, (usize, usize))],
        ) -> CoreResult<Vec<InBoth>> {
            let (views, ranges): (Vec<_>, Vec<_>) = tokens
                .iter()
                .map(|(view, (start, end))| {
                    let range = Utf16Range {
                        start: *start,
                        end: *end,
                    };
                    (view, range)
                })
                .unzip();
            filter.apply_utf16(&views, &ranges, &ipadic(), |tokens, ranges| {
                tokens
                    .iter()
                    .zip(ranges)
                    .map(|(token, range)| {
                        (
                            token.surface.to_string(),
                            (token.byte_start, token.byte_end),
                            (range.start, range.end),
                        )
                    })
                    .collect()
            })
        }

        /// A token a tokenizer cannot give is refused by its index.
        #[test]
        fn a_token_that_cannot_be_is_refused() {
            let (dictionary, filter) = (ipadic(), lowercase());
            let good = token("A", (0, 1));
            let mut none = token("B", (1, 2));
            none.position_length = 0;
            for (bad, expected) in [
                (
                    token("B", (3, 2)),
                    "token 1 (\"B\") ends at 2, before its start at 3",
                ),
                (none, "token 1 (\"B\") has the position length 0"),
            ] {
                let range = (bad.byte_start, bad.byte_end);
                assert_eq!(
                    message(filter.apply(&[good.clone(), bad.clone()], &dictionary)),
                    expected
                );
                // Wrong in either unit.
                for bytes in [range, (NO_OFFSET, NO_OFFSET)] {
                    let mut bad = bad.clone();
                    (bad.byte_start, bad.byte_end) = bytes;
                    let tokens = [(good.clone(), (0, 1)), (bad, range)];
                    assert_eq!(message(in_utf16(&filter, &tokens)), expected);
                }
                let tokens = [(good.clone(), (0, 1)), (bad, (1, 2))];
                assert_eq!(message(in_utf16(&filter, &tokens)), expected);
            }
            let result = filter.apply_utf16(&[good], &[], &dictionary, |tokens, _| tokens.len());
            assert_eq!(message(result), "1 tokens have 0 ranges");
        }

        /// `㎡` is one character, and two tokens that overlap in UTF-16 alone.
        /// A filter joins them as it does in the other languages.
        #[test]
        fn the_offsets_in_bytes_say_what_overlaps() {
            let mut builder = crate::CoreTokenizerBuilder::new().expect("builder");
            builder.set_dictionary("embedded://ipadic");
            builder.append_character_filter("unicode_normalize", &json!({"kind": "nfkc"}));
            let tokens = builder
                .build()
                .expect("tokenizer")
                .tokenize("５㎡の")
                .expect("tokens");
            let given: Vec<_> = tokens
                .into_iter()
                .zip([(0, 1), (1, 2), (1, 2), (2, 3)])
                .collect();
            let compound = CoreTokenFilter::new(
                "japanese_compound_word",
                &json!({"tags": ["名詞,数", "名詞,接尾,助数詞", "名詞,一般"]}),
            )
            .expect("filter");
            let joined = |given: &[_]| in_utf16(&compound, given).expect("tokens");
            assert_eq!(
                joined(&given),
                [
                    ("5m2".to_string(), (0, 6), (0, 2)),
                    ("の".to_string(), (6, 9), (2, 3)),
                ]
            );

            // A program made one of the tokens, whose bytes are not known: it
            // overlaps the next one, and a token joined from it has none.
            let mut made = given;
            (made[1].0.byte_start, made[1].0.byte_end) = (NO_OFFSET, NO_OFFSET);
            assert_eq!(
                joined(&made),
                [
                    ("5m".to_string(), (NO_OFFSET, NO_OFFSET), (0, 2)),
                    ("2".to_string(), (5, 6), (1, 2)),
                    ("の".to_string(), (6, 9), (2, 3)),
                ]
            );
        }

        /// The tokens can be those of several texts, whose offsets start
        /// again.
        #[test]
        fn the_tokens_of_several_texts_keep_their_offsets() {
            let given = [
                (token("猫", (0, 3)), (0, 1)),
                (token("ABC", (0, 3)), (0, 3)),
                (token("𠮷", (0, 4)), (0, 2)),
            ];
            assert_eq!(
                in_utf16(&lowercase(), &given).expect("tokens"),
                [
                    ("猫".to_string(), (0, 3), (0, 1)),
                    ("abc".to_string(), (0, 3), (0, 3)),
                    ("𠮷".to_string(), (0, 4), (0, 2)),
                ]
            );
        }

        /// The next text can start again in UTF-16 alone: `大阪` is after
        /// `東京` in bytes. The two are not joined, as the end of the token
        /// would be before its start.
        #[test]
        fn the_tokens_of_two_texts_are_not_joined() {
            let compound =
                CoreTokenFilter::new("japanese_compound_word", &json!({"tags": ["名詞,一般"]}))
                    .expect("filter");
            let noun = |surface, range| {
                let mut view = TokenView::from_strings(surface, ["名詞", "一般", "*", "*"]);
                (view.byte_start, view.byte_end) = range;
                view
            };
            let (first, second) = ("Hello w 東京", "これはねえ大阪");
            assert_eq!((&first[8..14], &second[15..21]), ("東京", "大阪"));
            let given = [
                (noun("東京", (8, 14)), (8, 10)),
                (noun("大阪", (15, 21)), (5, 7)),
                (noun("城", (21, 24)), (7, 8)),
            ];
            assert_eq!(
                in_utf16(&compound, &given).expect("tokens"),
                [
                    ("東京".to_string(), (8, 14), (8, 10)),
                    ("大阪城".to_string(), (15, 24), (5, 8)),
                ]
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
