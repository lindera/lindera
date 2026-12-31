//! Tests that read the sources of the crate: the guard of every exported
//! function, and the agreement of the sources, the header and the list of
//! symbols.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use syn::{Attribute, Expr, Item, ItemFn, Stmt, Visibility};

/// The file of the functions of the feature `test-hooks`, which are in no
/// header and in no list of symbols.
const TEST_HOOKS_FILE: &str = "test_hooks.rs";

/// An exported function, as the sources have it.
struct Exported {
    /// The file, relative to `src/`.
    file: String,
    /// The name of the function.
    name: String,
    /// What is wrong with it; empty when nothing is.
    problems: Vec<String>,
}

/// Tells whether `attrs` hold `#[unsafe(no_mangle)]` or `#[no_mangle]`.
///
/// # Arguments
///
/// * `attrs` - The attributes of a function.
///
/// # Returns
///
/// `true` when the function is exported under its own name.
fn is_no_mangle(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        if attr.path().is_ident("no_mangle") {
            return true;
        }
        if !attr.path().is_ident("unsafe") {
            return false;
        }
        let mut found = false;
        // `#[unsafe(no_mangle)]`, `#[unsafe(export_name = "...")]`, ...
        let _ = attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("no_mangle") {
                found = true;
            }
            if meta.input.peek(syn::Token![=]) {
                meta.value()?.parse::<Expr>()?;
            }
            Ok(())
        });
        found
    })
}

/// The name of the macro the body of `function` is one call of, if it is.
///
/// # Arguments
///
/// * `function` - The function.
///
/// # Returns
///
/// The last segment of the path of the macro when the body is a single macro
/// call and nothing else, otherwise `None`.
fn only_macro_of_body(function: &ItemFn) -> Option<String> {
    let [statement] = function.block.stmts.as_slice() else {
        return None;
    };
    let mac = match statement {
        Stmt::Expr(Expr::Macro(expr), None) => &expr.mac,
        Stmt::Macro(statement) if statement.semi_token.is_none() => &statement.mac,
        _ => return None,
    };
    mac.path
        .segments
        .last()
        .map(|segment| segment.ident.to_string())
}

/// Records the exported functions among `items`.
///
/// # Arguments
///
/// * `file` - The file the items are from, relative to `src/`.
/// * `items` - The items of the file, or of an inline module in it.
/// * `exported` - Receives every function with `no_mangle`.
fn collect(file: &str, items: &[Item], exported: &mut Vec<Exported>) {
    for item in items {
        match item {
            Item::Fn(function) if is_no_mangle(&function.attrs) => {
                let name = function.sig.ident.to_string();
                let mut problems = Vec::new();
                if !name.starts_with("lindera_") {
                    problems.push("its name does not start with lindera_".to_string());
                }
                if !matches!(function.vis, Visibility::Public(_)) {
                    problems.push("it is not pub".to_string());
                }
                let is_extern_c = function.sig.abi.as_ref().is_some_and(|abi| {
                    abi.name
                        .as_ref()
                        .is_none_or(|abi_name| abi_name.value() == "C")
                });
                if !is_extern_c {
                    problems.push("it is not extern \"C\"".to_string());
                }
                match only_macro_of_body(function).as_deref() {
                    Some("guard_status" | "guard_or") => {}
                    _ => problems
                        .push("its body is not one call of guard_status! or guard_or!".to_string()),
                }
                exported.push(Exported {
                    file: file.to_string(),
                    name,
                    problems,
                });
            }
            Item::Mod(module) => {
                if let Some((_, items)) = &module.content {
                    collect(file, items, exported);
                }
            }
            _ => {}
        }
    }
}

/// Lists the `.rs` files under `dir`, with the directories below it.
///
/// # Arguments
///
/// * `dir` - The directory.
/// * `files` - Receives the paths.
fn rust_files(dir: &Path, files: &mut Vec<PathBuf>) {
    let entries =
        fs::read_dir(dir).unwrap_or_else(|err| panic!("cannot list {}: {err}", dir.display()));
    for entry in entries {
        let path = entry
            .unwrap_or_else(|err| panic!("cannot list {}: {err}", dir.display()))
            .path();
        if path.is_dir() {
            rust_files(&path, files);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            files.push(path);
        }
    }
}

/// Reads the exported functions of the crate from its sources.
///
/// # Returns
///
/// Every function with `no_mangle`, in the order of the paths of the files.
fn exported_functions() -> Vec<Exported> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_files(&src, &mut files);
    files.sort();

    let mut exported = Vec::new();
    for path in &files {
        let source = fs::read_to_string(path)
            .unwrap_or_else(|err| panic!("cannot read {}: {err}", path.display()));
        let parsed = syn::parse_file(&source)
            .unwrap_or_else(|err| panic!("cannot parse {}: {err}", path.display()));
        let file = path
            .strip_prefix(&src)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");
        collect(&file, &parsed.items, &mut exported);
    }
    exported
}

/// The names of the exported functions that belong to the header: all but
/// those of the feature `test-hooks`.
///
/// # Returns
///
/// The names, sorted.
fn public_names() -> BTreeSet<String> {
    exported_functions()
        .into_iter()
        .filter(|function| function.file != TEST_HOOKS_FILE)
        .map(|function| function.name)
        .collect()
}

/// The words of `text` that are a name of a function followed by `(`.
///
/// # Arguments
///
/// * `text` - The text of a header.
///
/// # Returns
///
/// Every `lindera_...` identifier that is directly followed by `(`.
fn prototypes(text: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let bytes = text.as_bytes();
    let mut start = 0;
    while let Some(found) = text[start..].find("lindera_") {
        let begin = start + found;
        let mut end = begin;
        while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
            end += 1;
        }
        let starts_a_word =
            begin == 0 || !(bytes[begin - 1].is_ascii_alphanumeric() || bytes[begin - 1] == b'_');
        if starts_a_word && bytes.get(end) == Some(&b'(') {
            names.insert(text[begin..end].to_string());
        }
        start = end;
    }
    names
}

/// A panic that leaves an exported function aborts the process, so each of
/// them must run its body in a guard, be `pub extern "C"` and be named
/// `lindera_*`.
#[test]
fn every_exported_function_runs_in_a_guard() {
    let exported = exported_functions();

    // A walk that finds nothing must not pass: these are a function that
    // returns a status, one that returns a value, one that frees and one
    // that takes no argument.
    let names: BTreeSet<&str> = exported
        .iter()
        .map(|function| function.name.as_str())
        .collect();
    for expected in [
        "lindera_tokenizer_builder_new",
        "lindera_error_message",
        "lindera_error_free",
        "lindera_abi_version",
    ] {
        assert!(
            names.contains(expected),
            "{expected} is not among the exported functions found: {names:?}"
        );
    }

    let wrong: Vec<String> = exported
        .iter()
        .filter(|function| !function.problems.is_empty())
        .map(|function| {
            format!(
                "{}::{}: {}",
                function.file,
                function.name,
                function.problems.join("; ")
            )
        })
        .collect();
    assert!(
        wrong.is_empty(),
        "exported functions that break the rules of the boundary: {wrong:#?}"
    );
}

/// The functions of the feature `test-hooks` are found by the name of their
/// file, so one must exist there, and nowhere else may a name say it is one.
#[test]
fn test_hooks_are_in_their_file() {
    let exported = exported_functions();
    let hooks: Vec<&Exported> = exported
        .iter()
        .filter(|function| function.file == TEST_HOOKS_FILE)
        .collect();
    assert!(
        hooks
            .iter()
            .any(|function| function.name == "lindera_test_panic"),
        "lindera_test_panic is not in {TEST_HOOKS_FILE}"
    );
    let misplaced: Vec<String> = exported
        .iter()
        .filter(|function| {
            function.name.starts_with("lindera_test_") != (function.file == TEST_HOOKS_FILE)
        })
        .map(|function| format!("{}::{}", function.file, function.name))
        .collect();
    assert!(
        misplaced.is_empty(),
        "lindera_test_* functions outside {TEST_HOOKS_FILE}, or other functions in it: {misplaced:?}"
    );
}

/// `abi/symbols.txt` is the list of the symbols of the library. A function
/// that is added, renamed or removed must change it, and removing a line
/// from it is what a change of `LINDERA_ABI_VERSION` goes with.
#[test]
fn the_list_of_symbols_is_the_exported_functions() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("abi/symbols.txt");
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("cannot read {}: {err}", path.display()));
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();
    let mut sorted = lines.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(
        lines, sorted,
        "the lines of abi/symbols.txt are not sorted, or one is there twice"
    );

    let listed: BTreeSet<String> = lines.iter().map(|line| line.to_string()).collect();
    let exported = public_names();
    let not_listed: Vec<&String> = exported.difference(&listed).collect();
    let not_exported: Vec<&String> = listed.difference(&exported).collect();
    assert!(
        not_listed.is_empty() && not_exported.is_empty(),
        "abi/symbols.txt and the sources differ: exported and not listed {not_listed:?}, \
         listed and not exported {not_exported:?}"
    );
}

/// The header in the repository declares the exported functions and no
/// other. (The CI compares the whole header with what cbindgen makes; this
/// test needs no cbindgen.)
#[test]
fn the_header_declares_the_exported_functions() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("include/lindera.h");
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("cannot read {}: {err}", path.display()));
    let declared = prototypes(&text);
    let exported = public_names();
    let not_declared: Vec<&String> = exported.difference(&declared).collect();
    let not_exported: Vec<&String> = declared.difference(&exported).collect();
    assert!(
        not_declared.is_empty() && not_exported.is_empty(),
        "include/lindera.h and the sources differ: exported and not declared {not_declared:?}, \
         declared and not exported {not_exported:?}"
    );
}

/// Each example is quoted whole in a page of the documentation, in English
/// and in Japanese: `examples/tokenize.c` in the quick start,
/// `examples/build_dictionary.c` and `examples/load_from_bytes.c` in the page
/// on dictionaries, `examples/pipeline.c` and `examples/filters.c` in the page
/// on the text processing pipeline, and `examples/train_dictionary.c` and
/// `examples/train_dependency.c` in the page on training. The C tests compile
/// and run the examples, so a page that quotes one shows a program that
/// works.
#[test]
fn the_examples_are_quoted_in_the_documentation() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut missing = Vec::new();
    for (example, page) in [
        ("examples/tokenize.c", "lindera-c/quickstart.md"),
        (
            "examples/build_dictionary.c",
            "lindera-c/dictionary_management.md",
        ),
        (
            "examples/load_from_bytes.c",
            "lindera-c/dictionary_management.md",
        ),
        (
            "examples/pipeline.c",
            "lindera-c/text_processing_pipeline.md",
        ),
        (
            "examples/filters.c",
            "lindera-c/text_processing_pipeline.md",
        ),
        ("examples/train_dictionary.c", "lindera-c/training.md"),
        ("examples/train_dependency.c", "lindera-c/training.md"),
    ] {
        let program = fs::read_to_string(root.join(example))
            .unwrap_or_else(|err| panic!("cannot read {example}: {err}"))
            .replace("\r\n", "\n");
        assert!(program.contains("int main("), "{example}");
        let quoted = format!("```c\n{program}```\n");
        for book in ["../docs/src", "../docs/ja/src"] {
            let path = format!("{book}/{page}");
            let text = fs::read_to_string(root.join(&path))
                .unwrap_or_else(|err| panic!("cannot read {path}: {err}"))
                .replace("\r\n", "\n");
            if !text.contains(&quoted) {
                missing.push(format!("{path} ({example})"));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "pages that do not quote their example as it is: {missing:?}"
    );
}

#[test]
fn prototypes_finds_the_names_before_a_parenthesis() {
    let header = "\
// `lindera_abi_version()` returns this value.
#define LINDERA_ABI_VERSION 1
void lindera_error_free(struct LinderaError *error);
LinderaStatus lindera_tokenizer_builder_new(struct LinderaTokenizerBuilder **out,
                                            struct LinderaError **error);
const char *lindera_version(void);
int not_lindera_version(void);
";
    let names: Vec<String> = prototypes(header).into_iter().collect();
    assert_eq!(
        names,
        [
            "lindera_abi_version",
            "lindera_error_free",
            "lindera_tokenizer_builder_new",
            "lindera_version",
        ]
    );
}
