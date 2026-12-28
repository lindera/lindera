//! The warnings about the mistakes in a configuration that its readers ignore
//! (#1728). They go to stderr, once per process, so each test has a process of
//! its own that makes them, and reads what it wrote.
#![cfg(feature = "embed-ipadic")]

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

use lindera_analysis::character_filter::CharacterFilterLoader;
use lindera_analysis::token_filter::TokenFilterLoader;
use lindera_analysis::tokenizer::{Tokenizer, TokenizerBuilder};
use lindera_segmenter::segmenter::Segmenter;
use serde_json::{Value, json};

/// Set for the process that makes the warnings, to what it is to do.
const CHILD: &str = "LINDERA_CONFIG_MISTAKES_CHILD";
/// Starts a line of stderr after which the warnings of a part of the work
/// follow, and names the part.
const PART: &str = "PART ";
/// The end of every warning.
const END: &str = "; it is ignored, and will be an error in v8.0.0";

/// Configurations with mistakes, and the warnings about them without their
/// start and [`END`]. The dictionary is added to each.
fn mistakes() -> Vec<(Value, Vec<&'static str>)> {
    let segmenter = |key: &str, value: Value| json!({"segmenter": {key: value}});
    let character =
        |kind: &str, args: Value| json!({"character_filters": [{"kind": kind, "args": args}]});
    let token = |kind: &str, args: Value| json!({"token_filters": [{"kind": kind, "args": args}]});
    let penalty = json!({
        "kanji_penalty_length_threshold": 2,
        "kanji_penalty_length_penalty": 3000,
        "other_penalty_length_threshold": 7,
        "other_penalty_length_penalty": 1700,
        "kanji_penalty": 1,
    });
    vec![
        // The top level.
        (
            json!({"token_filter": [{"kind": "uppercase"}]}),
            vec![
                "unknown key `token_filter` in the tokenizer configuration, which takes `segmenter`, `character_filters` and `token_filters`",
            ],
        ),
        (
            json!({"token_filters": {"kind": "uppercase"}, "character_filters": "regex"}),
            vec![
                "`character_filters` of the tokenizer configuration must be a list, got \"regex\"",
                "`token_filters` of the tokenizer configuration must be a list, got {\"kind\":\"uppercase\"}",
            ],
        ),
        // A filter in the lists.
        (
            json!({"token_filters": ["uppercase", {"kind": "uppercase"}, null, {"name": "uppercase"}]}),
            vec![
                "`token_filters[0]` must be a mapping with `kind`, got \"uppercase\"",
                "`token_filters[2]` must be a mapping with `kind`, got null",
                "unknown key `name` in `token_filters[3]`, which takes `kind` and `args`",
                "`token_filters[3]` has no `kind`",
            ],
        ),
        (
            json!({"character_filters": [{"args": {}}, {"kind": null}, {"kind": 1}]}),
            vec![
                "`character_filters[0]` has no `kind`",
                "`character_filters[1]` has no `kind`",
                "`kind` of `character_filters[2]` must be a string, got 1",
            ],
        ),
        (
            json!({"token_filters": [{"kind": "length", "arg": {"min": 2}}]}),
            vec!["unknown key `arg` in `token_filters[0]`, which takes `kind` and `args`"],
        ),
        // The segmenter.
        (
            segmenter("keep_whitespaces", json!(true)),
            vec![
                "unknown key `keep_whitespaces` in `segmenter`, which takes `mode`, `dictionary`, `user_dictionary`, `use_mmap`, `keep_whitespace`, `skip_whitespace`, `max_grouping_len`, `unknown_word_ladder`, `break_characters` and `space_penalty`",
            ],
        ),
        (
            segmenter("user_dictionary", json!(["a.csv"])),
            vec!["`user_dictionary` of `segmenter` must be a string, got [\"a.csv\"]"],
        ),
        (
            segmenter("use_mmap", json!("no")),
            vec!["`use_mmap` of `segmenter` must be a boolean, got \"no\""],
        ),
        (
            segmenter("keep_whitespace", json!("true")),
            vec!["`keep_whitespace` of `segmenter` must be a boolean, got \"true\""],
        ),
        (
            segmenter("max_grouping_len", json!(-1)),
            vec!["`max_grouping_len` of `segmenter` must be an integer of 0 or more, got -1"],
        ),
        (
            segmenter("unknown_word_ladder", json!(0)),
            vec!["`unknown_word_ladder` of `segmenter` must be a boolean, got 0"],
        ),
        (
            segmenter("mode", json!({"decompose": penalty})),
            vec![
                "unknown key `kanji_penalty` in `decompose` of `mode`, which takes `kanji_penalty_length_threshold`, `kanji_penalty_length_penalty`, `other_penalty_length_threshold` and `other_penalty_length_penalty`",
            ],
        ),
        (
            segmenter(
                "space_penalty",
                json!({"rule": 1, "rules": [{"pos": ["名詞"], "cost": 1}, {"pos": [], "cost": 1, "costs": 1}]}),
            ),
            vec![
                "unknown key `rule` in `space_penalty`, which takes `rules`",
                "unknown key `costs` in `rules[1]` of `space_penalty`, which takes `pos` and `cost`",
            ],
        ),
        // The arguments of the filters.
        (
            token("length", json!({"minimum": 2})),
            vec![
                "unknown argument `minimum` of the token filter `length`, which takes `min` and `max`",
            ],
        ),
        (
            token("length", json!({"min": "2", "max": 2.0})),
            vec![
                "`max` of the token filter `length` must be an integer of 0 or more, got 2.0",
                "`min` of the token filter `length` must be an integer of 0 or more, got \"2\"",
            ],
        ),
        (
            token("length", json!([2])),
            vec!["`args` of the token filter `length` must be a mapping, got [2]"],
        ),
        (
            token("lowercase", json!({"locale": "tr"})),
            vec!["unknown argument `locale` of the token filter `lowercase`, which takes none"],
        ),
        // Without the warning, a filter that converts every token.
        (
            token("japanese_number", json!({"tags": "名詞,数"})),
            vec![
                "`tags` of the token filter `japanese_number` must be a list of strings, got \"名詞,数\"",
            ],
        ),
        (
            token("remove_diacritical_mark", json!({"japanese": "true"})),
            vec![
                "`japanese` of the token filter `remove_diacritical_mark` must be a boolean, got \"true\"",
            ],
        ),
        // The configurations of versions before 1.0.0 have it.
        (
            token(
                "japanese_compound_word",
                json!({"kind": "ipadic", "tags": ["名詞,数"]}),
            ),
            vec![
                "unknown argument `kind` of the token filter `japanese_compound_word`, which takes `tags` and `new_tag`",
            ],
        ),
        // A key with a control character is on one line.
        (
            token("mapping", json!({"mapping": {"\n": null}})),
            vec![
                r"the value of `\n` in `mapping` of the token filter `mapping` must be a string, got null",
            ],
        ),
        (
            token("lowercase", json!({"\u{1b}[2J": true})),
            vec![r"unknown argument `\u{1b}[2J` of the token filter `lowercase`, which takes none"],
        ),
        (
            json!({"segmenter": {"a\r\nb": 1}}),
            vec![
                r"unknown key `a\r\nb` in `segmenter`, which takes `mode`, `dictionary`, `user_dictionary`, `use_mmap`, `keep_whitespace`, `skip_whitespace`, `max_grouping_len`, `unknown_word_ladder`, `break_characters` and `space_penalty`",
            ],
        ),
        (
            token("mapping", json!({"mapping": {"①": 1, "②": "2"}})),
            vec![
                "the value of `①` in `mapping` of the token filter `mapping` must be a string, got 1",
            ],
        ),
        (
            character("mapping", json!({"mapping": {"①": null, "②": 2, "③": "3"}})),
            vec![
                "the value of `①` in `mapping` of the character filter `mapping` must be a string, got null (and 1 more is not a string)",
            ],
        ),
        (
            character("mapping", json!({"mapping": {"一": 1, "三": 3, "二": 2}})),
            vec![
                "the value of `一` in `mapping` of the character filter `mapping` must be a string, got 1 (and 2 more are not strings)",
            ],
        ),
        (
            character(
                "japanese_iteration_mark",
                json!({"normalize_kanji": "true", "normalize_kana": 1}),
            ),
            vec![
                "`normalize_kana` of the character filter `japanese_iteration_mark` must be a boolean, got 1",
                "`normalize_kanji` of the character filter `japanese_iteration_mark` must be a boolean, got \"true\"",
            ],
        ),
        (
            character(
                "regex",
                json!({"pattern": "a", "replacement": "b", "flags": "i"}),
            ),
            vec![
                "unknown argument `flags` of the character filter `regex`, which takes `pattern` and `replacement`",
            ],
        ),
    ]
}

/// Configurations without a mistake, which have every setting there is.
fn valid() -> Vec<Value> {
    let filters = |filters: Value| -> Value {
        filters
            .as_object()
            .unwrap()
            .iter()
            .map(|(kind, args)| json!({"kind": kind, "args": args}))
            .collect()
    };
    let user_dictionary = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../resources/user_dict/ipadic_simple_userdic.csv"
    );
    let penalty = json!({
        "kanji_penalty_length_threshold": 2,
        "kanji_penalty_length_penalty": 3000,
        "other_penalty_length_threshold": 7,
        "other_penalty_length_penalty": 1700,
    });
    let mut configs = vec![
        json!({
            "segmenter": {
                "mode": {"decompose": penalty},
                "user_dictionary": user_dictionary,
                "use_mmap": true,
                "keep_whitespace": true,
                "skip_whitespace": true,
                "max_grouping_len": 0,
                "unknown_word_ladder": false,
                "break_characters": "・",
                "space_penalty": {"rules": [{"pos": ["名詞"], "cost": 1}]},
            },
            "character_filters": filters(json!({
                "japanese_iteration_mark": {"normalize_kanji": true, "normalize_kana": false},
                "mapping": {"mapping": {"ｱ": "ア"}},
                "regex": {"pattern": "a", "replacement": "b"},
                "unicode_normalize": {"kind": "nfkc"},
            })),
            "token_filters": filters(json!({
                "japanese_base_form": {},
                "japanese_compound_word": {"tags": ["名詞,数"], "new_tag": "名詞,数"},
                "japanese_dependency_pair": {"form": "word", "compound": "both", "compound_number": "keep"},
                "japanese_kana": {"kind": "katakana"},
                "japanese_katakana_stem": {"min": 3},
                "japanese_keep_tags": {"tags": ["名詞"]},
                "japanese_number": {"tags": ["名詞,数"]},
                "japanese_reading_form": {},
                "japanese_stop_tags": {"tags": ["助詞"]},
                "keep_words": {"words": ["a"]},
                "korean_compound_word": {"tags": ["NR"], "new_tag": "NR"},
                "korean_decompound": {"mode": "discard", "types": ["Compound"]},
                "korean_keep_tags": {"tags": ["NR"]},
                "korean_number": {"tags": ["NR"]},
                "korean_reading_form": {},
                "korean_stop_tags": {"tags": ["JX"]},
                "length": {"min": 0, "max": 10},
                "lowercase": {},
                "mapping": {"mapping": {"a": ""}},
                "remove_diacritical_mark": {"japanese": true},
                "stop_words": {"words": []},
                "uppercase": {},
            })),
        }),
        // `null` stands for a setting that is not given.
        json!({
            "segmenter": {
                "user_dictionary": null,
                "use_mmap": null,
                "keep_whitespace": null,
                "skip_whitespace": null,
                "max_grouping_len": null,
                "unknown_word_ladder": null,
                "break_characters": null,
                "space_penalty": null,
            },
            "character_filters": null,
            "token_filters": [
                {"kind": "length", "args": {"min": null, "max": null}},
                {"kind": "japanese_number", "args": {"tags": null}},
                {"kind": "remove_diacritical_mark", "args": {"japanese": null}},
                {"kind": "lowercase", "args": null},
                // An empty array of PHP is an empty list.
                {"kind": "lowercase", "args": []},
                {"kind": "lowercase"},
            ],
        }),
        json!({"segmenter": {"mode": "decompose", "space_penalty": false}}),
        json!({}),
    ];
    if cfg!(feature = "embed-dependency-ipadic") {
        let filter =
            json!([{"kind": "japanese_dependency", "args": {"model": "embedded://ipadic"}}]);
        configs.push(json!({"token_filters": filter}));
    }
    configs
}

/// A configuration with the dictionary of the tests.
fn with_dictionary(mut config: Value) -> Value {
    config["segmenter"]["dictionary"] = json!("embedded://ipadic");
    config
}

/// Makes a tokenizer of a configuration, twice: a warning is written once.
fn build(source: &str, config: Value) {
    let config = with_dictionary(config);
    for _ in 0..2 {
        let tokenizer = match source {
            "file" => {
                let directory = tempfile::tempdir().unwrap();
                let file = directory.path().join("lindera.yml");
                // JSON is YAML.
                std::fs::write(&file, config.to_string()).unwrap();
                TokenizerBuilder::from_file(&file).and_then(|builder| builder.build())
            }
            "value" => {
                TokenizerBuilder::from_config(config.clone()).and_then(|builder| builder.build())
            }
            _ => Tokenizer::from_config(&config),
        };
        // In v7 a mistake does not stop the tokenizer.
        if let Err(err) = tokenizer {
            panic!("{config}: {err}");
        }
    }
}

/// Names the settings the documentation has, for the unknown one to ask for:
/// the segmenter, and each filter with the kind of its list.
fn documented(page: &str) -> BTreeMap<String, BTreeSet<String>> {
    let read = |name: &str| {
        let file = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(page)
            .join("lindera-analysis")
            .join(name);
        std::fs::read_to_string(&file).unwrap_or_else(|err| panic!("{}: {err}", file.display()))
    };
    // The first cell of each row of the first table after a heading.
    let table = |lines: &[&str]| -> BTreeSet<String> {
        lines
            .iter()
            .skip_while(|line| !line.starts_with('|'))
            .take_while(|line| line.starts_with('|'))
            .skip(2)
            .filter_map(|line| line.split('`').nth(1))
            .map(str::to_string)
            .collect()
    };
    let mut settings = BTreeMap::new();
    let configuration = read("configuration.md");
    let lines: Vec<&str> = configuration.lines().collect();
    let start = lines
        .iter()
        .position(|line| line.starts_with("| `mode` |"))
        .expect("no table of the segmenter");
    settings.insert("segmenter".to_string(), table(&lines[start - 2..]));

    let filters = read("filters.md");
    let lines: Vec<&str> = filters.lines().collect();
    let mut kind = "";
    for (index, line) in lines.iter().enumerate() {
        // The name, without what follows it for a name of both kinds.
        let heading = line.trim_start_matches(['#', ' ']);
        let name = heading
            .split_once(|c: char| !c.is_ascii_lowercase() && c != '_')
            .map_or(heading, |(name, _)| name);
        if line.starts_with("## ") {
            // The character filters come first, then the token filters, and
            // then sections without filters.
            kind = match kind {
                "" => "character",
                "character" => "token",
                _ => "none",
            };
        } else if line.starts_with("### ") && kind != "none" {
            let end = lines[index + 1..]
                .iter()
                .position(|line| line.starts_with('#'))
                .map_or(lines.len(), |end| index + 1 + end);
            // A filter without arguments has no table, and a table with
            // another first cell is an example.
            let first = lines[index..end].iter().position(|line| {
                line.starts_with("| Argument |") || line.starts_with("| パラメータ |")
            });
            let arguments =
                first.map_or_else(BTreeSet::new, |first| table(&lines[index + first..end]));
            settings.insert(format!("{kind} {name}"), arguments);
        }
    }
    settings
}

/// What the process of a test does.
#[test]
fn child() {
    let Ok(work) = std::env::var(CHILD) else {
        return;
    };
    match work.as_str() {
        "file" | "value" | "tokenizer" => {
            for (index, (config, _)) in mistakes().into_iter().enumerate() {
                eprintln!("{PART}{index}");
                build(&work, config);
            }
        }
        "valid" => {
            for (index, config) in valid().into_iter().enumerate() {
                eprintln!("{PART}{index}");
                build("value", config);
            }
        }
        "known" => {
            let unknown = json!({"?": null});
            let mut settings = documented("docs/src");
            if !cfg!(feature = "dependency") {
                settings.remove("token japanese_dependency");
            }
            for setting in settings.keys() {
                eprintln!("{PART}{setting}");
                // The error of a missing setting is not of interest.
                let _ = match setting.split_once(' ') {
                    Some(("character", kind)) => {
                        CharacterFilterLoader::load_from_value(kind, &unknown).map(drop)
                    }
                    Some((_, kind)) => TokenFilterLoader::load_from_value(kind, &unknown).map(drop),
                    None => Segmenter::from_config(&unknown).map(drop),
                };
            }
        }
        _ => {
            eprintln!("{PART}many");
            for index in 0..150 {
                let args = json!({format!("a{index}"): 1});
                TokenFilterLoader::load_from_value("lowercase", &args).unwrap();
            }
        }
    }
}

/// Runs [`child`], and returns the warnings of each part of its work without
/// their start and end.
fn warnings(work: &str) -> Vec<(String, Vec<String>)> {
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "child", "--nocapture"])
        .env(CHILD, work)
        .output()
        .unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "{stderr}");
    let mut parts: Vec<(String, Vec<String>)> = Vec::new();
    for line in stderr.lines() {
        if let Some(part) = line.strip_prefix(PART) {
            parts.push((part.to_string(), Vec::new()));
        } else {
            let warning = line
                .strip_prefix("Warning: ")
                .and_then(|line| line.strip_suffix(END))
                .unwrap_or_else(|| panic!("no warning: {line}"));
            parts.last_mut().unwrap().1.push(warning.to_string());
        }
    }
    parts
}

/// Checks the warnings about the mistakes of [`mistakes`].
fn assert_mistakes_are_reported(source: &str) {
    let expected = mistakes();
    let warnings = warnings(source);
    assert_eq!(warnings.len(), expected.len());
    let wrong: Vec<_> = warnings
        .iter()
        .zip(&expected)
        .filter(|((_, warnings), (_, expected))| warnings != expected)
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn the_mistakes_in_a_file_are_reported_once() {
    assert_mistakes_are_reported("file");
}

#[test]
fn the_mistakes_in_a_value_are_reported_once() {
    assert_mistakes_are_reported("value");
}

#[test]
fn the_mistakes_in_the_configuration_of_a_tokenizer_are_reported_once() {
    assert_mistakes_are_reported("tokenizer");
}

#[test]
fn a_configuration_without_mistakes_has_no_warning() {
    let warnings = warnings("valid");
    assert_eq!(warnings.len(), valid().len());
    assert!(
        warnings.iter().all(|(_, warnings)| warnings.is_empty()),
        "{warnings:#?}"
    );
}

/// A setting that is documented and not in the list of its reader would be
/// told to be ignored, and one that is in the list only would be unknown to
/// the users.
#[test]
fn the_known_settings_are_the_documented_ones() {
    let known: BTreeMap<String, BTreeSet<String>> = warnings("known")
        .into_iter()
        .map(|(setting, warnings)| {
            let names = warnings
                .first()
                .and_then(|warning| warning.split_once(", which takes "))
                .map(|(_, names)| names.split('`').skip(1).step_by(2))
                .unwrap_or_else(|| panic!("{setting} has no warning"));
            (setting, names.map(str::to_string).collect())
        })
        .collect();
    for page in ["docs/src", "docs/ja/src"] {
        let mut documented = documented(page);
        // 4 character filters, 23 token filters and the segmenter.
        assert_eq!(documented.len(), 28);
        if !cfg!(feature = "dependency") {
            documented.remove("token japanese_dependency");
        }
        assert_eq!(known, documented, "{page}");
    }

    // [`valid`] has them all, so that none of them is reported.
    let mut used: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for config in valid().into_iter().map(with_dictionary) {
        let mut add = |setting: String, value: &Value| {
            let keys = value.as_object().into_iter().flat_map(|value| value.keys());
            used.entry(setting).or_default().extend(keys.cloned());
        };
        add("segmenter".to_string(), &config["segmenter"]);
        for (list, kind) in [
            ("character_filters", "character"),
            ("token_filters", "token"),
        ] {
            for filter in config[list].as_array().into_iter().flatten() {
                add(
                    format!("{kind} {}", filter["kind"].as_str().unwrap()),
                    &filter["args"],
                );
            }
        }
    }
    if cfg!(feature = "dependency") && !cfg!(feature = "embed-dependency-ipadic") {
        used.insert(
            "token japanese_dependency".to_string(),
            BTreeSet::from(["model".to_string()]),
        );
    }
    assert_eq!(used, known);
}

/// A program that makes up its configurations does not fill its log.
#[test]
fn the_warnings_of_a_process_have_a_limit() {
    let warnings = warnings("many");
    assert_eq!(warnings[0].1.len(), 100);
}
