//! The check of a configuration for the mistakes that its readers ignore, and
//! the warning about them.
//!
//! A configuration is a JSON value that its readers look up key by key. A key
//! that no reader looks up, and for many settings a value of another type, is
//! as if it were not there. Each reader therefore lists the keys it knows,
//! and what they take, and has the configuration checked against the list
//! (#1728).
//!
//! In v7 a mistake is a warning, and the configuration works as it always
//! did. In v8.0.0 it is an error (#1492): [`report`] alone decides that.
//!
//! The module is public for `lindera-analysis`, which reads the rest of the
//! configuration, and for the bindings, which say where a warning goes. It is
//! not a part of the API of this crate.

use std::collections::HashSet;
use std::fmt::Display;
use std::sync::{Mutex, OnceLock, PoisonError};

use lindera_crf::console::{Stream, write_line};
use serde_json::{Map, Value};

use crate::LinderaResult;

/// What a setting takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Takes {
    /// `true` or `false`.
    Boolean,
    /// An integer of 0 or more.
    UnsignedInteger,
    /// A string.
    String,
    /// A list of strings. The reader checks what is in the list.
    Strings,
    /// A list. The reader checks what is in it.
    List,
    /// Not checked here: the reader has an error of its own for a value of
    /// another type, which must not be told to be ignored.
    CheckedByReader,
}

impl Takes {
    /// Whether the reader of the setting uses the value.
    fn accepts(self, value: &Value) -> bool {
        match self {
            Self::Boolean => value.is_boolean(),
            Self::UnsignedInteger => value.is_u64(),
            Self::String => value.is_string(),
            Self::Strings | Self::List => value.is_array(),
            Self::CheckedByReader => true,
        }
    }

    /// What the setting takes, for a warning.
    fn description(self) -> &'static str {
        match self {
            Self::Boolean => "a boolean",
            Self::UnsignedInteger => "an integer of 0 or more",
            Self::String => "a string",
            Self::Strings => "a list of strings",
            Self::List => "a list",
            Self::CheckedByReader => "a value of its type",
        }
    }
}

/// A key that a mapping of the configuration can have, and what it takes.
pub type Key = (&'static str, Takes);

/// Checks a mapping of a configuration against the keys its reader knows.
///
/// # Arguments
///
/// * `place` - What the mapping is, for the report, such as `` `segmenter` ``.
/// * `mapping` - The mapping.
/// * `known` - The keys the reader knows.
///
/// # Returns
///
/// What [`report`] returns for the first mistake it does not let pass, or
/// `Ok(())`.
pub fn check_keys(place: &str, mapping: &Map<String, Value>, known: &[Key]) -> LinderaResult<()> {
    check(mapping, known, place, |key| {
        format!("unknown key `{}` in {place}, which takes", shown_key(key))
    })
}

/// Checks a part of a configuration, which is to be a mapping, against the
/// keys its reader knows.
///
/// # Arguments
///
/// * `place` - What the part is, for the report.
/// * `value` - The part. `null` stands for one that is not given.
/// * `known` - The keys the reader knows.
///
/// # Returns
///
/// As [`check_keys`]. A value that is not a mapping is a mistake too.
pub fn check_mapping(place: &str, value: &Value, known: &[Key]) -> LinderaResult<()> {
    match mapping_or_report(place, value)? {
        Some(mapping) => check_keys(place, mapping, known),
        None => Ok(()),
    }
}

/// Checks the arguments of a filter against the ones it knows.
///
/// # Arguments
///
/// * `kind` - The kind of filter: `character filter` or `token filter`.
/// * `name` - The name of the filter.
/// * `arguments` - The arguments. `null` stands for none.
/// * `known` - The arguments the filter knows.
///
/// # Returns
///
/// As [`check_mapping`].
pub fn check_arguments(
    kind: &str,
    name: &str,
    arguments: &Value,
    known: &[Key],
) -> LinderaResult<()> {
    let filter = format!("the {kind} `{name}`");
    let Some(mapping) = mapping_or_report(&format!("`args` of {filter}"), arguments)? else {
        return Ok(());
    };
    check(mapping, known, &filter, |key| {
        format!(
            "unknown argument `{}` of {filter}, which takes",
            shown_key(key)
        )
    })
}

/// Reports a mistake in a configuration that its reader ignores.
///
/// This is where it is decided what becomes of such a mistake. In v7 it is a
/// warning, and the reader goes on as if the setting were not there; in
/// v8.0.0 it will be an error (#1492).
///
/// # Arguments
///
/// * `mistake` - The mistake: the name of the key, and what was expected.
///
/// # Returns
///
/// `Ok(())` in v7.
pub fn report(mistake: impl Display) -> LinderaResult<()> {
    warn_once(&format!(
        "Warning: {mistake}; it is ignored, and will be an error in v8.0.0"
    ));
    Ok(())
}

/// Shows a value of a configuration in a report, as JSON.
///
/// # Arguments
///
/// * `value` - The value.
///
/// # Returns
///
/// The text, on one line and cut when it is long.
pub fn shown(value: &Value) -> String {
    excerpt(&value.to_string())
}

/// Shows a key of a configuration in a report. A key that is not known can be
/// any text, and one of a `mapping` often is, such as a newline to delete.
///
/// # Arguments
///
/// * `key` - The key.
///
/// # Returns
///
/// The text, on one line and cut when it is long.
pub fn shown_key(key: &str) -> String {
    excerpt(key)
}

/// Writes a warning, once per process, however often it is given.
///
/// A program may build a tokenizer for every request. Its log gets a warning
/// once, and at most 100 different ones.
///
/// The warning goes to the writer of [`set_warning_writer`], or to stderr. It
/// does not go through the `log` crate, for which the bindings install no
/// logger, so that their users see it too, as `lindera-trainer` does (#1259).
///
/// # Arguments
///
/// * `warning` - The warning, a line without its end.
pub fn warn_once(warning: &str) {
    static WRITTEN: Mutex<Option<HashSet<String>>> = Mutex::new(None);
    {
        let mut written = WRITTEN.lock().unwrap_or_else(PoisonError::into_inner);
        let written = written.get_or_insert_default();
        if written.len() >= MAX_WARNINGS || !written.insert(warning.to_string()) {
            return;
        }
    }
    // The lock is released: a write to a full stderr waits.
    match WRITER.get() {
        Some(write) => write(warning),
        None => write_line(Stream::Stderr, format_args!("{warning}")),
    }
}

/// How many different warnings are written in a process.
///
/// Configurations that a program makes up as it goes could otherwise have a
/// new warning each, and the memory for the ones that were written would grow
/// without an end.
const MAX_WARNINGS: usize = 100;

/// Where the warnings go, unless it is stderr.
static WRITER: OnceLock<fn(&str)> = OnceLock::new();

/// Sets where the warnings go, for a place where nobody sees stderr: a module
/// of WebAssembly, whose stderr goes nowhere, and an app on Android, where it
/// is discarded.
///
/// # Arguments
///
/// * `writer` - Writes a warning, a line without its end. The first writer
///   that is set stays.
pub fn set_warning_writer(writer: fn(&str)) {
    // A second writer is dropped, as described.
    let _ = WRITER.set(writer);
}

/// Checks a mapping against the keys its reader knows.
///
/// # Arguments
///
/// * `mapping` - The mapping.
/// * `known` - The keys the reader knows.
/// * `place` - What the mapping is.
/// * `unknown` - The start of the report of a key that is not known, up to
///   the list of the known ones.
///
/// # Returns
///
/// As [`check_keys`].
fn check(
    mapping: &Map<String, Value>,
    known: &[Key],
    place: &str,
    unknown: impl Fn(&str) -> String,
) -> LinderaResult<()> {
    for (key, value) in mapping {
        match known.iter().find(|(name, _)| name == key) {
            None => report(format_args!("{} {}", unknown(key), names(known)))?,
            // Nothing is ignored for `null`: the reader takes it for a setting
            // that is not given, or has an error or a meaning of its own for it.
            Some((_, takes)) if !value.is_null() && !takes.accepts(value) => {
                report(format_args!(
                    "`{key}` of {place} must be {}, got {}",
                    takes.description(),
                    shown(value)
                ))?;
            }
            Some(_) => {}
        }
    }
    Ok(())
}

/// Reads a part of a configuration that is to be a mapping, and reports
/// another value.
///
/// # Arguments
///
/// * `place` - What the part is.
/// * `value` - The part.
///
/// # Returns
///
/// The mapping, or `None` when there is none: for `null`, for an empty list,
/// which is what an empty array of PHP becomes, and after the report of
/// another value.
fn mapping_or_report<'a>(
    place: &str,
    value: &'a Value,
) -> LinderaResult<Option<&'a Map<String, Value>>> {
    match value {
        Value::Object(mapping) => return Ok(Some(mapping)),
        Value::Null => {}
        Value::Array(list) if list.is_empty() => {}
        _ => report(format_args!(
            "{place} must be a mapping, got {}",
            shown(value)
        ))?,
    }
    Ok(None)
}

/// The start of a text of a configuration, enough to find it in a file.
///
/// Control characters are escaped: a report is one line of a log, and does
/// not send a terminal what a configuration holds.
///
/// # Arguments
///
/// * `text` - The text.
///
/// # Returns
///
/// The start, with `…` when there is more.
fn excerpt(text: &str) -> String {
    const MAX_CHARS: usize = 60;
    let mut chars = text.chars();
    let mut excerpt = String::new();
    for c in chars.by_ref().take(MAX_CHARS) {
        if c.is_control() {
            excerpt.extend(c.escape_debug());
        } else {
            excerpt.push(c);
        }
    }
    if chars.next().is_some() {
        excerpt.push('…');
    }
    excerpt
}

/// The names of keys as a list in a sentence.
///
/// # Arguments
///
/// * `keys` - The keys.
///
/// # Returns
///
/// `` `a`, `b` and `c` ``, or `none`.
fn names(keys: &[Key]) -> String {
    let names: Vec<String> = keys.iter().map(|(name, _)| format!("`{name}`")).collect();
    match names.split_last() {
        None => "none".to_string(),
        Some((last, [])) => last.clone(),
        Some((last, others)) => format!("{} and {last}", others.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// The names are a list that can be read in a sentence, for any number.
    #[test]
    fn names_are_a_list_in_a_sentence() {
        let known = [
            ("a", Takes::Boolean),
            ("b", Takes::String),
            ("c", Takes::List),
        ];
        assert_eq!(names(&known[..0]), "none");
        assert_eq!(names(&known[..1]), "`a`");
        assert_eq!(names(&known[..2]), "`a` and `b`");
        assert_eq!(names(&known), "`a`, `b` and `c`");
    }

    /// A value is shown on one line, and cut at a character.
    #[test]
    fn a_long_value_is_cut() {
        assert_eq!(shown(&json!("two\nlines")), r#""two\nlines""#);
        // The quote and 59 characters.
        assert_eq!(
            shown(&json!("あ".repeat(100))),
            format!("\"{}…", "あ".repeat(59))
        );
        assert_eq!(
            shown(&json!("あ".repeat(58))),
            format!("\"{}\"", "あ".repeat(58))
        );
    }

    /// A key is shown on one line too, whatever characters it has.
    #[test]
    fn a_key_is_one_line() {
        assert_eq!(shown_key("ＡＢＣ がぎ"), "ＡＢＣ がぎ");
        assert_eq!(shown_key("a\r\n\u{1b}[31m\u{85}"), r"a\r\n\u{1b}[31m\u{85}");
        assert_eq!(shown_key(&"あ".repeat(60)), "あ".repeat(60));
        assert_eq!(shown_key(&"あ".repeat(61)), format!("{}…", "あ".repeat(60)));
    }

    /// What a setting takes is what its reader uses.
    #[test]
    fn a_setting_accepts_what_its_reader_uses() {
        let values = [
            json!(true),
            json!(0),
            json!(-1),
            json!(2.0),
            json!("true"),
            json!(["a"]),
            json!({"a": 1}),
        ];
        let accepted = |takes: Takes| -> Vec<usize> {
            (0..values.len())
                .filter(|&i| takes.accepts(&values[i]))
                .collect()
        };
        assert_eq!(accepted(Takes::Boolean), [0]);
        assert_eq!(accepted(Takes::UnsignedInteger), [1]);
        assert_eq!(accepted(Takes::String), [4]);
        assert_eq!(accepted(Takes::Strings), [5]);
        assert_eq!(accepted(Takes::List), [5]);
        assert_eq!(accepted(Takes::CheckedByReader), [0, 1, 2, 3, 4, 5, 6]);
    }
}
