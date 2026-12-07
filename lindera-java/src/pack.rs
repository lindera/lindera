//! The tokens of a text as one `byte[]`, which the Java library reads
//! (`dev.lindera.TokenReader`): one array per text, rather than a Java
//! object per token made through JNI, which takes two to three times as long.
//!
//! The format, in little-endian order:
//!
//! ```text
//! i32 count
//! count times:
//!   i32 start, end            UTF-16 offsets in the text (Utf16Offsets)
//!   i32 byte_start, byte_end  UTF-8 offsets in the text, as Lindera gives them
//!   i32 position, position_length
//!   i32 word_id               the bits of the u32
//!   u8  flags                 1: unknown, 2: a dependency follows
//!   [i32 sentence, i32 bunsetsu, i32 head (-1 for none), u8 role, f64 score]
//!   i32 surface length, the surface (UTF-8)
//!   i32 details count, i32 details length (the bytes that follow, which a
//!       reader skips until the details are read), then each detail as
//!       i32 length and UTF-8
//! ```
//!
//! The N best results of a text are one array: an `i32` count, then each
//! result as an `i32` length and its bytes, which start with its cost, an
//! `i64`, before its tokens. The surfaces of a text (`tokenizeSurfaces`)
//! are:
//!
//! ```text
//! i32 count
//! count times: i32 start, end, byte_start, byte_end; i32 length, the surface
//! ```
//!
//! A number that does not fit an `i32`, or an array of more than
//! `i32::MAX` bytes, fails: Java cannot index it.

use lindera::token::{BunsetsuRole, Token, TokenDependency};

use crate::error::{NativeError, NativeResult, code};

/// The flag of an unknown word.
const UNKNOWN: u8 = 1;
/// The flag of a token with a dependency.
const DEPENDENCY: u8 = 2;

/// The UTF-16 offsets of the byte offsets of a text: the indexes of the Java
/// string that holds it.
///
/// An offset is clamped to the text, and one inside a character is moved to
/// a bound of that character: a start to the start of the character, an end
/// to its end (a character filter that replaced a range makes such
/// offsets). The offsets of the tokens of a text mostly go forward, which
/// the struct counts from where it was; an offset before that builds a table
/// of the text, once.
pub(crate) struct Utf16Offsets<'a> {
    text: &'a str,
    /// The last byte offset counted, a bound of a character.
    byte: usize,
    /// The UTF-16 offset of `byte`.
    unit: usize,
    /// The UTF-16 offset of each byte offset, built at the first offset
    /// before `byte`.
    table: Option<Vec<u32>>,
}

impl<'a> Utf16Offsets<'a> {
    pub(crate) fn new(text: &'a str) -> Self {
        Self {
            text,
            byte: 0,
            unit: 0,
            table: None,
        }
    }

    /// The UTF-16 offsets of the start and the end of a range.
    pub(crate) fn range(&mut self, byte_start: usize, byte_end: usize) -> (usize, usize) {
        let start = self.unit_of(self.floor(byte_start));
        let end = self.unit_of(self.ceil(byte_end));
        (start, end.max(start))
    }

    /// An offset, clamped, moved to the start of its character.
    fn floor(&self, byte: usize) -> usize {
        let mut byte = byte.min(self.text.len());
        while !self.text.is_char_boundary(byte) {
            byte -= 1;
        }
        byte
    }

    /// An offset, clamped, moved to the end of its character.
    fn ceil(&self, byte: usize) -> usize {
        let mut byte = byte.min(self.text.len());
        while !self.text.is_char_boundary(byte) {
            byte += 1;
        }
        byte
    }

    /// The UTF-16 offset of a bound of a character.
    fn unit_of(&mut self, byte: usize) -> usize {
        if let Some(table) = &self.table {
            return table[byte] as usize;
        }
        if byte >= self.byte {
            self.unit += self.text[self.byte..byte]
                .chars()
                .map(char::len_utf16)
                .sum::<usize>();
            self.byte = byte;
            return self.unit;
        }
        let table = self.table.insert(Self::table(self.text));
        table[byte] as usize
    }

    /// The UTF-16 offset of each byte offset of a text (of the start of its
    /// character, inside one), and of its end.
    fn table(text: &str) -> Vec<u32> {
        let mut table = Vec::with_capacity(text.len() + 1);
        let mut unit = 0u32;
        for ch in text.chars() {
            for _ in 0..ch.len_utf8() {
                table.push(unit);
            }
            unit += ch.len_utf16() as u32;
        }
        table.push(unit);
        table
    }
}

/// An `i32` of a number, or the failure that names it.
fn int(value: usize, what: &str) -> NativeResult<i32> {
    i32::try_from(value).map_err(|_| {
        NativeError::new(
            code::RUNTIME,
            format!("the {what} {value} is too large for Java"),
        )
    })
}

/// The fields of a token that come before its surface in the format.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TokenHead<'d> {
    /// Where the token starts in its text, in bytes.
    pub(crate) byte_start: usize,
    /// Where the token ends in its text (exclusive), in bytes.
    pub(crate) byte_end: usize,
    /// The position of the token among the tokens.
    pub(crate) position: usize,
    /// The number of positions the token spans.
    pub(crate) position_length: usize,
    /// The ID of the word in the dictionary.
    pub(crate) word_id: u32,
    /// Whether the word is unknown to the dictionary.
    pub(crate) unknown: bool,
    /// The dependency the filter wrote, if any.
    pub(crate) dependency: Option<&'d TokenDependency>,
}

/// The bytes of the tokens of a text.
///
/// It packs the tokens of lindera as they are, on the thread that tokenized
/// them (the threads of a batch pack their texts): each string is copied
/// once, into the bytes, and no token is turned into owned strings first.
pub(crate) struct Packer {
    bytes: Vec<u8>,
}

impl Packer {
    fn with_capacity(capacity: usize) -> Self {
        Self {
            bytes: Vec::with_capacity(capacity),
        }
    }

    fn put_i32(&mut self, value: i32) {
        self.bytes.extend_from_slice(&value.to_le_bytes());
    }

    fn put_usize(&mut self, value: usize, what: &str) -> NativeResult<()> {
        let value = int(value, what)?;
        self.put_i32(value);
        Ok(())
    }

    fn put_text(&mut self, text: &str, what: &str) -> NativeResult<()> {
        self.put_usize(text.len(), what)?;
        self.bytes.extend_from_slice(text.as_bytes());
        Ok(())
    }

    /// Room for an `i32` that is known later, which [`Self::fill`] writes.
    ///
    /// # Returns
    ///
    /// Where the room is.
    fn room(&mut self) -> usize {
        let at = self.bytes.len();
        self.put_i32(0);
        at
    }

    /// Writes a number into the room made at `at`.
    fn fill(&mut self, at: usize, value: usize, what: &str) -> NativeResult<()> {
        let value = int(value, what)?;
        self.bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
        Ok(())
    }

    /// The tokens of a text, with the UTF-16 offsets in that text.
    ///
    /// It is a plain function, which a call for one text and the threads of
    /// a batch share, so that the loop over the tokens is compiled once.
    ///
    /// # Arguments
    ///
    /// * `text` - The text, as it was tokenized.
    /// * `tokens` - Its tokens.
    ///
    /// # Returns
    ///
    /// The bytes, or the failure of a number Java cannot hold.
    #[inline(never)]
    pub(crate) fn tokens(text: &str, tokens: Vec<Token<'_>>) -> NativeResult<Vec<u8>> {
        let mut packer = Self::with_capacity(4 + tokens.len() * 96);
        packer.token_list(&mut Utf16Offsets::new(text), tokens)?;
        packer.finish()
    }

    /// The N best results of a text as one array: the number of results,
    /// then each as its length and its bytes, which start with its cost.
    /// The results share one table of the offsets of the text.
    ///
    /// # Arguments
    ///
    /// * `text` - The text, as it was tokenized.
    /// * `results` - The tokens and the cost of each result, best first.
    ///
    /// # Returns
    ///
    /// The bytes, or the failure of a number Java cannot hold.
    #[inline(never)]
    pub(crate) fn nbest(text: &str, results: Vec<(Vec<Token<'_>>, i64)>) -> NativeResult<Vec<u8>> {
        let tokens: usize = results.iter().map(|(tokens, _)| tokens.len()).sum();
        let mut packer = Self::with_capacity(4 + results.len() * 16 + tokens * 96);
        let mut offsets = Utf16Offsets::new(text);
        packer.put_usize(results.len(), "number of results")?;
        for (tokens, cost) in results {
            let length = packer.room();
            packer.bytes.extend_from_slice(&cost.to_le_bytes());
            packer.token_list(&mut offsets, tokens)?;
            let written = packer.bytes.len() - length - 4;
            packer.fill(length, written, "length of a result")?;
        }
        packer.finish()
    }

    /// The surfaces of the tokens of a text.
    ///
    /// # Arguments
    ///
    /// * `text` - The text, as it was tokenized.
    /// * `tokens` - Its tokens, whose details are not read.
    ///
    /// # Returns
    ///
    /// The bytes, or the failure of a number Java cannot hold.
    #[inline(never)]
    pub(crate) fn surfaces(text: &str, tokens: Vec<Token<'_>>) -> NativeResult<Vec<u8>> {
        let mut packer = Self::with_capacity(4 + tokens.len() * 32);
        let mut offsets = Utf16Offsets::new(text);
        packer.put_usize(tokens.len(), "number of tokens")?;
        for token in &tokens {
            packer.surface(
                &mut offsets,
                &token.surface,
                token.byte_start,
                token.byte_end,
            )?;
        }
        packer.finish()
    }

    /// The number of tokens, then each token.
    fn token_list(
        &mut self,
        offsets: &mut Utf16Offsets<'_>,
        tokens: Vec<Token<'_>>,
    ) -> NativeResult<()> {
        self.put_usize(tokens.len(), "number of tokens")?;
        for mut token in tokens {
            let head = TokenHead {
                byte_start: token.byte_start,
                byte_end: token.byte_end,
                position: token.position,
                position_length: token.position_length,
                word_id: token.word_id.id(),
                unknown: token.word_id.is_unknown(),
                dependency: token.dependency(),
            };
            self.head(&head, &token.surface, offsets)?;
            // The details are read after the surface is written: reading
            // them borrows the token mutably.
            self.details(token.details_iter())?;
        }
        Ok(())
    }

    /// A surface with its offsets, as the surfaces of a text have it.
    fn surface(
        &mut self,
        offsets: &mut Utf16Offsets<'_>,
        surface: &str,
        byte_start: usize,
        byte_end: usize,
    ) -> NativeResult<()> {
        let (start, end) = offsets.range(byte_start, byte_end);
        self.put_usize(start, "offset")?;
        self.put_usize(end, "offset")?;
        self.put_usize(byte_start, "byte offset")?;
        self.put_usize(byte_end, "byte offset")?;
        self.put_text(surface, "surface length")
    }

    /// A token up to and including its surface.
    fn head(
        &mut self,
        head: &TokenHead<'_>,
        surface: &str,
        offsets: &mut Utf16Offsets<'_>,
    ) -> NativeResult<()> {
        let (start, end) = offsets.range(head.byte_start, head.byte_end);
        self.put_usize(start, "offset")?;
        self.put_usize(end, "offset")?;
        self.put_usize(head.byte_start, "byte offset")?;
        self.put_usize(head.byte_end, "byte offset")?;
        self.put_usize(head.position, "position")?;
        self.put_usize(head.position_length, "position length")?;
        self.put_i32(head.word_id as i32);
        let mut flags = 0;
        if head.unknown {
            flags |= UNKNOWN;
        }
        if head.dependency.is_some() {
            flags |= DEPENDENCY;
        }
        self.bytes.push(flags);
        if let Some(dependency) = head.dependency {
            self.put_i32(dependency.sentence as i32);
            self.put_i32(dependency.bunsetsu as i32);
            self.put_i32(dependency.head.map_or(-1, |head| head as i32));
            self.bytes.push(role_code(dependency.role));
            self.bytes
                .extend_from_slice(&dependency.score.to_le_bytes());
        }
        self.put_text(surface, "surface length")
    }

    /// The details of a token: their number and the length of their bytes,
    /// which are known once they are written, then each detail.
    fn details<'s>(&mut self, details: impl Iterator<Item = &'s str>) -> NativeResult<()> {
        let count = self.room();
        let length = self.room();
        let mut number = 0;
        for detail in details {
            self.put_text(detail, "detail length")?;
            number += 1;
        }
        self.fill(count, number, "number of details")?;
        let written = self.bytes.len() - length - 4;
        self.fill(length, written, "length of the details")
    }

    /// The bytes, unless Java cannot hold them.
    fn finish(self) -> NativeResult<Vec<u8>> {
        if self.bytes.len() > i32::MAX as usize {
            return Err(NativeError::new(
                code::RUNTIME,
                format!(
                    "the tokens take {} bytes, more than a Java array holds",
                    self.bytes.len()
                ),
            ));
        }
        Ok(self.bytes)
    }
}

/// The code of a role of a token in its bunsetsu: the ordinal of
/// `dev.lindera.BunsetsuRole`.
fn role_code(role: BunsetsuRole) -> u8 {
    match role {
        BunsetsuRole::Head => 0,
        BunsetsuRole::Function => 1,
        BunsetsuRole::HeadAndFunction => 2,
        BunsetsuRole::Other => 3,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use lindera::token::{BunsetsuRole, TokenDependency};

    use super::*;

    /// The UTF-16 offsets of every range of a text, the slow way.
    fn expected(text: &str, byte_start: usize, byte_end: usize) -> (usize, usize) {
        let units = |byte: usize| text[..byte].encode_utf16().count();
        let floor = |mut byte: usize| {
            byte = byte.min(text.len());
            while !text.is_char_boundary(byte) {
                byte -= 1;
            }
            byte
        };
        let ceil = |mut byte: usize| {
            byte = byte.min(text.len());
            while !text.is_char_boundary(byte) {
                byte += 1;
            }
            byte
        };
        let start = units(floor(byte_start));
        (start, units(ceil(byte_end)).max(start))
    }

    #[test]
    fn the_offsets_of_ranges_that_go_forward() {
        // 😀 and 𠮷 are 4 bytes of UTF-8 and 2 units of UTF-16; 関 is 3 and 1.
        let text = "😀関西と𠮷野家a";
        let mut offsets = Utf16Offsets::new(text);
        assert_eq!(offsets.range(0, 4), (0, 2));
        assert_eq!(offsets.range(4, 10), (2, 4));
        assert_eq!(offsets.range(13, 17), (5, 7));
        assert_eq!(offsets.range(23, 24), (9, 10));
        assert!(offsets.table.is_none(), "forward offsets need no table");
    }

    #[test]
    fn every_range_of_a_text_in_any_order() {
        let text = "a😀関西と𠮷x";
        let mut ranges = Vec::new();
        for start in 0..=text.len() + 2 {
            for end in 0..=text.len() + 2 {
                ranges.push((start, end));
            }
        }
        // Forward, then backward (the table), each with a struct of its own.
        for order in [ranges.clone(), ranges.iter().rev().copied().collect()] {
            let mut offsets = Utf16Offsets::new(text);
            for (start, end) in order {
                assert_eq!(
                    offsets.range(start, end),
                    expected(text, start, end),
                    "{start}..{end}"
                );
            }
        }
    }

    #[test]
    fn an_offset_inside_a_character_moves_to_its_bounds() {
        // ㌔ is 3 bytes: a start inside it moves back, an end forward.
        let text = "㌔メ";
        let mut offsets = Utf16Offsets::new(text);
        assert_eq!(offsets.range(1, 2), (0, 1));
        assert_eq!(offsets.range(2, 4), (0, 2));
        // Beyond the text, and an end before its start.
        assert_eq!(offsets.range(5, 100), (1, 2));
        assert_eq!(offsets.range(6, 3), (2, 2));
    }

    /// The fields of a token of the tests, before its surface.
    fn head(byte_start: usize, surface: &str) -> TokenHead<'static> {
        TokenHead {
            byte_start,
            byte_end: byte_start + surface.len(),
            position: 7,
            position_length: 2,
            word_id: u32::MAX - 1,
            unknown: true,
            dependency: None,
        }
    }

    /// Packs tokens as [`Packer::tokens`] does, through the same steps,
    /// without a dictionary.
    fn pack(text: &str, tokens: &[(&str, TokenHead<'_>, &[&str])]) -> Vec<u8> {
        let mut packer = Packer::with_capacity(0);
        let mut offsets = Utf16Offsets::new(text);
        packer.put_usize(tokens.len(), "number of tokens").unwrap();
        for (surface, head, details) in tokens {
            packer.head(head, surface, &mut offsets).unwrap();
            packer.details(details.iter().copied()).unwrap();
        }
        packer.finish().unwrap()
    }

    /// Reads the format the way the Java library does.
    struct Reader<'a> {
        bytes: &'a [u8],
        at: usize,
    }

    impl Reader<'_> {
        fn i32(&mut self) -> i32 {
            let value = i32::from_le_bytes(self.bytes[self.at..self.at + 4].try_into().unwrap());
            self.at += 4;
            value
        }
        fn i64(&mut self) -> i64 {
            let value = i64::from_le_bytes(self.bytes[self.at..self.at + 8].try_into().unwrap());
            self.at += 8;
            value
        }
        fn u8(&mut self) -> u8 {
            self.at += 1;
            self.bytes[self.at - 1]
        }
        fn f64(&mut self) -> f64 {
            let value = f64::from_le_bytes(self.bytes[self.at..self.at + 8].try_into().unwrap());
            self.at += 8;
            value
        }
        fn text(&mut self) -> String {
            let length = self.i32() as usize;
            self.at += length;
            String::from_utf8(self.bytes[self.at - length..self.at].to_vec()).unwrap()
        }
    }

    #[test]
    fn the_tokens_of_a_text_in_the_format() {
        let text = "𠮷野家";
        let dependency = TokenDependency {
            sentence: 1,
            bunsetsu: 2,
            head: None,
            role: BunsetsuRole::HeadAndFunction,
            score: 0.25,
        };
        let second = TokenHead {
            unknown: false,
            dependency: Some(&dependency),
            ..head(4, "野家")
        };
        let bytes = pack(
            text,
            &[("𠮷", head(0, "𠮷"), &["名詞", "*"]), ("野家", second, &[])],
        );
        let mut reader = Reader {
            bytes: &bytes,
            at: 0,
        };
        assert_eq!(reader.i32(), 2);

        let ints: Vec<i32> = (0..7).map(|_| reader.i32()).collect();
        assert_eq!(ints, vec![0, 2, 0, 4, 7, 2, (u32::MAX - 1) as i32]);
        assert_eq!(reader.u8(), UNKNOWN);
        assert_eq!(reader.text(), "𠮷");
        assert_eq!(reader.i32(), 2);
        assert_eq!(reader.i32(), 4 + 6 + 4 + 1);
        assert_eq!((reader.text(), reader.text()), ("名詞".into(), "*".into()));

        let ints: Vec<i32> = (0..7).map(|_| reader.i32()).collect();
        assert_eq!(ints[..4], [2, 4, 4, 10]);
        assert_eq!(reader.u8(), DEPENDENCY);
        assert_eq!((reader.i32(), reader.i32(), reader.i32()), (1, 2, -1));
        assert_eq!(reader.u8(), 2);
        assert_eq!(reader.f64(), 0.25);
        assert_eq!(reader.text(), "野家");
        assert_eq!((reader.i32(), reader.i32()), (0, 0));
        assert_eq!(reader.at, bytes.len());
    }

    #[test]
    fn each_role_has_the_ordinal_of_java() {
        let roles = [
            BunsetsuRole::Head,
            BunsetsuRole::Function,
            BunsetsuRole::HeadAndFunction,
            BunsetsuRole::Other,
        ];
        let codes: Vec<u8> = roles.into_iter().map(role_code).collect();
        assert_eq!(codes, vec![0, 1, 2, 3]);
    }

    #[test]
    fn the_surfaces_of_a_text_in_the_format() {
        let mut packer = Packer::with_capacity(0);
        let mut offsets = Utf16Offsets::new("𠮷野");
        packer.put_usize(2, "number of tokens").unwrap();
        packer.surface(&mut offsets, "𠮷", 0, 4).unwrap();
        packer.surface(&mut offsets, "野", 4, 7).unwrap();
        let bytes = packer.finish().unwrap();
        let mut reader = Reader {
            bytes: &bytes,
            at: 0,
        };
        assert_eq!(reader.i32(), 2);
        let ints: Vec<i32> = (0..4).map(|_| reader.i32()).collect();
        assert_eq!(ints, vec![0, 2, 0, 4]);
        assert_eq!(reader.text(), "𠮷");
        let ints: Vec<i32> = (0..4).map(|_| reader.i32()).collect();
        assert_eq!(ints, vec![2, 3, 4, 7]);
        assert_eq!(reader.text(), "野");
        assert_eq!(reader.at, bytes.len());
    }

    #[test]
    fn the_n_best_results_have_their_count_their_lengths_and_their_costs() {
        // Results without tokens need no dictionary: the frame alone.
        let bytes =
            Packer::nbest("𠮷", vec![(Vec::new(), 7_000_000_000), (Vec::new(), -3)]).unwrap();
        let mut reader = Reader {
            bytes: &bytes,
            at: 0,
        };
        assert_eq!(reader.i32(), 2);
        assert_eq!(reader.i32(), 8 + 4);
        assert_eq!(reader.i64(), 7_000_000_000);
        assert_eq!(reader.i32(), 0);
        assert_eq!(reader.i32(), 8 + 4);
        assert_eq!(reader.i64(), -3);
        assert_eq!(reader.i32(), 0);
        assert_eq!(reader.at, bytes.len());
        assert_eq!(
            Packer::nbest("", Vec::new()).unwrap(),
            0i32.to_le_bytes().to_vec()
        );
    }

    #[test]
    fn no_tokens() {
        assert_eq!(
            Packer::tokens("", Vec::new()).unwrap(),
            0i32.to_le_bytes().to_vec()
        );
        assert_eq!(
            Packer::surfaces("", Vec::new()).unwrap(),
            0i32.to_le_bytes().to_vec()
        );
    }

    /// The packing of the views of lindera-binding, as the layer packed
    /// them before it packed the tokens: the reference the tests with a
    /// dictionary compare the bytes with.
    #[cfg(all(feature = "embed-ipadic", feature = "dependency"))]
    pub(crate) mod reference {
        use lindera_binding::TokenView;
        use lindera_binding::token::SurfaceView;

        use super::super::Utf16Offsets;

        fn i32(bytes: &mut Vec<u8>, value: usize) {
            bytes.extend_from_slice(&i32::try_from(value).unwrap().to_le_bytes());
        }

        fn put_text(bytes: &mut Vec<u8>, text: &str) {
            i32(bytes, text.len());
            bytes.extend_from_slice(text.as_bytes());
        }

        fn role(role: &str) -> u8 {
            match role {
                "head" => 0,
                "function" => 1,
                "head_function" => 2,
                _ => 3,
            }
        }

        fn token_list(bytes: &mut Vec<u8>, offsets: &mut Utf16Offsets<'_>, views: &[TokenView]) {
            i32(bytes, views.len());
            for view in views {
                let (start, end) = offsets.range(view.byte_start, view.byte_end);
                for value in [
                    start,
                    end,
                    view.byte_start,
                    view.byte_end,
                    view.position,
                    view.position_length,
                ] {
                    i32(bytes, value);
                }
                bytes.extend_from_slice(&(view.word_id as i32).to_le_bytes());
                bytes.push(
                    u8::from(view.is_unknown) | if view.dependency.is_some() { 2 } else { 0 },
                );
                if let Some(dependency) = &view.dependency {
                    bytes.extend_from_slice(&(dependency.sentence as i32).to_le_bytes());
                    bytes.extend_from_slice(&(dependency.bunsetsu as i32).to_le_bytes());
                    bytes.extend_from_slice(
                        &dependency.head.map_or(-1, |head| head as i32).to_le_bytes(),
                    );
                    bytes.push(role(dependency.role()));
                    bytes.extend_from_slice(&dependency.score.to_le_bytes());
                }
                put_text(bytes, &view.surface);
                i32(bytes, view.details.len());
                i32(
                    bytes,
                    view.details.iter().map(|detail| 4 + detail.len()).sum(),
                );
                for detail in &view.details {
                    put_text(bytes, detail);
                }
            }
        }

        /// The bytes of the tokens of a text.
        pub(crate) fn tokens(text: &str, views: &[TokenView]) -> Vec<u8> {
            let mut bytes = Vec::new();
            token_list(&mut bytes, &mut Utf16Offsets::new(text), views);
            bytes
        }

        /// The bytes of the N best results of a text.
        pub(crate) fn nbest(text: &str, results: &[(Vec<TokenView>, i64)]) -> Vec<u8> {
            let mut offsets = Utf16Offsets::new(text);
            let mut bytes = Vec::new();
            i32(&mut bytes, results.len());
            for (views, cost) in results {
                let mut result = cost.to_le_bytes().to_vec();
                token_list(&mut result, &mut offsets, views);
                i32(&mut bytes, result.len());
                bytes.extend_from_slice(&result);
            }
            bytes
        }

        /// The bytes of the surfaces of a text.
        pub(crate) fn surfaces(text: &str, views: &[SurfaceView]) -> Vec<u8> {
            let mut offsets = Utf16Offsets::new(text);
            let mut bytes = Vec::new();
            i32(&mut bytes, views.len());
            for view in views {
                let (start, end) = offsets.range(view.byte_start, view.byte_end);
                for value in [start, end, view.byte_start, view.byte_end] {
                    i32(&mut bytes, value);
                }
                put_text(&mut bytes, &view.surface);
            }
            bytes
        }
    }
}
