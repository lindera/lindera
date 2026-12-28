//! Text analysis chain for Lindera.
//!
//! This crate layers Lucene-style text analysis on top of the pure
//! morphological segmenter provided by the [`lindera_segmenter`] crate:
//!
//! - [`character_filter`]: transforms the input text before segmentation
//!   (with offset correction back to the original text)
//! - [`token_filter`]: transforms the tokens produced by the segmenter
//! - [`tokenizer`]: composes character filters, a
//!   [`Segmenter`](lindera_segmenter::segmenter::Segmenter), and token filters
//!   into a single pipeline, configurable programmatically or via a YAML file
//! - [`worker`]: a reusable session over that pipeline, for one thread
//! - [`worker_pool`]: sessions with one configuration, which tokenize a list
//!   of texts on several threads

pub mod character_filter;
pub mod token_filter;
pub mod tokenizer;
pub mod worker;
pub mod worker_pool;

use std::collections::HashMap;

use serde_json::Value;

use lindera_segmenter::LinderaResult;
use lindera_segmenter::config::{report, shown, shown_key};
use lindera_segmenter::error::LinderaErrorKind;

/// Reads the argument `mapping` of a filter, whose keys and values are
/// strings.
///
/// An entry with another value, such as the number 1 for `①`, is reported and
/// left out (#1728). The report names the first one, so that a mapping full of
/// numbers has one report and not one for each.
///
/// # Arguments
///
/// * `kind` - The kind of filter, for the report: `character filter` or
///   `token filter`.
/// * `name` - The name of the filter, for the report.
/// * `config` - The arguments of the filter.
///
/// # Returns
///
/// The mapping, or an error when there is none or it is not an object.
fn read_mapping(kind: &str, name: &str, config: &Value) -> LinderaResult<HashMap<String, String>> {
    let entries = config
        .get("mapping")
        .and_then(Value::as_object)
        .ok_or_else(|| {
            LinderaErrorKind::Parse.with_error(anyhow::anyhow!("mapping must be an object."))
        })?;

    let mut others = entries.iter().filter(|(_, value)| !value.is_string());
    if let Some((key, value)) = others.next() {
        let more = match others.count() {
            0 => String::new(),
            1 => " (and 1 more is not a string)".to_string(),
            count => format!(" (and {count} more are not strings)"),
        };
        report(format_args!(
            "the value of `{}` in `mapping` of the {kind} `{name}` must be a string, got {}{more}",
            shown_key(key),
            shown(value)
        ))?;
    }

    Ok(entries
        .iter()
        .filter_map(|(key, value)| Some((key.clone(), value.as_str()?.to_string())))
        .collect())
}

/// Parses a CLI-style filter flag into the filter kind and its JSON
/// arguments.
///
/// A flag has one of two forms:
///
/// - `<name>`, the name of the filter alone: the filter with no arguments,
///   which is an empty object, as `<name>:{}` is. A filter that requires an
///   argument then gives its own error.
/// - `<name>:<JSON>`: the name, and after the first `:` the arguments as
///   JSON, such as `length:{"max": 10}`.
///
/// A `:` announces arguments, so a flag that ends with it (`lowercase:`) is
/// taken as a mistake and not as a filter without arguments.
///
/// # Arguments
///
/// * `filter` - What the flag is a filter of, for the errors: `token` or
///   `character`.
/// * `cli_flag` - The flag string, e.g. `lowercase` or `length:{"max": 10}`.
///
/// # Returns
///
/// A tuple of the filter kind and the parsed JSON arguments, or an error of
/// the kind [`LinderaErrorKind::Args`] that names the flag and the filter:
/// for a flag with nothing after its `:`, and for arguments that are not
/// JSON.
fn parse_cli_flag<'a>(filter: &str, cli_flag: &'a str) -> LinderaResult<(&'a str, Value)> {
    let Some((kind, json)) = cli_flag.split_once(':') else {
        return Ok((cli_flag, Value::Object(serde_json::Map::new())));
    };
    let forms = format!(r#"write `{kind}` for no arguments, or `{kind}:{{"key": value}}`"#);
    if json.trim().is_empty() {
        return Err(LinderaErrorKind::Args.with_error(anyhow::anyhow!(
            "{filter} filter `{cli_flag}`: nothing follows the `:` of the filter {kind}; {forms}"
        )));
    }
    let args: Value = serde_json::from_str(json).map_err(|error| {
        LinderaErrorKind::Args.with_error(anyhow::anyhow!(
            "{filter} filter `{cli_flag}`: the arguments of the filter {kind} are not JSON \
             ({error}); {forms}"
        ))
    })?;

    Ok((kind, args))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_name_alone_is_a_filter_with_no_arguments() {
        assert_eq!(
            parse_cli_flag("token", "lowercase").unwrap(),
            ("lowercase", json!({}))
        );
        // The same as the empty object written out.
        assert_eq!(
            parse_cli_flag("token", "lowercase").unwrap(),
            parse_cli_flag("token", "lowercase:{}").unwrap()
        );
    }

    #[test]
    fn the_arguments_follow_the_first_colon() {
        assert_eq!(
            parse_cli_flag("token", r#"length:{"min": 2, "max": 10}"#).unwrap(),
            ("length", json!({"min": 2, "max": 10}))
        );
        // A `:` inside the arguments is theirs.
        assert_eq!(
            parse_cli_flag("character", r#"mapping:{"mapping": {"a:b": "c"}}"#).unwrap(),
            ("mapping", json!({"mapping": {"a:b": "c"}}))
        );
        // White space around the JSON is read over, as before.
        assert_eq!(
            parse_cli_flag("token", "lowercase: {} ").unwrap(),
            ("lowercase", json!({}))
        );
    }

    #[test]
    fn a_flag_that_ends_with_its_colon_is_an_error() {
        for flag in ["lowercase:", "lowercase: "] {
            let error = parse_cli_flag("token", flag).unwrap_err();
            assert_eq!(error.kind(), LinderaErrorKind::Args, "{flag:?}");
            assert_eq!(
                error.to_string(),
                format!(
                    "LinderaError(kind=Args, source=token filter `{flag}`: nothing follows the `:` \
                     of the filter lowercase; write `lowercase` for no arguments, or \
                     `lowercase:{{\"key\": value}}`)"
                ),
                "{flag:?}"
            );
        }
    }

    #[test]
    fn arguments_that_are_not_json_are_an_error_that_names_the_flag() {
        let error = parse_cli_flag("character", "regex:{pattern}").unwrap_err();
        assert_eq!(error.kind(), LinderaErrorKind::Args);
        assert_eq!(
            error.to_string(),
            "LinderaError(kind=Args, source=character filter `regex:{pattern}`: the arguments of \
             the filter regex are not JSON (key must be a string at line 1 column 2); write \
             `regex` for no arguments, or `regex:{\"key\": value}`)"
        );
        // The kind of filter is the one that is given.
        let error = parse_cli_flag("token", "length:min=2").unwrap_err();
        assert!(
            error.to_string().contains(
                "token filter `length:min=2`: the arguments of the filter length are not JSON"
            ),
            "{error}"
        );
    }
}
