//! The flags `--token-filter` and `--char-filter` of `lindera tokenize`
//! (#1505): a filter by its name alone, and a flag that cannot be read.
//!
//! The tests need the embedded IPADIC:
//!
//! ```sh
//! cargo test -p lindera-cli --features train,embed-ipadic
//! ```
#![cfg(feature = "embed-ipadic")]

use assert_cmd::Command;

/// Runs `lindera tokenize` with IPADIC, the wakati output and the given
/// arguments on a text.
fn tokenize(arguments: &[&str], text: &str) -> std::process::Output {
    Command::cargo_bin("lindera")
        .expect("lindera binary should build")
        .args([
            "tokenize",
            "--dict",
            "embedded://ipadic",
            "--output",
            "wakati",
        ])
        .args(arguments)
        .write_stdin(text)
        .output()
        .unwrap()
}

/// The standard output of a run that must succeed.
fn stdout(arguments: &[&str], text: &str) -> String {
    let output = tokenize(arguments, text);
    assert!(
        output.status.success(),
        "{arguments:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

/// The standard error of a run that must fail without writing a token.
fn stderr(arguments: &[&str], text: &str) -> String {
    let output = tokenize(arguments, text);
    assert_eq!(output.status.code(), Some(1), "{arguments:?}");
    assert!(output.stdout.is_empty(), "{arguments:?}");
    String::from_utf8(output.stderr).unwrap()
}

#[test]
fn a_token_filter_is_named_by_its_name_alone() {
    // Without the filter, the tokens are the surfaces.
    assert_eq!(stdout(&[], "走った\n"), "走っ た\n");
    // A filter that has no argument.
    assert_eq!(
        stdout(&["--token-filter", "japanese_base_form"], "走った\n"),
        "走る た\n"
    );
    // As with the empty object, and with the short option.
    assert_eq!(
        stdout(&["--token-filter", "japanese_base_form:{}"], "走った\n"),
        "走る た\n"
    );
    assert_eq!(
        stdout(&["-t", "japanese_base_form"], "走った\n"),
        "走る た\n"
    );
    // Two filters, one by its name and one with arguments.
    assert_eq!(
        stdout(
            &[
                "--token-filter",
                "japanese_base_form",
                "--token-filter",
                r#"length:{"min": 2}"#,
            ],
            "走った\n"
        ),
        "走る\n"
    );
}

#[test]
fn a_character_filter_is_named_by_its_name_alone() {
    // `japanese_iteration_mark` has a default for each of its arguments,
    // and normalizes nothing with them: the output is the one of the empty
    // object, and the filter is loaded.
    let text = "時々Abc\n";
    let by_name = stdout(&["--char-filter", "japanese_iteration_mark"], text);
    assert_eq!(
        by_name,
        stdout(&["--char-filter", "japanese_iteration_mark:{}"], text)
    );
    assert_eq!(by_name, "時々 Abc\n");
    // With a token filter by its name after it.
    assert_eq!(
        stdout(
            &[
                "-c",
                "japanese_iteration_mark",
                "--token-filter",
                "lowercase"
            ],
            text
        ),
        "時々 abc\n"
    );
}

#[test]
fn a_filter_that_requires_an_argument_gives_its_own_error_for_its_name_alone() {
    assert_eq!(
        stderr(&["--token-filter", "japanese_keep_tags"], "走った\n"),
        "Error: LinderaError { kind: Deserialize, source: tags is required }\n"
    );
    assert_eq!(
        stderr(&["--char-filter", "unicode_normalize"], "走った\n"),
        "Error: LinderaError { kind: Deserialize, source: missing kind config. }\n"
    );
    assert_eq!(
        stderr(&["--token-filter", "no_such_filter"], "走った\n"),
        "Error: LinderaError { kind: Deserialize, source: unsupported token filter: no_such_filter }\n"
    );
}

#[test]
fn a_flag_that_cannot_be_read_says_which_flag_and_why() {
    // Nothing after the `:`.
    assert_eq!(
        stderr(&["--token-filter", "japanese_base_form:"], "走った\n"),
        "Error: LinderaError { kind: Args, source: token filter `japanese_base_form:`: nothing \
         follows the `:` of the filter japanese_base_form; write `japanese_base_form` for no \
         arguments, or `japanese_base_form:{\"key\": value}` }\n"
    );
    // Arguments that are not JSON.
    assert_eq!(
        stderr(&["--token-filter", "length:{min}"], "走った\n"),
        "Error: LinderaError { kind: Args, source: token filter `length:{min}`: the arguments of \
         the filter length are not JSON (key must be a string at line 1 column 2); write \
         `length` for no arguments, or `length:{\"key\": value}` }\n"
    );
    // A character filter is named as one.
    let error = stderr(&["--char-filter", "unicode_normalize:nfkc"], "走った\n");
    assert!(
        error.starts_with(
            "Error: LinderaError { kind: Args, source: character filter \
             `unicode_normalize:nfkc`: the arguments of the filter unicode_normalize are not JSON ("
        ),
        "{error}"
    );
}
