//! The tests of the filters as objects of their own (#1704), through the JS
//! glue, as a program calls them.
//!
//! The cases are the ones every binding runs, written from the results of
//! the tokenizer of Rust: `lindera-binding/tests/filter_cases.json`.

use lindera_binding::argument::integer_argument_message;
use lindera_binding::{CoreCharacterFilter, parse_role};
use serde_json::{Value, json};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_test::wasm_bindgen_test;

use crate::dictionary::{
    JsDictionary, JsUserDictionary, load_dictionary, load_user_dictionary_from_bytes_for,
};
use crate::mode::JsMode;
use crate::test_utils::{bytes, call_method, construct_like, eval, from_json, strings, to_json};
use crate::{CharacterFilter, TokenFilter, TokenizerBuilder};

const IPADIC: &str = "embedded://ipadic";
const CASES: &str = include_str!("../../lindera-binding/tests/filter_cases.json");
const USER_DICTIONARY: &[u8] =
    include_bytes!("../../resources/user_dict/ipadic_simple_userdic.csv");
#[cfg(feature = "dependency")]
const MODEL: &[u8] = include_bytes!("../../resources/dependency/test_model_ipadic.bin");

thread_local! {
    /// The embedded IPADIC, loaded once.
    static DICTIONARY: JsDictionary = load_dictionary(IPADIC).unwrap();
}

/// A `Dictionary` of the embedded IPADIC.
fn ipadic() -> JsValue {
    DICTIONARY.with(|dictionary| dictionary.clone()).into()
}

/// The `UserDictionary` of the cases.
fn user_dictionary() -> JsUserDictionary {
    DICTIONARY
        .with(|dictionary| load_user_dictionary_from_bytes_for(&bytes(USER_DICTIONARY), dictionary))
        .unwrap()
}

/// `new CharacterFilter(...args)`.
fn new_character_filter(args: &[&JsValue]) -> Result<JsValue, JsValue> {
    let any = CharacterFilter::new(
        "regex".into(),
        Some(eval("{ pattern: 'a', replacement: '' }")),
    );
    construct_like(&any.unwrap().into(), args)
}

/// `new TokenFilter(...args)`.
fn new_token_filter(args: &[&JsValue]) -> Result<JsValue, JsValue> {
    let any = TokenFilter::new("lowercase".into(), None);
    construct_like(&any.unwrap().into(), args)
}

/// A character filter with arguments written in JS.
fn character_filter(kind: &str, args: &str) -> JsValue {
    new_character_filter(&[&kind.into(), &eval(args)]).unwrap()
}

/// A token filter with arguments written in JS.
fn token_filter(kind: &str, args: &str) -> JsValue {
    new_token_filter(&[&kind.into(), &eval(args)]).unwrap()
}

/// A token filter that leaves every token as it is.
fn keep() -> JsValue {
    token_filter("length", "{ min: 0 }")
}

/// `new TokenizerBuilder()`.
fn builder() -> JsValue {
    TokenizerBuilder::new().unwrap().into()
}

/// Calls a method that is expected to return.
fn call(target: &JsValue, method: &str, args: &[&JsValue]) -> JsValue {
    match call_method(target, method, args) {
        Ok(value) => value,
        Err(error) => panic!("{method}: {error:?}"),
    }
}

/// `builder.build().tokenize(text)`.
fn build_and_tokenize(builder: &JsValue, text: &str) -> JsValue {
    call(&call(builder, "build", &[]), "tokenize", &[&text.into()])
}

/// The property `key` of an object.
fn get(object: &JsValue, key: &str) -> JsValue {
    js_sys::Reflect::get(object, &key.into()).unwrap()
}

/// The names of the properties of an object, in their order.
fn keys(object: &JsValue) -> Vec<String> {
    strings(&js_sys::Object::keys(&js_sys::Object::from(object.clone())))
}

/// The surfaces of tokens.
fn surfaces(tokens: &JsValue) -> Vec<String> {
    js_sys::Array::from(tokens)
        .iter()
        .map(|token| get(&token, "surface").as_string().unwrap())
        .collect()
}

/// The error string a call throws.
fn error(result: Result<JsValue, JsValue>) -> String {
    match result {
        Ok(value) => format!("accepted: {value:?}"),
        Err(error) => error
            .as_string()
            .unwrap_or_else(|| format!("not a string: {error:?}")),
    }
}

/// The functions of a filtered text that correct an offset.
const CORRECTIONS: [&str; 2] = ["correctStartOffset", "correctEndOffset"];

/// `filteredText[name](offset)`, without a `this`.
fn correct(filtered: &JsValue, name: &str, offset: &JsValue) -> Result<JsValue, JsValue> {
    let correct = js_sys::Function::from(get(filtered, name));
    correct.call1(&JsValue::UNDEFINED, offset)
}

/// The shared cases this build can run: those of IPADIC, and with the
/// feature `dependency` those of its filters.
fn cases() -> Vec<Value> {
    let shared: Value = serde_json::from_str(CASES).unwrap();
    let cases: Vec<Value> = shared["cases"].as_array().unwrap().clone();
    let cases: Vec<Value> = cases
        .into_iter()
        .filter(|case| case["dictionary"] == IPADIC)
        .filter(|case| {
            cfg!(feature = "dependency")
                || !case["token_filters"].to_string().contains("dependency")
        })
        .collect();
    // A file without cases would let every test below pass.
    assert!(cases.len() >= 28, "{}", cases.len());
    cases
}

/// The type and the arguments of each filter of a case. The model of
/// `japanese_dependency` is its bytes here.
fn filters(filters: &Value) -> Vec<(JsValue, JsValue)> {
    let filters = filters.as_array().unwrap().iter();
    filters
        .map(|filter| {
            let kind = filter["kind"].as_str().unwrap();
            let args = from_json(&filter["args"]);
            #[cfg(feature = "dependency")]
            if kind == "japanese_dependency" {
                let model = js_sys::Uint8Array::from(MODEL);
                js_sys::Reflect::set(&args, &"model".into(), &model).unwrap();
            }
            (kind.into(), args)
        })
        .collect()
}

/// The mode of a case.
fn mode(case: &Value) -> JsValue {
    JsMode::parse(case["mode"].as_str().unwrap())
        .unwrap()
        .into()
}

/// The user dictionary of a case, or `undefined`.
fn user_dictionary_of(case: &Value) -> JsValue {
    match case["user_dictionary"].as_str() {
        Some(path) => {
            assert!(path.ends_with("/ipadic_simple_userdic.csv"), "{path}");
            user_dictionary().into()
        }
        None => JsValue::UNDEFINED,
    }
}

/// The tokens of a case, as this binding gives them. The offsets in UTF-16
/// are for Java and C#.
fn expected(case: &Value) -> Value {
    let tokens = case["tokens"].as_array().unwrap().iter();
    let tokens = tokens.map(|token| {
        let mut made = json!({
            "surface": token["surface"],
            "byteStart": token["byte_start"],
            "byteEnd": token["byte_end"],
            "position": token["position"],
            "positionLength": token["position_length"],
            "wordId": token["word_id"],
            "isUnknown": token["is_unknown"],
            "details": token["details"],
        });
        if !token["dependency"].is_null() {
            made["dependency"] = token["dependency"].clone();
        }
        made
    });
    // Through JS, where 1.0 is 1.
    to_json(&from_json(&tokens.collect()))
}

/// The parts applied one by one give the tokens of the tokenizer.
#[wasm_bindgen_test]
fn the_shared_cases_applied_by_hand() {
    let any_tokenizer = call(
        &call(&builder(), "setDictionary", &[&IPADIC.into()]),
        "build",
        &[],
    );
    let dictionary = ipadic();
    for case in cases() {
        let name = &case["name"];
        let mut text = case["text"].clone();
        let mut applied = Vec::new();
        for (kind, args) in filters(&case["character_filters"]) {
            let filter = new_character_filter(&[&kind, &args]).unwrap();
            let filtered = call(&filter, "apply", &[&from_json(&text)]);
            text = to_json(&get(&filtered, "text"));
            applied.insert(0, filtered);
        }
        assert_eq!(text, case["filtered_text"], "{name}");

        let tokenizer = construct_like(
            &any_tokenizer,
            &[&dictionary, &mode(&case), &user_dictionary_of(&case)],
        )
        .unwrap();
        let mut tokens = call(&tokenizer, "tokenize", &[&from_json(&text)]);
        for (kind, args) in filters(&case["token_filters"]) {
            let before = to_json(&tokens);
            let filter = new_token_filter(&[&kind, &args]).unwrap();
            let filtered = call(&filter, "apply", &[&tokens, &dictionary]);
            // The tokens given stay as they are.
            assert_eq!(to_json(&tokens), before, "{name}");
            tokens = filtered;
        }

        for token in js_sys::Array::from(&tokens).iter() {
            for filtered in &applied {
                for (key, name) in ["byteStart", "byteEnd"].into_iter().zip(CORRECTIONS) {
                    let corrected = correct(filtered, name, &get(&token, key)).unwrap();
                    js_sys::Reflect::set(&token, &key.into(), &corrected).unwrap();
                }
            }
        }
        assert_eq!(to_json(&tokens), expected(&case), "{name}");
    }
}

/// The filters as objects in a tokenizer, with the dictionaries as objects.
#[wasm_bindgen_test]
fn the_shared_cases_as_objects_in_a_tokenizer() {
    for case in cases() {
        let builder = builder();
        call(&builder, "setDictionary", &[&ipadic()]);
        call(&builder, "setMode", &[&mode(&case)]);
        let user_dictionary = user_dictionary_of(&case);
        if !user_dictionary.is_undefined() {
            call(&builder, "setUserDictionary", &[&user_dictionary]);
        }
        for (kind, args) in filters(&case["character_filters"]) {
            let filter = new_character_filter(&[&kind, &args]).unwrap();
            call(&builder, "appendCharacterFilter", &[&filter]);
        }
        for (kind, args) in filters(&case["token_filters"]) {
            let filter = new_token_filter(&[&kind, &args]).unwrap();
            call(&builder, "appendTokenFilter", &[&filter]);
        }
        let tokens = build_and_tokenize(&builder, case["text"].as_str().unwrap());
        assert_eq!(to_json(&tokens), expected(&case), "{}", case["name"]);
    }
}

/// The filters by their names in a tokenizer, through the snake_case
/// aliases.
#[wasm_bindgen_test]
fn the_shared_cases_by_name_in_a_tokenizer() {
    for case in cases() {
        let builder = builder();
        call(&builder, "set_dictionary", &[&IPADIC.into()]);
        call(&builder, "set_mode", &[&mode(&case)]);
        let user_dictionary = user_dictionary_of(&case);
        if !user_dictionary.is_undefined() {
            call(&builder, "set_user_dictionary", &[&user_dictionary]);
        }
        for (kind, args) in filters(&case["character_filters"]) {
            call(&builder, "append_character_filter", &[&kind, &args]);
        }
        for (kind, args) in filters(&case["token_filters"]) {
            call(&builder, "append_token_filter", &[&kind, &args]);
        }
        let tokens = build_and_tokenize(&builder, case["text"].as_str().unwrap());
        assert_eq!(to_json(&tokens), expected(&case), "{}", case["name"]);
    }
}

/// `TokenizerBuilder.fromConfig(...args)`.
fn from_config(args: &[&JsValue]) -> Result<JsValue, JsValue> {
    let class = get(&builder(), "constructor");
    call_method(&class, "fromConfig", args)
}

/// The settings and the filters as one configuration (#1721). What JSON does
/// not have, a user dictionary and the bytes of a model, is given to the
/// builder afterwards: its filters run after those of the configuration.
#[wasm_bindgen_test]
fn the_shared_cases_in_a_configuration() {
    for case in cases() {
        let token_filters = case["token_filters"].as_array().unwrap();
        let with_model = token_filters
            .iter()
            .position(|filter| filter["kind"] == "japanese_dependency")
            .unwrap_or(token_filters.len());
        let (in_config, appended) = token_filters.split_at(with_model);
        let config = from_json(&json!({
            "segmenter": { "dictionary": case["dictionary"], "mode": case["mode"] },
            "character_filters": case["character_filters"],
            "token_filters": in_config,
        }));
        let builder = from_config(&[&config]).unwrap();
        let user_dictionary = user_dictionary_of(&case);
        if !user_dictionary.is_undefined() {
            call(&builder, "setUserDictionary", &[&user_dictionary]);
        }
        for (kind, args) in filters(&json!(appended)) {
            call(&builder, "appendTokenFilter", &[&kind, &args]);
        }
        let tokens = build_and_tokenize(&builder, case["text"].as_str().unwrap());
        assert_eq!(to_json(&tokens), expected(&case), "{}", case["name"]);
    }
}

#[wasm_bindgen_test]
fn a_configuration_that_is_no_object_is_refused() {
    for (value, found) in [
        ("null", "null"),
        ("undefined", "null"),
        ("[]", "a list"),
        ("'lindera.yml'", "a string"),
        ("1", "a number"),
        ("true", "a boolean"),
    ] {
        assert_eq!(
            error(from_config(&[&eval(value)])),
            format!("the tokenizer configuration must be a mapping, got {found}")
        );
        if found != "null" {
            assert_eq!(
                error(from_config(&[&eval(&format!("{{ segmenter: {value} }}"))])),
                format!(
                    "`segmenter` of the tokenizer configuration must be a mapping, got {found}"
                )
            );
        }
    }
    // The configuration is left out.
    assert_eq!(
        error(from_config(&[])),
        "the tokenizer configuration must be a mapping, got null"
    );
}

/// `{}` is a builder without settings, and the builder does not change with
/// the object it was made from.
#[wasm_bindgen_test]
fn a_builder_from_a_configuration_has_settings_of_its_own() {
    let builder = from_config(&[&eval("{}")]).unwrap();
    call(&builder, "setDictionary", &[&ipadic()]);
    assert_eq!(surfaces(&build_and_tokenize(&builder, "a")), ["a"]);

    let config = eval("{ token_filters: [{ kind: 'uppercase' }] }");
    let builder = from_config(&[&config]).unwrap();
    js_sys::Array::from(&get(&config, "token_filters")).set_length(0);
    js_sys::Reflect::delete_property(&config.into(), &"token_filters".into()).unwrap();
    call(&builder, "setDictionary", &[&ipadic()]);
    assert_eq!(surfaces(&build_and_tokenize(&builder, "a")), ["A"]);
}

#[wasm_bindgen_test]
fn a_wrong_name_or_wrong_arguments_make_no_filter() {
    let shared: Value = serde_json::from_str(CASES).unwrap();
    let refused = shared["refused"].as_array().unwrap();
    assert_eq!(refused.len(), 10);
    for refused in refused {
        let kind = JsValue::from(refused["kind"].as_str().unwrap());
        let args = from_json(&refused["args"]);
        let made = match refused["filter"].as_str().unwrap() {
            "character_filter" => new_character_filter(&[&kind, &args]),
            _ => new_token_filter(&[&kind, &args]),
        };
        assert_eq!(error(made), refused["message"].as_str().unwrap());
    }
    // A name that is not a string.
    for (kind, found) in [
        (JsValue::from(1), "number"),
        (JsValue::NULL, "null"),
        (JsValue::UNDEFINED, "undefined"),
        (keep(), "object"),
    ] {
        let message = format!("kind must be a string, got {found}");
        assert_eq!(error(new_character_filter(&[&kind])), message);
        assert_eq!(error(new_token_filter(&[&kind])), message);
    }
}

/// Arguments that JSON does not have.
#[wasm_bindgen_test]
fn arguments_without_a_json_form_make_no_filter() {
    let kind = JsValue::from("mapping");
    let function = eval("{ mapping: () => 1 }");
    let endless = eval("(() => { const loop = {}; loop.mapping = loop; return loop; })()");
    for make in [new_character_filter, new_token_filter] {
        let made = make(&[&kind, &function]);
        assert!(made.is_err());
        let made = error(make(&[&kind, &endless]));
        assert!(made.contains("nested more than 128 levels deep"), "{made}");
    }
}

#[wasm_bindgen_test]
fn no_arguments_are_given_in_four_ways() {
    let kind = JsValue::from("lowercase");
    let tokens = eval("[{ surface: 'ABC', byteStart: 0, byteEnd: 3, position: 0 }]");
    for args in [
        vec![&kind],
        vec![&kind, &JsValue::UNDEFINED],
        vec![&kind, &JsValue::NULL],
        vec![&kind, &eval("{}")],
    ] {
        let lowercase = new_token_filter(&args).unwrap();
        let filtered = call(&lowercase, "apply", &[&tokens, &ipadic()]);
        assert_eq!(surfaces(&filtered), ["abc"]);
    }
}

#[wasm_bindgen_test]
fn a_filtered_text_corrects_offsets() {
    let nfkc = character_filter("unicode_normalize", "{ kind: 'nfkc' }");
    let filtered = call(&nfkc, "apply", &[&"㍿の本".into()]);
    assert_eq!(get(&filtered, "text"), "株式会社の本");
    // The replacement of 12 bytes, の, 本, and offsets past the end.
    for (offset, corrected) in [
        (0.0, 0.0),
        (12.0, 3.0),
        (15.0, 6.0),
        (18.0, 9.0),
        (19.0, 9.0),
        (4294967295.0, 9.0),
    ] {
        for name in CORRECTIONS {
            let found = correct(&filtered, name, &JsValue::from(offset)).unwrap();
            assert_eq!(found.as_f64(), Some(corrected), "{name}({offset})");
        }
    }

    // Every offset as the filtered text of the core gives it.
    for (kind, args) in [
        ("unicode_normalize", json!({"kind": "nfkc"})),
        ("regex", json!({"pattern": "[本、]+", "replacement": ""})),
    ] {
        let core = CoreCharacterFilter::new(kind, &args).unwrap();
        let filter = character_filter(kind, &args.to_string());
        for text in ["", "の本", "㍿の本", "本㍿の㍑ＡＢＣ、ﾘﾝｺﾞ㍿"] {
            let filtered = call(&filter, "apply", &[&text.into()]);
            let expected = core.apply(text).unwrap();
            assert_eq!(get(&filtered, "text"), expected.text());
            for offset in 0..expected.text().len() + 5 {
                let found = CORRECTIONS.map(|name| {
                    let found = correct(&filtered, name, &JsValue::from(offset as f64));
                    found.unwrap().as_f64()
                });
                let expected = [
                    expected.correct_start_offset(offset),
                    expected.correct_end_offset(offset),
                ];
                assert_eq!(
                    found,
                    expected.map(|offset| Some(offset as f64)),
                    "{kind}: {text} at {offset}"
                );
            }
        }
    }
}

/// An instance of a class would keep its data on the Rust heap.
#[wasm_bindgen_test]
fn a_filtered_text_is_a_plain_object_with_a_table_of_its_own() {
    let nfkc = character_filter("unicode_normalize", "{ kind: 'nfkc' }");
    let first = call(&nfkc, "apply", &[&"㍿の本".into()]);
    let second = call(&nfkc, "apply", &[&"の㍿".into()]);
    let prototype = js_sys::Object::get_prototype_of(&first);
    assert_eq!(
        JsValue::from(prototype),
        eval("Object.prototype"),
        "a filtered text is not a plain object"
    );
    assert_eq!(
        keys(&first),
        ["text", "correctStartOffset", "correctEndOffset"]
    );
    for (offset, corrected) in [(15.0, [6.0, 6.0]), (3.0, [1.0, 3.0])] {
        let offset = JsValue::from(offset);
        for name in CORRECTIONS {
            let found = [&first, &second].map(|one| correct(one, name, &offset).unwrap().as_f64());
            assert_eq!(found, corrected.map(Some));
        }
    }
}

#[wasm_bindgen_test]
fn what_is_not_an_offset_or_a_text_is_refused() {
    let nfkc = character_filter("unicode_normalize", "{ kind: 'nfkc' }");
    let filtered = call(&nfkc, "apply", &[&"㍿".into()]);
    // The messages are those of the arguments the Rust side checks.
    for (offset, shown) in [
        (-1.0, "-1"),
        (1.5, "1.5"),
        (f64::NAN, "NaN"),
        (f64::INFINITY, "Infinity"),
        (4294967296.0, "4294967296"),
        (1e300, "1e+300"),
    ] {
        for name in CORRECTIONS {
            assert_eq!(
                error(correct(&filtered, name, &JsValue::from(offset))),
                integer_argument_message::<u32>("offset", shown)
            );
        }
    }
    for (value, found) in [
        ("'1'", "string"),
        ("null", "null"),
        ("undefined", "undefined"),
    ] {
        for name in CORRECTIONS {
            assert_eq!(
                error(correct(&filtered, name, &eval(value))),
                format!("offset must be a number, got {found}")
            );
        }
        if value != "'1'" {
            assert_eq!(
                error(call_method(&nfkc, "apply", &[&eval(value)])),
                format!("text must be a string, got {found}")
            );
        }
    }
}

/// A token written in JS, with other properties after its own.
fn token(properties: &str) -> String {
    format!("{{ surface: '東京', byteStart: 3, byteEnd: 9, position: 1, {properties} }}")
}

const DEPENDENCY: &str = "sentence: 0, bunsetsu: 1, head: null, role: 'head_function', score: 0.5";

#[wasm_bindgen_test]
fn a_property_left_out_has_a_default() {
    let made = eval(
        "[{ surface: '東京', byteStart: 3, byteEnd: 9, position: 1, positionLength: 1, \
         wordId: 0, isUnknown: false, details: [] }]",
    );
    for properties in [
        "",
        "positionLength: undefined, wordId: undefined, isUnknown: undefined, \
         details: undefined, dependency: undefined",
    ] {
        let tokens = eval(&format!("[{}]", token(properties)));
        let filtered = call(&keep(), "apply", &[&tokens, &ipadic()]);
        // With the properties in the same order.
        assert_eq!(
            js_sys::JSON::stringify(&filtered).unwrap(),
            js_sys::JSON::stringify(&made).unwrap()
        );
    }
    let none = eval("[]");
    let filtered = call(&keep(), "apply", &[&none, &ipadic()]);
    assert_eq!(to_json(&filtered), json!([]));
}

#[wasm_bindgen_test]
fn a_token_keeps_every_property() {
    let rest = "positionLength: 1, wordId: 0, isUnknown: false";
    let tokens = eval(&format!(
        "[{}, {}, {}, {}, {}]",
        token(&format!(
            "positionLength: 2, wordId: 4294967295, isUnknown: true, \
             details: ['名詞', '', '固有名詞'], dependency: {{ {DEPENDENCY} }}"
        )),
        token(&format!(
            "{rest}, details: [], dependency: {{ {DEPENDENCY}, head: 4, score: -1.25 }}"
        )),
        // Strings with the character that separates them when they cross,
        // and long ones.
        token(&format!(
            "{rest}, details: ['\\n', 'a\\n', '\\nb', '\\u0000', '']"
        )),
        token(&format!(
            "{rest}, surface: 'あ'.repeat(5000), details: ['𠮷'.repeat(32), '𠮷']"
        )),
        token(&format!("{rest}, surface: '', details: ['']")),
    ));
    let filtered = call(&keep(), "apply", &[&tokens, &ipadic()]);
    assert_eq!(to_json(&filtered), to_json(&tokens));
}

/// Half of a surrogate pair is U+FFFD in Rust, whatever the string after it
/// starts with, and does not shift the strings after it.
#[wasm_bindgen_test]
fn half_of_a_surrogate_pair_stays_in_its_string() {
    let high = format!("{}ud842", '\\');
    let low = format!("{}udfb7", '\\');
    let tokens = eval(&format!(
        "[{}, {}]",
        token(&format!("surface: 'a{high}', details: ['{low}b', 'c']")),
        token("details: ['d']")
    ));
    let filtered = js_sys::Array::from(&call(&keep(), "apply", &[&tokens, &ipadic()]));
    assert_eq!(get(&filtered.get(0), "surface"), "a\u{fffd}");
    assert_eq!(
        strings(&get(&filtered.get(0), "details")),
        ["\u{fffd}b", "c"]
    );
    assert_eq!(strings(&get(&filtered.get(1), "details")), ["d"]);
}

/// The error says which property of which token is wrong. The messages of
/// the integers and of the role are those of the other bindings.
#[wasm_bindgen_test]
fn a_wrong_property_is_named() {
    let integer = |name: &str, shown: &str| integer_argument_message::<u32>(name, shown);
    let role = parse_role("tail").unwrap_err().to_string();
    let depends = |other: &str| format!("dependency: {{ {DEPENDENCY}, {other} }}");
    for (properties, message) in [
        (
            "surface: undefined",
            "surface must be a string, got undefined",
        ),
        ("surface: 1", "surface must be a string, got number"),
        (
            "byteStart: undefined",
            "byteStart must be a number, got undefined",
        ),
        ("byteStart: -1", &integer("byteStart", "-1")),
        ("byteEnd: '9'", "byteEnd must be a number, got string"),
        ("byteEnd: NaN", &integer("byteEnd", "NaN")),
        ("position: null", "position must be a number, got null"),
        ("positionLength: 1.5", &integer("positionLength", "1.5")),
        (
            "positionLength: null",
            "positionLength must be a number, got null",
        ),
        ("wordId: 4294967296", &integer("wordId", "4294967296")),
        ("isUnknown: 0", "isUnknown must be a boolean, got number"),
        ("details: '名詞'", "details must be an array, got string"),
        ("details: null", "details must be an array, got null"),
        (
            "details: ['名詞', 1]",
            "details[1] must be a string, got number",
        ),
        ("dependency: null", "dependency must be an object, got null"),
        ("dependency: 1", "dependency must be an object, got number"),
        (
            &depends("sentence: undefined"),
            "dependency.sentence must be a number, got undefined",
        ),
        (
            &depends("bunsetsu: -1"),
            &integer("dependency.bunsetsu", "-1"),
        ),
        (
            &depends("head: undefined"),
            "dependency.head must be a number or null, got undefined",
        ),
        (&depends("head: -1"), &integer("dependency.head", "-1")),
        (&depends("role: 'tail'"), &format!("dependency.{role}")),
        (
            &depends("role: undefined"),
            "dependency.role must be a string, got undefined",
        ),
        (
            &depends("score: '1'"),
            "dependency.score must be a number, got string",
        ),
    ] {
        let tokens = eval(&format!("[{}, {}]", token(""), token(properties)));
        assert_eq!(
            error(call_method(&keep(), "apply", &[&tokens, &ipadic()])),
            format!("tokens[1].{message}"),
            "{properties}"
        );
    }
}

#[wasm_bindgen_test]
fn what_is_not_an_array_of_tokens_is_refused() {
    let one = token("");
    for (tokens, message) in [
        ("['A']", "tokens[0] must be an object, got string"),
        (
            &format!("[{one}, null]"),
            "tokens[1] must be an object, got null",
        ),
        ("new Array(2)", "tokens[0] must be an object, got undefined"),
        ("'A'", "tokens must be an array, got string"),
        (&one, "tokens must be an array, got object"),
        ("undefined", "tokens must be an array, got undefined"),
    ] {
        assert_eq!(
            error(call_method(&keep(), "apply", &[&eval(tokens), &ipadic()])),
            message
        );
    }
    // The glue refuses what is not a dictionary, as elsewhere.
    for dictionary in [JsValue::from(IPADIC), JsValue::UNDEFINED] {
        assert!(call_method(&keep(), "apply", &[&eval("[]"), &dictionary]).is_err());
    }
}

/// A token that cannot be, and what a getter throws. The filter stays usable.
#[wasm_bindgen_test]
fn a_refused_token_leaves_the_filter_usable() {
    let keep = keep();
    let dictionary = ipadic();
    let apply = |tokens: &str| call_method(&keep, "apply", &[&eval(tokens), &dictionary]);
    let first = token("");
    assert_eq!(
        error(apply(&format!(
            "[{first}, {}]",
            token("surface: 'B', byteStart: 2, byteEnd: 1")
        ))),
        "token 1 (\"B\") ends at 1, before its start at 2"
    );
    assert_eq!(
        error(apply(&format!("[{}]", token("positionLength: 0")))),
        "token 0 (\"東京\") has the position length 0"
    );
    let thrown = apply(&format!(
        "[{first}, {{ get surface() {{ throw new RangeError('no surface'); }} }}]"
    ))
    .unwrap_err();
    assert!(thrown.is_instance_of::<js_sys::RangeError>());
    assert_eq!(get(&thrown, "message"), "no surface");
    assert_eq!(surfaces(&apply(&format!("[{first}]")).unwrap()), ["東京"]);
}

#[wasm_bindgen_test]
fn the_builder_takes_a_name_or_an_object_and_nothing_else() {
    let builder = builder();
    let lowercase = token_filter("lowercase", "{}");
    let mapping = character_filter("mapping", "{ mapping: { a: 'b' } }");
    let user_dictionary = JsValue::from(user_dictionary());
    let empty = eval("{}");
    let (null, one) = (JsValue::NULL, JsValue::from(1));
    let with_args = "args cannot be given with a filter object, which has its own";
    let character = "kind must be a string or a CharacterFilter";
    let token = "kind must be a string or a TokenFilter";
    let dictionary = "uri must be a string or a Dictionary";
    let user = "user_dictionary must be a UserDictionary";
    for (names, args, message) in [
        (
            ["appendCharacterFilter", "append_character_filter"],
            vec![&lowercase],
            format!("{character}, got object"),
        ),
        (
            ["appendCharacterFilter", "append_character_filter"],
            vec![&one],
            format!("{character}, got number"),
        ),
        (
            ["appendCharacterFilter", "append_character_filter"],
            vec![&mapping, &empty],
            with_args.to_string(),
        ),
        (
            ["appendTokenFilter", "append_token_filter"],
            vec![&mapping],
            format!("{token}, got object"),
        ),
        (
            ["appendTokenFilter", "append_token_filter"],
            vec![&null],
            format!("{token}, got null"),
        ),
        (
            ["appendTokenFilter", "append_token_filter"],
            vec![&lowercase, &empty],
            with_args.to_string(),
        ),
        (
            ["setDictionary", "set_dictionary"],
            vec![&one],
            format!("{dictionary}, got number"),
        ),
        (
            ["setDictionary", "set_dictionary"],
            vec![&user_dictionary],
            format!("{dictionary}, got object"),
        ),
        (
            ["setUserDictionary", "set_user_dictionary"],
            vec![&null],
            format!("{user}, got null"),
        ),
        (
            ["setUserDictionary", "set_user_dictionary"],
            vec![&ipadic()],
            format!("{user}, got object"),
        ),
    ] {
        for name in names {
            assert_eq!(error(call_method(&builder, name, &args)), message, "{name}");
        }
    }
    // A user dictionary has no path here: the error says how to load one.
    let path = error(call_method(
        &builder,
        "setUserDictionary",
        &[&"a.csv".into()],
    ));
    assert!(path.contains("loadUserDictionaryFromBytesFor()"), "{path}");

    // None of them was appended, and no arguments are `null` or `undefined`.
    call(&builder, "setDictionary", &[&ipadic()]);
    call(&builder, "appendCharacterFilter", &[&mapping, &null]);
    call(
        &builder,
        "appendTokenFilter",
        &[&"uppercase".into(), &JsValue::UNDEFINED],
    );
    assert_eq!(surfaces(&build_and_tokenize(&builder, "a")), ["B"]);
}

#[wasm_bindgen_test]
fn objects_and_names_run_in_the_order_they_were_appended() {
    let map = |from: &str, to: &str| from_json(&json!({"mapping": {from: to}}));
    let mapping = JsValue::from("mapping");
    let mut builder = call(&builder(), "setDictionary", &[&ipadic()]);
    // The handles the methods return configure one builder.
    for (method, args) in [
        ("appendCharacterFilter", vec![&mapping, &map("a", "b")]),
        (
            "appendCharacterFilter",
            vec![&new_character_filter(&[&mapping, &map("b", "c")]).unwrap()],
        ),
        ("appendCharacterFilter", vec![&mapping, &map("c", "d")]),
        (
            "appendTokenFilter",
            vec![&new_token_filter(&[&mapping, &map("d", "e")]).unwrap()],
        ),
        ("appendTokenFilter", vec![&mapping, &map("e", "f")]),
        (
            "appendTokenFilter",
            vec![&new_token_filter(&[&mapping, &map("f", "g")]).unwrap()],
        ),
    ] {
        builder = call(&builder, method, &args);
    }
    assert_eq!(surfaces(&build_and_tokenize(&builder, "a")), ["g"]);
}

/// An object given to a builder stays usable, alone and in another builder
/// (#1238), also after the builder is gone. One that was freed is refused.
#[wasm_bindgen_test]
fn an_object_given_to_a_builder_stays_usable() {
    let normalize = character_filter("unicode_normalize", "{ kind: 'nfkc' }");
    let base_form = token_filter("japanese_base_form", "{}");
    let dictionary = ipadic();
    let user_dictionary = JsValue::from(user_dictionary());
    let results: Vec<Value> = (0..2)
        .map(|_| {
            let builder = builder();
            call(&builder, "setDictionary", &[&dictionary]);
            call(&builder, "setUserDictionary", &[&user_dictionary]);
            call(&builder, "appendCharacterFilter", &[&normalize]);
            call(&builder, "appendTokenFilter", &[&base_form]);
            let tokens = build_and_tokenize(&builder, "㍿の本を読んだ。東京スカイツリー");
            call(&builder, "free", &[]);
            to_json(&tokens)
        })
        .collect();
    assert_eq!(results[0], results[1]);
    let written = results[0].to_string();
    assert!(written.contains("\"読む\""), "{written}");
    assert!(written.contains("\"東京スカイツリー\""), "{written}");
    let filtered = call(&normalize, "apply", &[&"㍿".into()]);
    assert_eq!(get(&filtered, "text"), "株式会社");
    let filtered = call(&base_form, "apply", &[&eval("[]"), &dictionary]);
    assert_eq!(to_json(&filtered), json!([]));

    let builder = builder();
    for (method, object) in [
        ("appendCharacterFilter", normalize),
        ("appendTokenFilter", base_form),
        ("setDictionary", dictionary),
        ("setUserDictionary", user_dictionary),
    ] {
        call(&object, "free", &[]);
        assert!(
            call_method(&builder, method, &[&object]).is_err(),
            "{method}"
        );
    }
}

/// The dictionary is the last one set, whether by its URI or as an object.
#[wasm_bindgen_test]
fn the_last_dictionary_set_is_used() {
    let missing = JsValue::from("embedded://no-such-dictionary");
    let builder = builder();
    call(&builder, "setDictionary", &[&missing]);
    call(&builder, "setDictionary", &[&ipadic()]);
    assert_eq!(surfaces(&build_and_tokenize(&builder, "猫")), ["猫"]);
    call(&builder, "setDictionary", &[&missing]);
    assert!(call_method(&builder, "build", &[]).is_err());
}

/// The filter `japanese_dependency` with its model as bytes.
#[cfg(feature = "dependency")]
mod dependency {
    use super::*;

    const TEXT: &str = "彼は本を読んだ。";

    fn kind() -> JsValue {
        "japanese_dependency".into()
    }

    /// The arguments as an object and as a `Map`, which are the same for
    /// every filter.
    fn with_model(model: &JsValue) -> [JsValue; 2] {
        let object = js_sys::Object::new();
        js_sys::Reflect::set(&object, &"model".into(), model).unwrap();
        let map = js_sys::Map::new();
        map.set(&"model".into(), model);
        [object.into(), map.into()]
    }

    #[wasm_bindgen_test]
    fn a_model_is_given_as_its_bytes() {
        let model = JsValue::from(js_sys::Uint8Array::from(MODEL));
        let by_method = call(&builder(), "setDictionary", &[&ipadic()]);
        call(&by_method, "appendDependencyFilter", &[&model]);
        let expected = to_json(&build_and_tokenize(&by_method, TEXT));
        assert!(expected[0]["dependency"].is_object());
        for args in with_model(&model) {
            let by_name = call(&builder(), "setDictionary", &[&ipadic()]);
            call(&by_name, "appendTokenFilter", &[&kind(), &args]);
            assert_eq!(to_json(&build_and_tokenize(&by_name, TEXT)), expected);
            let filter = new_token_filter(&[&kind(), &args]).unwrap();
            let as_object = call(&builder(), "setDictionary", &[&ipadic()]);
            call(&as_object, "appendTokenFilter", &[&filter]);
            assert_eq!(to_json(&build_and_tokenize(&as_object, TEXT)), expected);
        }
    }

    /// An array and a `Map` of another realm, such as those of an iframe, are
    /// not instances of the classes of this one.
    #[wasm_bindgen_test]
    fn a_model_of_another_realm_is_taken() {
        let context = eval("process.getBuiltinModule('node:vm').createContext()");
        let run = js_sys::Function::from(eval(
            "(context, code) => process.getBuiltinModule('node:vm').runInContext(code, context)",
        ));
        let copy = run
            .call2(
                &JsValue::UNDEFINED,
                &context,
                &"(bytes) => { const model = new Uint8Array(bytes); \
                  return [{ model }, new Map([['model', model]])]; }"
                    .into(),
            )
            .map(js_sys::Function::from)
            .unwrap();
        let model = js_sys::Uint8Array::from(MODEL);
        let made = copy.call1(&JsValue::UNDEFINED, &model).unwrap();
        let mut taken = 0;
        for args in js_sys::Array::from(&made).iter() {
            assert!(!args.is_instance_of::<js_sys::Map>());
            assert!(!get(&args, "model").is_instance_of::<js_sys::Uint8Array>());
            new_token_filter(&[&kind(), &args]).unwrap();
            call(&builder(), "appendTokenFilter", &[&kind(), &args]);
            taken += 1;
        }
        assert_eq!(taken, 2);
    }

    #[wasm_bindgen_test]
    fn a_path_and_bytes_that_are_no_model_are_refused() {
        let path = "japanese_dependency cannot read a model from a path in WebAssembly: \
                    give the bytes of the model, a Uint8Array, as the argument model";
        for model in ["'ipadic.model'", "undefined", "null", "1", "[1, 2]"] {
            for args in with_model(&eval(model)) {
                for refused in [
                    new_token_filter(&[&kind(), &args]),
                    call_method(&builder(), "appendTokenFilter", &[&kind(), &args]),
                ] {
                    let message = error(refused);
                    assert!(message.starts_with(path), "{model}: {message}");
                }
            }
        }
        for args in [JsValue::UNDEFINED, JsValue::NULL] {
            let message = error(new_token_filter(&[&kind(), &args]));
            assert!(message.starts_with(path), "{message}");
        }
        for args in with_model(&eval("new Uint8Array(3)")) {
            for refused in [
                new_token_filter(&[&kind(), &args]),
                call_method(&builder(), "appendTokenFilter", &[&kind(), &args]),
            ] {
                let message = error(refused);
                assert!(message.starts_with("LinderaError("), "{message}");
            }
        }
        // `embedded://` goes on to the filter, which answers for the build.
        for args in with_model(&IPADIC.into()) {
            let made = new_token_filter(&[&kind(), &args]);
            #[cfg(not(feature = "embed-dependency-ipadic"))]
            assert!(error(made).contains("embed-dependency-ipadic"));
            #[cfg(feature = "embed-dependency-ipadic")]
            assert!(made.is_ok());
        }
    }

    /// The tokens a filter needs can be those of a program, such as ones
    /// that were stored as JSON.
    #[wasm_bindgen_test]
    fn tokens_stored_as_json_are_filtered_as_those_of_the_tokenizer() {
        let dictionary = ipadic();
        let [args, _] = with_model(&js_sys::Uint8Array::from(MODEL));
        let depend = new_token_filter(&[&kind(), &args]).unwrap();
        let pairs = token_filter("japanese_dependency_pair", "{ form: 'word_particle' }");
        let builder = call(&builder(), "setDictionary", &[&dictionary]);
        let tokens = build_and_tokenize(&builder, TEXT);
        let tokens = call(&depend, "apply", &[&tokens, &dictionary]);
        let stored = from_json(&to_json(&tokens));
        let filtered = to_json(&call(&pairs, "apply", &[&tokens, &dictionary]));
        assert_ne!(filtered, to_json(&tokens));
        assert_ne!(filtered, json!([]));
        assert_eq!(
            to_json(&call(&pairs, "apply", &[&stored, &dictionary])),
            filtered
        );
    }
}
