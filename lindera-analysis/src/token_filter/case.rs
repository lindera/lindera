/// Whether the lowercase mapping of Unicode changes a character.
///
/// [`str::to_lowercase`] changes a text exactly when it has such a character. The one mapping that
/// depends on the characters around it is that of `Σ`, which gives `σ` or `ς` and so always
/// changes it.
///
/// [`char::is_uppercase`] is not the same question. It is false for a titlecase letter (`ǅ`), which
/// the mapping changes, and true for characters that have no mapping (`𝐀`).
///
/// # Arguments
///
/// * `c` - The character.
///
/// # Returns
///
/// `true` if [`char::to_lowercase`] gives anything but the character itself.
pub(crate) fn changes_in_lowercase(c: char) -> bool {
    if c.is_ascii() {
        c.is_ascii_uppercase()
    } else {
        !is_cjk(c) && c.to_lowercase().ne([c])
    }
}

/// Whether the uppercase mapping of Unicode changes a character.
///
/// [`str::to_uppercase`] changes a text exactly when it has such a character.
///
/// [`char::is_lowercase`] is not the same question. It is false for a titlecase letter (`ǅ`), which
/// the mapping changes, and true for characters that have no mapping (`ª`).
///
/// # Arguments
///
/// * `c` - The character.
///
/// # Returns
///
/// `true` if [`char::to_uppercase`] gives anything but the character itself.
pub(crate) fn changes_in_uppercase(c: char) -> bool {
    if c.is_ascii() {
        c.is_ascii_lowercase()
    } else {
        !is_cjk(c) && c.to_uppercase().ne([c])
    }
}

/// Whether a character is in the blocks of the kanji, the kana and the hangul syllables, where no
/// character has a case.
///
/// The mappings are looked up in a table, which costs more than the rest of the filter for a text
/// of these characters. This leaves the lookup out for them.
///
/// # Arguments
///
/// * `c` - The character.
///
/// # Returns
///
/// `true` for U+2E80 to U+9FFF, from the CJK radicals to the CJK unified ideographs, and for the
/// hangul syllables.
fn is_cjk(c: char) -> bool {
    matches!(c, '\u{2E80}'..='\u{9FFF}' | '\u{AC00}'..='\u{D7A3}')
}
