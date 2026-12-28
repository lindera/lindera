//! The filters on their own (#1699), against the tokenizer that has the same
//! filters, and `filter_cases.json`, the cases the tests of every binding
//! run.
//!
//! The file is written from the results of the tokenizer of Rust. When a
//! filter, a dictionary or a case here changes, its test fails, and this
//! writes the file again:
//!
//! ```text
//! LINDERA_WRITE_FILTER_CASES=1 cargo test -p lindera-binding \
//!     --features embed-ipadic,embed-ko-dic,dependency --test filter_cases
//! ```

#![cfg(all(
    feature = "embed-ipadic",
    feature = "embed-ko-dic",
    feature = "dependency"
))]

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use serde_json::{Value, json};

use lindera::dictionary::{Dictionary, load_dictionary};
use lindera_binding::{
    CoreCharacterFilter, CoreFilteredText, CoreTokenFilter, CoreTokenizer, CoreTokenizerBuilder,
    NO_OFFSET, OffsetUnit, TokenView, Utf16Range, parse_mode,
};

/// The root of the repository, which the file writes as `$ROOT`.
const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
const FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/filter_cases.json");

/// The names and the arguments of a list of filters.
type Filters = Vec<(&'static str, Value)>;

/// A text, the settings of a tokenizer, and its filters.
struct Case {
    name: &'static str,
    dictionary: &'static str,
    user_dictionary: Option<&'static str>,
    mode: &'static str,
    text: &'static str,
    character_filters: Filters,
    token_filters: Filters,
}

/// A case with IPADIC in the normal mode.
fn ja(name: &'static str, text: &'static str, characters: Filters, tokens: Filters) -> Case {
    Case {
        name,
        dictionary: "embedded://ipadic",
        user_dictionary: None,
        mode: "normal",
        text,
        character_filters: characters,
        token_filters: tokens,
    }
}

/// A case with ko-dic in the normal mode.
fn ko(name: &'static str, text: &'static str, characters: Filters, tokens: Filters) -> Case {
    Case {
        dictionary: "embedded://ko-dic",
        ..ja(name, text, characters, tokens)
    }
}

/// The cases. The members of the arguments are in alphabetical order, so
/// that they are written the same with and without the feature
/// `preserve_order` of serde_json.
fn cases() -> Vec<Case> {
    let nfkc = || ("unicode_normalize", json!({"kind": "nfkc"}));
    let without_tags = || ("regex", json!({"pattern": "<[^>]*>", "replacement": ""}));
    let dependency = || {
        (
            "japanese_dependency",
            json!({"model": "$ROOT/resources/dependency/test_model_ipadic.bin"}),
        )
    };
    let compound = || {
        (
            "japanese_compound_word",
            json!({"new_tag": "複合語", "tags": ["名詞,数", "名詞,接尾,助数詞", "名詞,一般"]}),
        )
    };
    let compound_ko = || {
        (
            "korean_compound_word",
            json!({"new_tag": "CP", "tags": ["NNG", "NNP"]}),
        )
    };
    let stacked = || {
        vec![
            (
                "japanese_iteration_mark",
                json!({"normalize_kana": true, "normalize_kanji": true}),
            ),
            nfkc(),
            ("mapping", json!({"mapping": {"です": "", "円": "エン"}})),
            ("regex", json!({"pattern": "\\s+", "replacement": ""})),
        ]
    };
    vec![
        // The character filters.
        ja("no filter", "𠮷野家で猫を見た。", vec![], vec![]),
        ja(
            "unicode_normalize",
            "Ｌｉｎｄｅｒａは１㍑の𠮷野家。",
            vec![nfkc()],
            vec![],
        ),
        ja(
            "japanese_iteration_mark",
            "時々、𠮷野家のこゝろ。",
            vec![(
                "japanese_iteration_mark",
                json!({"normalize_kana": true, "normalize_kanji": true}),
            )],
            vec![],
        ),
        ja(
            "mapping",
            "𠮷野家のリンデラ、１㍑。",
            vec![(
                "mapping",
                json!({"mapping": {"、": "", "リンデラ": "lindera", "㍑": "リットル"}}),
            )],
            vec![],
        ),
        ja(
            "regex",
            "すもも  もも\t𠮷野家",
            vec![("regex", json!({"pattern": "\\s+", "replacement": ""}))],
            vec![],
        ),
        // What a filter deletes around a token is in the range of no token.
        ja(
            "a filter deletes the text around the tokens",
            "<b>東京</b>都",
            vec![without_tags()],
            vec![],
        ),
        ja(
            "three filters delete the text around the tokens",
            " <p><b> 𠮷野家 </b> <i>の㍿</i></p> 😀 猫<br>\n",
            vec![
                without_tags(),
                nfkc(),
                ("mapping", json!({"mapping": {"😀": ""}})),
                ("regex", json!({"pattern": "\\s+", "replacement": ""})),
            ],
            vec![],
        ),
        ja(
            "a boundary of tokens inside a replacement",
            "１㌢と㍿です",
            vec![nfkc()],
            vec![],
        ),
        ja(
            "replacements of as many bytes",
            "…猫と℡です",
            vec![nfkc()],
            vec![],
        ),
        ja(
            "stacked character filters",
            "人々は １２３ 円です。𠮷野家です。",
            stacked(),
            vec![],
        ),
        // Each token filter.
        ja(
            "japanese_base_form",
            "彼は本を読んだ。",
            vec![],
            vec![("japanese_base_form", json!({}))],
        ),
        ja(
            "japanese_compound_word",
            "𠮷野家は10月に開店した",
            vec![],
            vec![compound()],
        ),
        ja(
            "japanese_dependency",
            "彼は本を読んだ。それは高い。",
            vec![],
            vec![dependency()],
        ),
        ja(
            "japanese_dependency_pair",
            "彼は本を読んだ。",
            vec![],
            vec![
                dependency(),
                ("japanese_dependency_pair", json!({"form": "word_particle"})),
            ],
        ),
        ja(
            "japanese_kana",
            "𠮷野家のコーヒー",
            vec![],
            vec![("japanese_kana", json!({"kind": "hiragana"}))],
        ),
        ja(
            "japanese_katakana_stem",
            "コンピューターを買う",
            vec![],
            vec![("japanese_katakana_stem", json!({"min": 3}))],
        ),
        ja(
            "japanese_keep_tags",
            "彼は本を読んだ。",
            vec![],
            vec![("japanese_keep_tags", json!({"tags": ["名詞,一般"]}))],
        ),
        ja(
            "japanese_number",
            "一二三円と十五円",
            vec![],
            vec![("japanese_number", json!({"tags": ["名詞,数"]}))],
        ),
        ja(
            "japanese_reading_form",
            "本を読むxyzzy",
            vec![],
            vec![("japanese_reading_form", json!({}))],
        ),
        ja(
            "japanese_stop_tags",
            "彼は本を読んだ。",
            vec![],
            vec![(
                "japanese_stop_tags",
                json!({"tags": ["助詞,係助詞", "記号,句点"]}),
            )],
        ),
        ja(
            "keep_words",
            "彼は本を読んだ。",
            vec![],
            vec![("keep_words", json!({"words": ["本", "彼"]}))],
        ),
        ja(
            "length",
            "彼はコーヒーを飲んだ。",
            vec![],
            vec![("length", json!({"max": 3, "min": 2}))],
        ),
        ja(
            "lowercase",
            "Linderaの辞書",
            vec![],
            vec![("lowercase", json!({}))],
        ),
        ja(
            "mapping of tokens",
            "籠原駅で本を読む",
            vec![],
            vec![("mapping", json!({"mapping": {"本": "書籍", "籠": "篭"}}))],
        ),
        ja(
            "remove_diacritical_mark",
            "Caféでガムを買う",
            vec![],
            vec![("remove_diacritical_mark", json!({"japanese": true}))],
        ),
        ja(
            "stop_words",
            "彼は本を読んだ。",
            vec![],
            vec![("stop_words", json!({"words": ["は", "を"]}))],
        ),
        ja(
            "uppercase",
            "Linderaの辞書",
            vec![],
            vec![("uppercase", json!({}))],
        ),
        ko(
            "korean_compound_word",
            "하네다공항한정토트백",
            vec![],
            vec![compound_ko()],
        ),
        ko(
            "korean_decompound",
            "𠮷 하네다공항한정토트백",
            vec![],
            vec![("korean_decompound", json!({"mode": "discard"}))],
        ),
        ko(
            "korean_keep_tags",
            "한국어의형태소해석을실시할수있습니다.",
            vec![],
            vec![("korean_keep_tags", json!({"tags": ["NNG"]}))],
        ),
        ko(
            "korean_number",
            "백이십삼원",
            vec![],
            vec![("korean_number", json!({}))],
        ),
        ko(
            "korean_reading_form",
            "大韓民國 만세",
            vec![],
            vec![("korean_reading_form", json!({}))],
        ),
        ko(
            "korean_stop_tags",
            "한국어의형태소해석을실시할수있습니다.",
            vec![],
            vec![("korean_stop_tags", json!({"tags": ["JKG", "JKO"]}))],
        ),
        // Filters that work on what another one made: a gap, a new surface,
        // and tokens that overlap.
        ja(
            "join over a gap",
            "本の猫と10 月",
            vec![],
            vec![
                ("japanese_stop_tags", json!({"tags": ["助詞,連体化"]})),
                compound(),
            ],
        ),
        ja(
            "a new surface before a join",
            "10月の猫カフェNEWS",
            vec![],
            vec![
                ("japanese_reading_form", json!({})),
                ("lowercase", json!({})),
                compound(),
            ],
        ),
        ja(
            "a join after the dependencies",
            "10月の本を読んだ。",
            vec![],
            vec![
                dependency(),
                (
                    "japanese_compound_word",
                    json!({"new_tag": "複合語", "tags": ["動詞,自立", "助動詞"]}),
                ),
            ],
        ),
        ko(
            "a compound with its parts, before other filters",
            "𠮷 하네다공항한정토트백과 大韓民國",
            vec![],
            vec![
                ("korean_decompound", json!({"mode": "mixed"})),
                ("korean_reading_form", json!({})),
                compound_ko(),
            ],
        ),
        // Both kinds of filters.
        ja(
            "character filters and token filters",
            "人々は １２３ 円です。𠮷野家のコンピューター",
            stacked(),
            vec![
                ("japanese_stop_tags", json!({"tags": ["助詞,係助詞"]})),
                ("japanese_katakana_stem", json!({"min": 3})),
                compound(),
            ],
        ),
        ko(
            "character filters before korean_decompound",
            "㈜하네다공항한정토트백１㍑",
            vec![nfkc()],
            vec![("korean_decompound", json!({"mode": "mixed"}))],
        ),
        // Other settings of the tokenizer.
        Case {
            user_dictionary: Some("$ROOT/resources/user_dict/ipadic_simple_userdic.csv"),
            ..ja(
                "a user dictionary",
                "東京スカイツリーの最寄り駅はとうきょうスカイツリー駅です",
                vec![],
                vec![("japanese_keep_tags", json!({"tags": ["カスタム名詞"]}))],
            )
        },
        Case {
            mode: "decompose",
            ..ja(
                "the decompose mode",
                "関西国際空港限定トートバッグ",
                vec![],
                vec![compound()],
            )
        },
        ja("an empty text", "", vec![nfkc()], vec![compound()]),
    ]
}

/// Filters that cannot be made: whether each is a character filter, its name
/// and its arguments.
fn refused() -> Vec<(bool, &'static str, Value)> {
    vec![
        (true, "no_such_filter", json!({})),
        (true, "lowercase", json!({})),
        (true, "unicode_normalize", json!({})),
        (true, "unicode_normalize", json!({"kind": "nfx"})),
        (true, "regex", json!({"pattern": "(", "replacement": ""})),
        (false, "no_such_filter", json!({})),
        (false, "unicode_normalize", json!({"kind": "nfkc"})),
        (false, "japanese_kana", json!({"kind": "romaji"})),
        (false, "korean_decompound", json!({"mode": "none"})),
        (false, "stop_words", json!({})),
    ]
}

/// Arguments with the root of the repository in place of `$ROOT`.
fn at_root(args: &Value) -> Value {
    match args {
        Value::String(text) => Value::String(text.replace("$ROOT", ROOT)),
        Value::Object(members) => members
            .iter()
            .map(|(name, value)| (name.clone(), at_root(value)))
            .collect(),
        other => other.clone(),
    }
}

/// The dictionaries of the cases, by their names.
static DICTIONARIES: LazyLock<BTreeMap<&str, Dictionary>> = LazyLock::new(|| {
    ["embedded://ipadic", "embedded://ko-dic"]
        .into_iter()
        .map(|name| (name, load_dictionary(name).unwrap()))
        .collect()
});

/// A builder with the settings of a case, and none of its filters.
fn builder(case: &Case) -> CoreTokenizerBuilder {
    let mut builder = CoreTokenizerBuilder::new().unwrap();
    builder
        .set_dictionary_instance(DICTIONARIES[case.dictionary].clone())
        .set_mode(&parse_mode(case.mode).unwrap());
    if let Some(path) = case.user_dictionary {
        builder.set_user_dictionary(&path.replace("$ROOT", ROOT));
    }
    builder
}

/// The tokenizers of the cases, each with its filters by name. One of ko-dic
/// reads every word of the dictionary while it is built, which takes most of
/// the time of these tests, so the tests share them.
static WHOLE: LazyLock<Vec<CoreTokenizer>> = LazyLock::new(|| {
    cases()
        .iter()
        .map(|case| {
            let mut builder = builder(case);
            for (kind, args) in &case.character_filters {
                builder.append_character_filter(kind, &at_root(args));
            }
            for (kind, args) in &case.token_filters {
                builder.append_token_filter(kind, &at_root(args));
            }
            builder.build().unwrap()
        })
        .collect()
});

/// The settings of a tokenizer without filters: the dictionary, the user
/// dictionary and the mode.
type Settings = (&'static str, Option<&'static str>, &'static str);

/// The tokenizers of the cases without their filters, by their settings.
static PLAIN: LazyLock<BTreeMap<Settings, CoreTokenizer>> = LazyLock::new(|| {
    let mut tokenizers = BTreeMap::new();
    for case in cases() {
        tokenizers
            .entry(settings(&case))
            .or_insert_with(|| builder(&case).build().unwrap());
    }
    tokenizers
});

fn settings(case: &Case) -> Settings {
    (case.dictionary, case.user_dictionary, case.mode)
}

fn character_filters(case: &Case) -> Vec<CoreCharacterFilter> {
    case.character_filters
        .iter()
        .map(|(kind, args)| CoreCharacterFilter::new(kind, &at_root(args)).unwrap())
        .collect()
}

fn token_filters(case: &Case) -> Vec<CoreTokenFilter> {
    case.token_filters
        .iter()
        .map(|(kind, args)| CoreTokenFilter::new(kind, &at_root(args)).unwrap())
        .collect()
}

/// The texts between the character filters of a case, each with what the
/// next filter made of it.
fn filtered(case: &Case) -> Vec<(String, CoreFilteredText)> {
    let mut text = case.text.to_string();
    character_filters(case)
        .iter()
        .map(|filter| {
            let result = filter.apply(&text).unwrap();
            let next = result.text().to_string();
            (std::mem::replace(&mut text, next), result)
        })
        .collect()
}

/// The text the tokenizer cuts.
fn last_text<'a>(case: &'a Case, steps: &'a [(String, CoreFilteredText)]) -> &'a str {
    steps.last().map_or(case.text, |(_, result)| result.text())
}

/// The range of a token in units of UTF-16, counted from the text: a start
/// inside a character is moved to its start, and an end to its end.
fn utf16(text: &str, start: usize, end: usize) -> (usize, usize) {
    let (mut start, mut end) = (start.min(text.len()), end.min(text.len()));
    while !text.is_char_boundary(start) {
        start -= 1;
    }
    while !text.is_char_boundary(end) {
        end += 1;
    }
    let units = |bytes: usize| text[..bytes].encode_utf16().count();
    (units(start), units(end))
}

/// A token as the file writes it: on one line, with its members in this
/// order.
fn written(view: &TokenView, bytes: (usize, usize), units: (usize, usize)) -> String {
    let dependency = view
        .dependency
        .as_ref()
        .map_or("null".to_string(), |dependency| {
            format!(
                r#"{{"sentence":{},"bunsetsu":{},"head":{},"role":{},"score":{}}}"#,
                dependency.sentence,
                dependency.bunsetsu,
                json!(dependency.head),
                json!(dependency.role()),
                json!(dependency.score),
            )
        });
    format!(
        r#"{{"surface":{},"byte_start":{},"byte_end":{},"start":{},"end":{},"position":{},"position_length":{},"word_id":{},"is_unknown":{},"details":{},"dependency":{dependency}}}"#,
        json!(view.surface()),
        bytes.0,
        bytes.1,
        units.0,
        units.1,
        view.position,
        view.position_length,
        view.word_id,
        view.is_unknown,
        json!(view.details().collect::<Vec<_>>()),
    )
}

/// The tokens of the tokenizer of a case, as the file writes them.
fn expected(case: &Case, views: &[TokenView]) -> Vec<String> {
    views
        .iter()
        .map(|view| {
            let bytes = (view.byte_start, view.byte_end);
            written(view, bytes, utf16(case.text, bytes.0, bytes.1))
        })
        .collect()
}

/// Applies a filter to tokens with their offsets in UTF-16.
fn apply_utf16(
    filter: &CoreTokenFilter,
    views: &[TokenView],
    ranges: &[Utf16Range],
    dictionary: &Dictionary,
) -> (Vec<TokenView>, Vec<Utf16Range>) {
    filter
        .apply_utf16(views, ranges, dictionary, |tokens, ranges| {
            (
                tokens.into_iter().map(TokenView::from_token).collect(),
                ranges,
            )
        })
        .unwrap()
}

/// The filters of a case applied by hand to the tokens of the text the
/// tokenizer cuts, with the offsets in both units, as the file writes them.
fn by_hand(
    case: &Case,
    steps: &[(String, CoreFilteredText)],
    views: Vec<TokenView>,
    dictionary: &Dictionary,
) -> Vec<String> {
    let text = last_text(case, steps).to_string();
    let filters = token_filters(case);

    let mut ranges: Vec<Utf16Range> = views
        .iter()
        .map(|view| {
            let (start, end) = utf16(&text, view.byte_start, view.byte_end);
            Utf16Range { start, end }
        })
        .collect();
    // The tokens as a program makes them, without their offsets in bytes.
    let mut made = views.clone();
    for view in &mut made {
        (view.byte_start, view.byte_end) = (NO_OFFSET, NO_OFFSET);
    }
    let mut views = views;
    for filter in &filters {
        let given = format!("{views:?}");
        let next = filter.apply(&views, dictionary).unwrap();
        let in_both = apply_utf16(filter, &views, &ranges, dictionary);
        let in_utf16 = apply_utf16(filter, &made, &ranges, dictionary);
        assert_eq!(
            format!("{views:?}"),
            given,
            "{}: the input changed",
            case.name
        );
        assert_eq!(
            format!("{:?}", in_both.0),
            format!("{next:?}"),
            "{}",
            case.name
        );
        (made, ranges) = in_utf16;
        assert_eq!(in_both.1, ranges, "{}", case.name);
        views = next;
    }
    assert_eq!(views.len(), made.len(), "{}", case.name);

    views
        .iter()
        .zip(made.iter().zip(&ranges))
        .map(|(view, (made, in_units))| {
            assert_eq!(
                (made.byte_start, made.byte_end),
                (NO_OFFSET, NO_OFFSET),
                "{}",
                case.name
            );
            let mut range = (view.byte_start, view.byte_end);
            let mut unit_range = (in_units.start, in_units.end);
            for (original, result) in steps.iter().rev() {
                range = (
                    result.correct_start_offset(range.0),
                    result.correct_end_offset(range.1),
                );
                let table = result.corrections(original, OffsetUnit::Utf16);
                let entry =
                    |offset: usize| table[table.partition_point(|one| one.offset <= offset) - 1];
                let (first, last) = (entry(unit_range.0), entry(unit_range.1));
                unit_range = (
                    first.start + unit_range.0 - first.offset,
                    last.end + unit_range.1 - last.offset,
                );
            }
            assert_eq!(view.surface(), made.surface(), "{}", case.name);
            written(made, range, unit_range)
        })
        .collect()
}

/// The names of the filters of one kind, from the sources of
/// lindera-analysis, so that a new filter has to be added to the cases.
fn names(kind: &str) -> BTreeSet<String> {
    let directory = Path::new(ROOT).join("lindera-analysis/src").join(kind);
    let mut names = BTreeSet::new();
    for entry in std::fs::read_dir(&directory).unwrap() {
        let source = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        for line in source.lines().filter(|line| line.starts_with("pub const ")) {
            if let Some((_, value)) = line.split_once("_FILTER_NAME: &str = \"") {
                names.insert(value.trim_end_matches("\";").to_string());
            }
        }
    }
    names
}

/// The file, written from the tokenizers of the cases.
fn file() -> String {
    let filters = |filters: &Filters| {
        let list: Vec<String> = filters
            .iter()
            .map(|(kind, args)| format!(r#"{{"kind":{},"args":{args}}}"#, json!(kind)))
            .collect();
        format!("[{}]", list.join(","))
    };
    let mut out = String::from("{\n\"cases\": [\n");
    let cases = cases();
    for (index, case) in cases.iter().enumerate() {
        let views = WHOLE[index].tokenize(case.text).unwrap();
        let tokens = expected(case, &views);
        let steps = filtered(case);
        write!(
            out,
            "{{\n\"name\": {},\n\"dictionary\": {},\n\"user_dictionary\": {},\n\"mode\": {},\n\
             \"text\": {},\n\"character_filters\": {},\n\"filtered_text\": {},\n\
             \"token_filters\": {},\n\"tokens\": [{}{}{}]\n}}{}\n",
            json!(case.name),
            json!(case.dictionary),
            json!(case.user_dictionary),
            json!(case.mode),
            json!(case.text),
            filters(&case.character_filters),
            json!(last_text(case, &steps)),
            filters(&case.token_filters),
            if tokens.is_empty() { "" } else { "\n" },
            tokens.join(",\n"),
            if tokens.is_empty() { "" } else { "\n" },
            if index + 1 == cases.len() { "" } else { "," },
        )
        .unwrap();
    }
    out.push_str("],\n\"refused\": [\n");
    let lines: Vec<String> = refused()
        .iter()
        .map(|(character, kind, args)| {
            format!(
                r#"{{"filter":{},"kind":{},"args":{args},"message":{}}}"#,
                json!(if *character {
                    "character_filter"
                } else {
                    "token_filter"
                }),
                json!(kind),
                json!(error(*character, kind, args)),
            )
        })
        .collect();
    out.push_str(&lines.join(",\n"));
    out.push_str("\n]\n}\n");
    out
}

/// The message of a filter that cannot be made.
fn error(character: bool, kind: &str, args: &Value) -> String {
    let error = if character {
        CoreCharacterFilter::new(kind, args).err()
    } else {
        CoreTokenFilter::new(kind, args).err()
    };
    match error {
        Some(error) => error.to_string(),
        None => panic!("{kind} {args} was made"),
    }
}

#[test]
fn the_file_has_what_the_tokenizer_gives() {
    let file = file();
    // The bindings read it with a parser of JSON.
    let parsed: Value = serde_json::from_str(&file).unwrap();
    assert_eq!(parsed["cases"].as_array().unwrap().len(), cases().len());
    if std::env::var_os("LINDERA_WRITE_FILTER_CASES").is_some() {
        std::fs::write(FILE, &file).unwrap();
        return;
    }
    let stored = std::fs::read_to_string(FILE).unwrap().replace("\r\n", "\n");
    for (number, (stored, written)) in stored.lines().zip(file.lines()).enumerate() {
        assert_eq!(
            stored,
            written,
            "line {}: see the top of tests/filter_cases.rs to write the file again",
            number + 1
        );
    }
    assert_eq!(stored, file);
}

/// A binding gives `null` where a program leaves the arguments out.
#[test]
fn null_is_no_arguments_for_every_filter() {
    let mut made = Vec::new();
    for kind in names("character_filter") {
        let make = |args: Value| CoreCharacterFilter::new(&kind, &args).map(|_| ());
        assert_eq!(make(Value::Null), make(json!({})), "{kind}");
        made.push(make(Value::Null).is_ok());
    }
    for kind in names("token_filter") {
        let make = |args: Value| CoreTokenFilter::new(&kind, &args).map(|_| ());
        assert_eq!(make(Value::Null), make(json!({})), "{kind}");
        made.push(make(Value::Null).is_ok());
    }
    // Some filters need arguments, and some do not.
    assert!(made.contains(&true) && made.contains(&false));
}

#[test]
fn the_cases_have_every_filter_and_each_changes_its_tokens() {
    let mut seen = (BTreeSet::new(), BTreeSet::new());
    for case in cases() {
        for (kind, _) in &case.character_filters {
            seen.0.insert(kind.to_string());
        }
        for (kind, _) in &case.token_filters {
            seen.1.insert(kind.to_string());
        }
        if case.text.is_empty() {
            continue;
        }
        let steps = filtered(&case);
        let text = last_text(&case, &steps);
        assert_eq!(
            text != case.text,
            !case.character_filters.is_empty(),
            "{}",
            case.name
        );
        // Each filter of a list changes what the ones before it gave.
        let mut before = PLAIN[&settings(&case)].tokenize(text).unwrap();
        for (filter, (kind, _)) in token_filters(&case).iter().zip(&case.token_filters) {
            let after = filter
                .apply(&before, &DICTIONARIES[case.dictionary])
                .unwrap();
            assert_ne!(
                format!("{before:?}"),
                format!("{after:?}"),
                "{}: {kind}",
                case.name
            );
            before = after;
        }
    }
    assert_eq!(seen.0, names("character_filter"));
    assert_eq!(seen.1, names("token_filter"));
}

#[test]
fn the_filters_alone_give_what_the_tokenizer_with_them_gives() {
    for (case, whole) in cases().iter().zip(WHOLE.iter()) {
        let steps = filtered(case);
        let text = last_text(case, &steps);
        let plain = &PLAIN[&settings(case)];
        let dictionary = &DICTIONARIES[case.dictionary];

        let views = plain.tokenize(text).unwrap();
        assert_eq!(
            by_hand(case, &steps, views, dictionary),
            expected(case, &whole.tokenize(case.text).unwrap()),
            "{}",
            case.name
        );

        // The results of an N-best search, each on its own.
        let alone = plain.tokenize_nbest(text, 3, false, None).unwrap();
        let whole = whole.tokenize_nbest(case.text, 3, false, None).unwrap();
        assert_eq!(alone.len(), whole.len(), "{}", case.name);
        for ((views, _), (whole, _)) in alone.into_iter().zip(whole) {
            assert_eq!(
                by_hand(case, &steps, views, dictionary),
                expected(case, &whole),
                "{}, N-best",
                case.name
            );
        }
    }
}

#[test]
fn the_filters_as_objects_give_what_they_give_by_name() {
    let mut mixed = 0;
    for (case, whole) in cases().iter().zip(WHOLE.iter()) {
        let expected = expected(case, &whole.tokenize(case.text).unwrap());
        let characters = character_filters(case);
        let tokens = token_filters(case);
        // All as objects, and in a list of two or more every other one, from
        // the first and from the second.
        let mut ways = vec![[true, true]];
        if characters.len() > 1 || tokens.len() > 1 {
            ways.extend([[true, false], [false, true]]);
            mixed += 1;
        }
        for as_object in ways {
            let mut builder = builder(case);
            for (index, (kind, args)) in case.character_filters.iter().enumerate() {
                if as_object[index % 2] {
                    builder.append_character_filter_instance(characters[index].instance());
                } else {
                    builder.append_character_filter(kind, &at_root(args));
                }
            }
            for (index, (kind, args)) in case.token_filters.iter().enumerate() {
                if as_object[index % 2] {
                    builder.append_token_filter_instance(tokens[index].instance());
                } else {
                    builder.append_token_filter(kind, &at_root(args));
                }
            }
            let views = builder.build().unwrap().tokenize(case.text).unwrap();
            assert_eq!(
                self::expected(case, &views),
                expected,
                "{} {as_object:?}",
                case.name
            );
        }
    }
    assert!(mixed > 3, "{mixed}");
}

/// The settings and the filters of a case given as one configuration (#1721).
#[test]
fn a_configuration_gives_the_tokens_of_the_case() {
    /// Filters as a configuration has them.
    fn listed(filters: &Filters) -> Vec<Value> {
        filters
            .iter()
            .map(|(kind, args)| json!({ "kind": kind, "args": at_root(args) }))
            .collect()
    }

    for (case, whole) in cases().iter().zip(WHOLE.iter()) {
        let mut segmenter = json!({ "dictionary": case.dictionary, "mode": case.mode });
        if let Some(path) = case.user_dictionary {
            segmenter["user_dictionary"] = path.replace("$ROOT", ROOT).into();
        }
        let builder = CoreTokenizerBuilder::from_config(json!({
            "segmenter": segmenter,
            "character_filters": listed(&case.character_filters),
            "token_filters": listed(&case.token_filters),
        }));
        let views = builder
            .unwrap()
            .build()
            .unwrap()
            .tokenize(case.text)
            .unwrap();
        assert_eq!(
            expected(case, &views),
            expected(case, &whole.tokenize(case.text).unwrap()),
            "{}",
            case.name
        );
    }
}

/// The texts of the cases before each of their character filters, and every
/// text of up to three of some parts that the filters replace, lengthen,
/// shorten, remove or leave alone.
fn texts_to_correct() -> Vec<(String, CoreFilteredText)> {
    let parts = [
        "a", "猫", "𠮷", "㍑", "㍿", "々", "ゝ", "円", " ", "です", "…",
    ];
    let mut texts = vec![String::new()];
    let mut last = texts.clone();
    for _ in 0..3 {
        last = last
            .iter()
            .flat_map(|text| parts.map(|part| format!("{text}{part}")))
            .collect();
        texts.extend_from_slice(&last);
    }
    let all = cases();
    let stacked = all.iter().find(|case| case.character_filters.len() == 4);
    let mut filters = character_filters(stacked.unwrap());
    // One character made into two outside the BMP, and replacements of as
    // many bytes, which the filters do not record.
    let mapping = json!({"mapping": {"a": "𠮷𠮷", "猫": "", "円": "yen", "𠮷": "abcd"}});
    filters.push(CoreCharacterFilter::new("mapping", &mapping).unwrap());
    let mut results: Vec<_> = all.iter().flat_map(filtered).collect();
    for text in texts {
        for filter in &filters {
            results.push((text.clone(), filter.apply(&text).unwrap()));
        }
    }
    results
}

/// What the bindings are told about the corrected offsets: they never
/// decrease and stay in the text, for every offset of the filtered text, a
/// start is not before an end, and the tables give the same in both units.
#[test]
fn the_corrected_offsets_never_decrease() {
    let mut changed = 0;
    let mut apart = 0;
    for (original, result) in texts_to_correct() {
        let text = result.text();
        changed += usize::from(text != original);
        let corrected: Vec<(usize, usize)> = (0..=text.len())
            .map(|offset| {
                (
                    result.correct_start_offset(offset),
                    result.correct_end_offset(offset),
                )
            })
            .collect();
        assert!(corrected.iter().is_sorted_by_key(|(start, _)| *start));
        assert!(corrected.iter().is_sorted_by_key(|(_, end)| *end));
        assert!(corrected.iter().all(|(start, end)| start >= end));
        assert_eq!(corrected[0].1, 0, "{original:?}");
        assert_eq!(corrected[text.len()].0, original.len(), "{original:?}");
        apart += corrected.iter().filter(|(start, end)| start > end).count();

        let read = |unit: OffsetUnit, length: usize| -> Vec<(usize, usize)> {
            let table = result.corrections(&original, unit);
            assert_eq!(table[0].offset, 0);
            (0..=length)
                .map(|offset| {
                    let entry = table[table.partition_point(|one| one.offset <= offset) - 1];
                    let distance = offset - entry.offset;
                    (entry.start + distance, entry.end + distance)
                })
                .collect()
        };
        assert_eq!(
            read(OffsetUnit::Utf8, text.len()),
            corrected,
            "{original:?}"
        );

        // In UTF-16 each end of a character has the offsets of its bytes,
        // moved to the characters of the original. Between the two units of
        // a character it is one more, but not more than the next.
        let bounds = |offset: usize| utf16(&original, offset, offset);
        let mut units = Vec::new();
        for (byte, ch) in text.char_indices() {
            let (start, end) = corrected[byte];
            units.push((bounds(start).0, bounds(end).1));
            if ch.len_utf16() == 2 {
                // The character starts after what was deleted before it.
                let own = bounds(start);
                let next = corrected[byte + ch.len_utf8()];
                units.push((
                    bounds(next.0).0.min(own.0 + 1),
                    bounds(next.1).1.min(own.1 + 1),
                ));
            }
        }
        let (start, end) = corrected[text.len()];
        units.push((bounds(start).0, bounds(end).1));
        let length = text.encode_utf16().count();
        assert_eq!(read(OffsetUnit::Utf16, length), units, "{original:?}");
        assert!(units.iter().is_sorted_by_key(|(start, _)| *start));
        assert!(units.iter().is_sorted_by_key(|(_, end)| *end));
        if text == original {
            assert!(units.iter().copied().eq((0..=length).map(|at| (at, at))));
        }
    }
    assert!(changed > 1000, "{changed}");
    assert!(apart > 500, "{apart}");
}

/// Tokens that no tokenizer gives, as the filters of another library may:
/// without details, with too few or too many, without a surface, with a range
/// that does not fit the surface, with gaps, on top of each other, out of
/// order, and far into a text.
#[test]
fn every_filter_takes_tokens_no_tokenizer_gives() {
    let far = i32::MAX as usize - 10;
    let mut tokens = Vec::new();
    for (surface, details, range) in [
        ("猫", vec![], (0, 1)),
        ("", vec!["名詞", "一般"], (1, 1)),
        ("하네다공항", vec!["NNP"], (5, 6)),
        ("하네다공항", vec!["NNP"; 40], (5, 10)),
        ("𠮷", vec!["名詞", "数"], (6, 8)),
        ("10", vec!["名詞", "数", "*", "*", "*", "*", "10"], (6, 8)),
        ("月", vec!["名詞", "接尾", "助数詞"], (2, 3)),
        ("コーヒー", vec!["名詞", "一般"], (far, far + 4)),
    ] {
        for is_unknown in [false, true] {
            let mut view = TokenView::from_strings(surface, details.iter().copied());
            (view.byte_start, view.byte_end) = range;
            view.position = tokens.len() * 2;
            view.position_length = 1 + tokens.len() % 2;
            view.word_id = u32::MAX;
            view.is_unknown = is_unknown;
            tokens.push(view);
        }
    }
    for case in cases() {
        let dictionary = &DICTIONARIES[case.dictionary];
        for (filter, (kind, _)) in token_filters(&case).iter().zip(&case.token_filters) {
            let ranges: Vec<Utf16Range> = tokens
                .iter()
                .map(|token| Utf16Range {
                    start: token.byte_start,
                    end: token.byte_end,
                })
                .collect();
            let in_utf16 = filter.apply_utf16(&tokens, &ranges, dictionary, |tokens, ranges| {
                assert_eq!(tokens.len(), ranges.len());
                for (token, range) in tokens.iter().zip(ranges) {
                    assert_eq!((token.byte_start, token.byte_end), (range.start, range.end));
                }
                tokens.into_iter().map(TokenView::from_token).collect()
            });
            for result in [filter.apply(&tokens, dictionary), in_utf16] {
                // The filters of the dependencies refuse them.
                assert_eq!(
                    result.is_err(),
                    kind.starts_with("japanese_dependency"),
                    "{kind}"
                );
                // One token, whose range is that of the input or of a join.
                for view in result.unwrap_or_default() {
                    let is_of = |offset: usize, of: fn(&TokenView) -> usize| {
                        tokens.iter().any(|token| of(token) == offset)
                    };
                    assert!(is_of(view.byte_start, |token| token.byte_start), "{kind}");
                    assert!(is_of(view.byte_end, |token| token.byte_end), "{kind}");
                }
            }
        }
    }
}
