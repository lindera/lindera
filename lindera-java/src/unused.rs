//! The public functions of `lindera-binding` that the JNI layer does not
//! call, each with the reason. The test reads the sources: a function that
//! `lindera-binding` gains, or that the layer starts to call, fails it until
//! the list says so, so that the layer does not miss what the other bindings
//! get.

use std::fs;
use std::path::Path;

/// The functions the layer does not call, by their file, and why.
const UNUSED: [(&str, &str, &str); 49] = [
    (
        "argument.rs",
        "argument_too_deep_message",
        "for bindings that read nested values of a dynamic language; Java passes JSON text",
    ),
    (
        "argument.rs",
        "integer_argument",
        "for numbers of a dynamic language; the types of Java fix the range, which the layer checks",
    ),
    (
        "argument.rs",
        "integer_argument_from_f64",
        "as integer_argument",
    ),
    (
        "argument.rs",
        "integer_argument_message",
        "as integer_argument",
    ),
    (
        "argument.rs",
        "non_negative_float_argument",
        "the setters of CoreTrainerConfig check the numbers of a training",
    ),
    (
        "argument.rs",
        "positive_float_argument",
        "the setters of CoreParserTrainerConfig check the cost of a training of a parser",
    ),
    (
        "argument.rs",
        "unit_interval_argument",
        "as non_negative_float_argument",
    ),
    (
        "dependency_trainer.rs",
        "set_columns",
        "the layer does not train a dependency model yet: a later pull request of #1544 adds it",
    ),
    (
        "dependency_trainer.rs",
        "set_max_iterations",
        "as set_columns",
    ),
    ("dependency_trainer.rs", "set_threads", "as set_columns"),
    (
        "dependency_trainer.rs",
        "set_sentences_only",
        "as set_columns",
    ),
    ("dependency_trainer.rs", "set_features", "as set_columns"),
    ("dependency_trainer.rs", "set_algorithm", "as set_columns"),
    ("dependency_trainer.rs", "set_cost", "as set_columns"),
    ("dependency_trainer.rs", "set_iterations", "as set_columns"),
    ("dependency_trainer.rs", "set_averaged", "as set_columns"),
    ("dependency_trainer.rs", "set_pairs", "as set_columns"),
    ("dependency_trainer.rs", "set_min_support", "as set_columns"),
    ("dependency_trainer.rs", "set_bits", "as set_columns"),
    ("dependency_trainer.rs", "set_min_count", "as set_columns"),
    (
        "dependency_trainer.rs",
        "set_pair_threshold",
        "as set_columns",
    ),
    (
        "dependency_trainer.rs",
        "set_quantization",
        "as set_columns",
    ),
    ("dependency_trainer.rs", "set_seed", "as set_columns"),
    ("dependency_trainer.rs", "train_chunker", "as set_columns"),
    ("dependency_trainer.rs", "train_parser", "as set_columns"),
    (
        "error.rs",
        "as_str",
        "the layer gives Java the code of a kind (error::code_of), not its name",
    ),
    (
        "error.rs",
        "validation",
        "the layer makes its errors with NativeError",
    ),
    ("error.rs", "runtime", "as validation"),
    (
        "schema.rs",
        "default_dictionary_fields",
        "CoreSchema::create_default gives the same fields",
    ),
    (
        "schema.rs",
        "as_str",
        "the layer gives Java the ordinal of a field type, whose enum has the names",
    ),
    (
        "schema.rs",
        "field_count",
        "Java counts the fields it reads",
    ),
    (
        "schema.rs",
        "as_lindera",
        "a conversion between Rust types, which the layer does not need",
    ),
    ("schema.rs", "into_lindera", "as as_lindera"),
    (
        "token.rs",
        "from_dependency",
        "the layer packs the tokens of lindera, and makes no views",
    ),
    ("token.rs", "from_token", "as from_dependency"),
    (
        "token.rs",
        "from_strings",
        "for views that do not come from a token (the tests of other bindings); the layer packs the tokens of lindera",
    ),
    (
        "tokenizer.rs",
        "append_token_filter_instance",
        "for filters made in the language (Python); Java names a filter of the library",
    ),
    (
        "tokenizer.rs",
        "append_dependency_filter",
        "for a model given as bytes (WebAssembly); Java names the model file in the arguments",
    ),
    (
        "tokenizer.rs",
        "build_with_dictionaries",
        "for a builder with dictionaries that are loaded (WebAssembly); Tokenizer.create covers it",
    ),
    (
        "tokenizer.rs",
        "from_segmenter",
        "Tokenizer.create uses from_segmenter_with_space_penalty",
    ),
    (
        "tokenizer.rs",
        "from_tokenizer",
        "the layer makes no lindera Tokenizer of its own",
    ),
    (
        "tokenizer.rs",
        "tokenize",
        "the layer packs the tokens of lindera into the bytes Java reads, with the methods that hand them to a function, on the threads of a batch; the views are for bindings that make a value of each field",
    ),
    ("tokenizer.rs", "tokenize_surfaces", "as tokenize"),
    ("tokenizer.rs", "tokenize_nbest", "as tokenize"),
    ("tokenizer.rs", "tokenize_batch", "as tokenize"),
    ("tokenizer.rs", "tokenize_surfaces_batch", "as tokenize"),
    ("tokenizer.rs", "tokenize_nbest_batch", "as tokenize"),
    (
        "trainer.rs",
        "max_iter",
        "Java does not read a configuration of a training back",
    ),
    ("trainer.rs", "elastic_net_l1_ratio", "as max_iter"),
];

/// Whether a text has a name as a word of its own.
fn has_word(text: &str, name: &str) -> bool {
    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    text.match_indices(name).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + name.len()..].chars().next();
        !before.is_some_and(is_word) && !after.is_some_and(is_word)
    })
}

/// A source without its tests, with the line endings of Unix: a checkout of
/// Windows has CRLF, which the search of the tests must see as LF.
fn without_tests(text: &str) -> String {
    let text = text.replace("\r\n", "\n");
    match text.find("#[cfg(test)]\nmod tests") {
        Some(at) => text[..at].to_string(),
        None => text,
    }
}

/// The Rust sources of a directory, each with its name, without their tests.
fn sources(directory: &Path) -> Vec<(String, String)> {
    let mut files: Vec<_> = fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "rs"))
        .collect();
    files.sort();
    files
        .into_iter()
        .map(|path| {
            (
                path.file_name().unwrap().to_string_lossy().into_owned(),
                without_tests(&fs::read_to_string(&path).unwrap()),
            )
        })
        .collect()
}

/// The names of the public functions of a source.
fn public_functions(text: &str) -> Vec<String> {
    text.match_indices("pub fn ")
        .map(|(at, found)| {
            text[at + found.len()..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect()
        })
        .collect()
}

#[test]
fn every_public_function_of_lindera_binding_is_called_or_listed() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let layer: String = sources(&manifest.join("src"))
        .into_iter()
        .filter(|(name, _)| name != "unused.rs")
        .map(|(_, text)| text)
        .collect();
    let mut unused = Vec::new();
    for (file, text) in sources(&manifest.join("../lindera-binding/src")) {
        for function in public_functions(&text) {
            if !has_word(&layer, &function) && !unused.contains(&(file.clone(), function.clone())) {
                unused.push((file.clone(), function));
            }
        }
    }
    let listed: Vec<(String, String)> = UNUSED
        .iter()
        .map(|(file, function, _)| (file.to_string(), function.to_string()))
        .collect();
    assert_eq!(
        unused, listed,
        "the functions of lindera-binding the layer does not call, and the list"
    );
}

#[test]
fn the_tests_of_a_source_are_left_out_whatever_its_line_endings() {
    for newline in ["\n", "\r\n"] {
        let text = [
            "pub fn kept() {}",
            "#[cfg(test)]",
            "mod tests { fn left() {} }",
        ]
        .join(newline);
        assert_eq!(without_tests(&text), "pub fn kept() {}\n");
    }
}

#[test]
fn a_word_is_found_alone() {
    assert!(has_word("x.eta()", "eta"));
    assert!(!has_word("x.beta()", "eta"));
    assert!(!has_word("eta_max", "eta"));
}
