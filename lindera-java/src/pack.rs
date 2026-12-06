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
//! A result of the N best of a text starts with its cost, an `i64`, before
//! its tokens. The surfaces of a text (`tokenizeSurfaces`) are:
//!
//! ```text
//! i32 count
//! count times: i32 start, end, byte_start, byte_end; i32 length, the surface
//! ```
//!
//! A number that does not fit an `i32`, or an array of more than
//! `i32::MAX` bytes, fails: Java cannot index it.

use lindera_binding::TokenView;
use lindera_binding::token::SurfaceView;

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

/// The bytes of the tokens of a text.
pub(crate) struct Packer {
    bytes: Vec<u8>,
}

impl Packer {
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

    /// The tokens of a text, with the UTF-16 offsets in that text.
    pub(crate) fn tokens(text: &str, views: &[TokenView]) -> NativeResult<Vec<u8>> {
        Self::tokens_at(&mut Utf16Offsets::new(text), views, None)
    }

    /// The N best results of a text, an array each, with the offsets of
    /// one table of the text.
    pub(crate) fn nbest(
        text: &str,
        results: &[(Vec<TokenView>, i64)],
    ) -> NativeResult<Vec<Vec<u8>>> {
        let mut offsets = Utf16Offsets::new(text);
        results
            .iter()
            .map(|(views, cost)| Self::tokens_at(&mut offsets, views, Some(*cost)))
            .collect()
    }

    /// The tokens of a text, with its offsets, after a cost for a result of
    /// the N best.
    fn tokens_at(
        offsets: &mut Utf16Offsets<'_>,
        views: &[TokenView],
        cost: Option<i64>,
    ) -> NativeResult<Vec<u8>> {
        let mut packer = Packer {
            bytes: Vec::with_capacity(16 + views.len() * 96),
        };
        if let Some(cost) = cost {
            packer.bytes.extend_from_slice(&cost.to_le_bytes());
        }
        packer.put_usize(views.len(), "number of tokens")?;
        for view in views {
            packer.token(view, offsets)?;
        }
        packer.finish()
    }

    /// The surfaces of the tokens of a text.
    pub(crate) fn surfaces(text: &str, views: &[SurfaceView]) -> NativeResult<Vec<u8>> {
        let mut packer = Packer {
            bytes: Vec::with_capacity(8 + views.len() * 32),
        };
        let mut offsets = Utf16Offsets::new(text);
        packer.put_usize(views.len(), "number of tokens")?;
        for view in views {
            let (start, end) = offsets.range(view.byte_start, view.byte_end);
            packer.put_usize(start, "offset")?;
            packer.put_usize(end, "offset")?;
            packer.put_usize(view.byte_start, "byte offset")?;
            packer.put_usize(view.byte_end, "byte offset")?;
            packer.put_text(&view.surface, "surface length")?;
        }
        packer.finish()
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

    fn token(&mut self, view: &TokenView, offsets: &mut Utf16Offsets<'_>) -> NativeResult<()> {
        let (start, end) = offsets.range(view.byte_start, view.byte_end);
        self.put_usize(start, "offset")?;
        self.put_usize(end, "offset")?;
        self.put_usize(view.byte_start, "byte offset")?;
        self.put_usize(view.byte_end, "byte offset")?;
        self.put_usize(view.position, "position")?;
        self.put_usize(view.position_length, "position length")?;
        self.put_i32(view.word_id as i32);
        let mut flags = 0;
        if view.is_unknown {
            flags |= UNKNOWN;
        }
        if view.dependency.is_some() {
            flags |= DEPENDENCY;
        }
        self.bytes.push(flags);
        if let Some(dependency) = &view.dependency {
            self.put_i32(dependency.sentence as i32);
            self.put_i32(dependency.bunsetsu as i32);
            self.put_i32(dependency.head.map_or(-1, |head| head as i32));
            self.bytes.push(role_code(dependency.role()));
            self.bytes
                .extend_from_slice(&dependency.score.to_le_bytes());
        }
        self.put_text(&view.surface, "surface length")?;
        self.put_usize(view.details.len(), "number of details")?;
        let length: usize = view.details.iter().map(|detail| 4 + detail.len()).sum();
        self.put_usize(length, "length of the details")?;
        for detail in &view.details {
            self.put_text(detail, "detail length")?;
        }
        Ok(())
    }
}

/// The code of a role of a token in its bunsetsu: the ordinal of
/// `dev.lindera.BunsetsuRole`.
fn role_code(role: &str) -> u8 {
    match role {
        "head" => 0,
        "function" => 1,
        "head_function" => 2,
        _ => 3,
    }
}

#[cfg(test)]
mod tests {
    use lindera::token::BunsetsuRole;
    use lindera_binding::DependencyView;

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

    fn view(surface: &str, byte_start: usize, details: &[&str]) -> TokenView {
        TokenView {
            surface: surface.to_string(),
            byte_start,
            byte_end: byte_start + surface.len(),
            position: 7,
            position_length: 2,
            word_id: u32::MAX - 1,
            is_unknown: true,
            details: details.iter().map(|detail| detail.to_string()).collect(),
            dependency: None,
        }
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
        let mut second = view("野家", 4, &[]);
        second.is_unknown = false;
        second.dependency = Some(DependencyView {
            sentence: 1,
            bunsetsu: 2,
            head: None,
            role: BunsetsuRole::HeadAndFunction,
            score: 0.25,
        });
        let bytes = Packer::tokens(text, &[view("𠮷", 0, &["名詞", "*"]), second]).unwrap();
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
        let codes: Vec<u8> = roles.iter().map(|role| role_code(role.as_str())).collect();
        assert_eq!(codes, vec![0, 1, 2, 3]);
    }

    #[test]
    fn the_surfaces_of_a_text_in_the_format() {
        let views = [
            SurfaceView {
                surface: "𠮷".into(),
                byte_start: 0,
                byte_end: 4,
            },
            SurfaceView {
                surface: "野".into(),
                byte_start: 4,
                byte_end: 7,
            },
        ];
        let bytes = Packer::surfaces("𠮷野", &views).unwrap();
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
    fn each_result_of_the_n_best_starts_with_its_cost() {
        let results = vec![(vec![view("𠮷", 0, &[])], 7_000_000_000), (vec![], -3)];
        let arrays = Packer::nbest("𠮷", &results).unwrap();
        assert_eq!(arrays.len(), 2);
        assert_eq!(arrays[0][..8], 7_000_000_000i64.to_le_bytes());
        assert_eq!(arrays[0][8..12], 1i32.to_le_bytes());
        assert_eq!(
            arrays[1],
            [(-3i64).to_le_bytes().as_slice(), &0i32.to_le_bytes()].concat()
        );
    }

    #[test]
    fn no_tokens() {
        assert_eq!(
            Packer::tokens("", &[]).unwrap(),
            0i32.to_le_bytes().to_vec()
        );
    }
}
