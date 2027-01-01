//! Reading the contents of files a program gives to the functions that load
//! a dictionary from memory (#1751).
//!
//! The glue of a `&[u8]` parameter takes whatever has a `length`, and reads
//! an `ArrayBuffer`, which has none, as no bytes at all. So the contents are
//! taken as a `JsValue` and checked here, with the messages of lindera-nodejs.

use js_sys::{Array, ArrayBuffer, Object, Uint8Array};
use lindera::dictionary::util::Data;
use wasm_bindgen::prelude::*;

use crate::argument::{is_builtin, wrong_type};

/// What the argument `files` must be, for its errors.
const FILES: &str = "files must be an object with the content of each file by its name";

#[wasm_bindgen]
extern "C" {
    /// A `Uint8Array`, for the constructor below.
    #[wasm_bindgen(js_name = Uint8Array)]
    type View;

    /// `new Uint8Array(source)`, a view of the whole of a buffer or a copy of
    /// an array of numbers. `catch` takes what it throws for a detached buffer
    /// or an element that is no number, which the constructor of `js_sys` does
    /// not: the exception would leave the other arguments borrowed for good.
    #[wasm_bindgen(constructor, js_class = "Uint8Array", catch)]
    fn new(source: &JsValue) -> Result<View, JsValue>;
}

/// The content of a file, which is still in the memory of JavaScript.
///
/// It is copied into the memory of WebAssembly, which never shrinks, when the
/// dictionary reads the file. A file that the dictionary does not read is not
/// copied.
pub struct Content(Uint8Array);

impl Content {
    /// Reads an argument that is the content of a file.
    ///
    /// # Arguments
    ///
    /// * `name` - The argument as JS callers write it, such as `csv`.
    /// * `value` - Its value.
    ///
    /// # Returns
    ///
    /// The content, for a `Uint8Array`, such as a `Buffer` of Node.js, and for
    /// an `ArrayBuffer`. Otherwise an error that names the argument, also for
    /// one whose bytes went to a worker (a detached buffer): it would read as
    /// an empty one.
    pub fn from_js(name: &str, value: &JsValue) -> Result<Self, JsValue> {
        let expected = format!("{name} must be a Uint8Array or an ArrayBuffer");
        let view = is_builtin(value, "Uint8Array");
        let buffer = if view {
            value.unchecked_ref::<Uint8Array>().buffer().into()
        } else if is_builtin(value, "ArrayBuffer") {
            value.clone()
        } else {
            return Err(wrong_type(&expected, value));
        };
        let whole = View::new(&buffer)
            .map_err(|_| JsValue::from_str(&format!("{expected}, got one that is detached")))?;
        let bytes = if view { value } else { whole.as_ref() };
        Ok(Self(bytes.clone().unchecked_into()))
    }

    /// Reads an argument of a function that was there in v7.5.0, which takes an
    /// array of numbers too: the glue of a `&[u8]` parameter declares
    /// `Uint8Array | number[]`.
    ///
    /// # Arguments
    ///
    /// * `name` - The argument as JS callers write it, such as `csv`.
    /// * `value` - Its value.
    ///
    /// # Returns
    ///
    /// The content, whose bytes are the numbers of an array, or what JavaScript
    /// throws for an element that it cannot make a number of, such as a
    /// `BigInt`. For another value, what [`Content::from_js`] returns.
    pub fn from_js_or_numbers(name: &str, value: &JsValue) -> Result<Self, JsValue> {
        if Array::is_array(value) {
            return Ok(Self(View::new(value)?.unchecked_into()));
        }
        Self::from_js(name, value)
    }

    /// Copies the bytes into the memory of WebAssembly.
    ///
    /// # Returns
    ///
    /// The bytes.
    pub fn to_vec(&self) -> Vec<u8> {
        self.0.to_vec()
    }
}

impl From<Content> for Data {
    /// Copies the content, for the dictionary that keeps it.
    fn from(content: Content) -> Self {
        content.to_vec().into()
    }
}

/// Reads the argument `files` of `loadDictionaryFromBytes`, an object whose
/// own enumerable properties are the files.
///
/// Nothing is copied yet, so that all the JavaScript that the object can run,
/// such as a getter, has run before the first content is checked.
///
/// # Arguments
///
/// * `files` - The argument.
///
/// # Returns
///
/// The name of each file with its content, or what a getter of the object
/// threw. Otherwise an error for a value that is not an object, for a content
/// that is not bytes, with the name of the file, and for
///
/// * an object without properties, as a `Map` and a `Promise` are: the files
///   it may hold would be reported as missing
/// * a typed array, such as the content of one file, whose every element
///   would be read as a file
pub fn files_from_js(files: &JsValue) -> Result<Vec<(String, Content)>, JsValue> {
    if !files.is_object() {
        return Err(wrong_type(FILES, files));
    }
    if ArrayBuffer::is_view(files) {
        return Err(JsValue::from_str(&format!("{FILES}, got a typed array")));
    }
    let entries = Object::entries_typed(files.unchecked_ref::<Object>())?;
    if entries.length() == 0 {
        return Err(JsValue::from_str(&format!(
            "{FILES}, got an object without properties"
        )));
    }
    entries
        .iter()
        .map(|entry| {
            let (name, content) = entry.into_tuple();
            let name = String::from(name);
            let content = Content::from_js(&format!("files[{name:?}]"), &content)?;
            Ok((name, content))
        })
        .collect()
}

#[cfg(all(test, target_arch = "wasm32"))]
mod tests {
    use wasm_bindgen_test::wasm_bindgen_test;

    use super::*;
    use crate::test_utils::eval;

    /// The bytes of a content, or the error that reading it gives.
    fn read(value: &JsValue) -> Result<Vec<u8>, String> {
        Content::from_js("csv", value)
            .map(|content| content.to_vec())
            .map_err(|error| error.as_string().unwrap())
    }

    /// The error that reading the files gives, with the debug form of one
    /// that is not a string.
    fn files_error(value: &JsValue) -> String {
        match files_from_js(value) {
            Ok(files) => panic!("{} files were read", files.len()),
            Err(error) => error.as_string().unwrap_or_else(|| format!("{error:?}")),
        }
    }

    /// Every form of bytes that a program gets from a file, a `fetch` or a
    /// worker, also from another realm, as those of a program under test in
    /// Jest are.
    #[wasm_bindgen_test]
    fn a_content_is_a_uint8_array_or_an_array_buffer() {
        let mut wrong = Vec::new();
        for expression in [
            "new Uint8Array([1, 2, 3])",
            "new Uint8Array([1, 2, 3]).buffer",
            "Buffer.from([1, 2, 3])",
            "new Uint8Array([9, 9, 1, 2, 3, 9]).subarray(2, 5)",
            "(() => { const shared = new Uint8Array(new SharedArrayBuffer(3)); \
             shared.set([1, 2, 3]); return shared; })()",
            "process.getBuiltinModule('node:vm').runInNewContext('new Uint8Array([1, 2, 3])')",
            "process.getBuiltinModule('node:vm')\
             .runInNewContext('new Uint8Array([1, 2, 3]).buffer')",
        ] {
            let bytes = read(&eval(expression));
            if bytes.as_deref() != Ok(&[1, 2, 3]) {
                wrong.push((expression, bytes));
            }
        }
        for expression in ["new Uint8Array(0)", "new ArrayBuffer(0)"] {
            let bytes = read(&eval(expression));
            if bytes.as_deref() != Ok(&[]) {
                wrong.push((expression, bytes));
            }
        }
        assert!(wrong.is_empty(), "{wrong:?}");
    }

    /// Another value is an error that names the argument and the type. An
    /// array of numbers is one too, but for the functions of v7.5.0.
    #[wasm_bindgen_test]
    fn a_content_of_another_type_is_an_error() {
        let mut wrong = Vec::new();
        for (expression, found) in [
            ("'bytes'", "string"),
            ("1", "number"),
            ("null", "null"),
            ("undefined", "undefined"),
            ("() => new Uint8Array(1)", "function"),
            ("[1, 2, 3]", "object"),
            ("new Uint16Array(2)", "object"),
            ("new Uint8ClampedArray(2)", "object"),
            ("new DataView(new ArrayBuffer(2))", "object"),
            ("new SharedArrayBuffer(2)", "object"),
            ("Promise.resolve(new Uint8Array(1))", "object"),
        ] {
            let error = read(&eval(expression));
            let expected = format!("csv must be a Uint8Array or an ArrayBuffer, got {found}");
            if error.as_ref() != Err(&expected) {
                wrong.push((expression, error));
            }
        }
        assert!(wrong.is_empty(), "{wrong:?}");
    }

    /// The functions of v7.5.0 take an array of numbers, and check another
    /// value as the others do.
    #[wasm_bindgen_test]
    fn a_content_can_be_an_array_of_numbers() {
        let read = |expression| {
            Content::from_js_or_numbers("csv", &eval(expression))
                .map(|content| content.to_vec())
                .map_err(|error| error.as_string().unwrap())
        };
        assert_eq!(read("[1, 2, 255]"), Ok(vec![1, 2, 255]));
        assert_eq!(read("[]"), Ok(Vec::new()));
        assert_eq!(read("new Uint8Array([1, 2, 3]).buffer"), Ok(vec![1, 2, 3]));
        assert_eq!(
            read("'bytes'"),
            Err("csv must be a Uint8Array or an ArrayBuffer, got string".to_string())
        );
    }

    /// A buffer that was transferred reads as an empty one, which an empty
    /// user dictionary is.
    #[wasm_bindgen_test]
    fn a_detached_content_is_an_error() {
        for made in ["buffer", "new Uint8Array(buffer)"] {
            let value = eval(&format!(
                "(() => {{ const buffer = new ArrayBuffer(8); const made = {made}; \
                 structuredClone(buffer, {{ transfer: [buffer] }}); return made; }})()"
            ));
            assert_eq!(
                read(&value),
                Err(
                    "csv must be a Uint8Array or an ArrayBuffer, got one that is detached"
                        .to_string()
                ),
                "{made}"
            );
        }
    }

    /// The files are the properties of the object itself that a program sees
    /// in `Object.keys`.
    #[wasm_bindgen_test]
    fn files_are_the_own_properties_of_an_object() {
        let files = files_from_js(&eval(
            "Object.assign(Object.create({ inherited: new Uint8Array(1) }), {
                'dict.trie': new Uint8Array([1]),
                '辞書.txt': new Uint8Array([2]).buffer,
                [Symbol('a symbol')]: 'not a file',
            })",
        ))
        .unwrap_or_else(|error| panic!("{error:?}"));
        let files: Vec<(&str, Vec<u8>)> = files
            .iter()
            .map(|(name, content)| (name.as_str(), content.to_vec()))
            .collect();
        assert_eq!(files, [("dict.trie", vec![1]), ("辞書.txt", vec![2])]);
    }

    /// The error of a content names its file.
    #[wasm_bindgen_test]
    fn the_error_of_a_content_names_its_file() {
        assert_eq!(
            files_error(&eval(
                "{ 'metadata.json': new Uint8Array(1), 'dict.trie': 'bytes' }"
            )),
            r#"files["dict.trie"] must be a Uint8Array or an ArrayBuffer, got string"#
        );
    }

    /// What is not an object with files says so, instead of an error about
    /// the first file that is missing.
    #[wasm_bindgen_test]
    fn files_that_are_no_object_with_files_are_an_error() {
        let mut wrong = Vec::new();
        for (expression, found) in [
            ("'lindera-ipadic'", "string"),
            ("null", "null"),
            ("undefined", "undefined"),
            ("() => ({})", "function"),
            ("{}", "an object without properties"),
            (
                "new Map([['dict.trie', new Uint8Array(1)]])",
                "an object without properties",
            ),
            (
                "Promise.resolve({ 'dict.trie': new Uint8Array(1) })",
                "an object without properties",
            ),
            ("new ArrayBuffer(8)", "an object without properties"),
            ("new Uint8Array(1 << 25)", "a typed array"),
        ] {
            let error = files_error(&eval(expression));
            if error != format!("{FILES}, got {found}") {
                wrong.push((expression, error));
            }
        }
        assert!(wrong.is_empty(), "{wrong:?}");
    }

    /// The exception of a getter reaches the program as it is.
    #[wasm_bindgen_test]
    fn the_exception_of_a_getter_is_thrown() {
        let error = files_from_js(&eval(
            "{ get 'dict.trie'() { throw new RangeError('of the program'); } }",
        ))
        .err()
        .unwrap();
        let error: js_sys::RangeError = error.dyn_into().unwrap();
        assert_eq!(error.message(), "of the program");
    }

    /// A getter that takes the bytes of a content away is found: the contents
    /// are checked when every getter has run.
    #[wasm_bindgen_test]
    fn a_getter_cannot_detach_a_content_that_was_checked() {
        let files = eval(
            "(() => { const first = new ArrayBuffer(8); return {
                first,
                get second() {
                    structuredClone(first, { transfer: [first] });
                    return new Uint8Array(1);
                },
            }; })()",
        );
        assert_eq!(
            files_error(&files),
            r#"files["first"] must be a Uint8Array or an ArrayBuffer, got one that is detached"#
        );
    }
}
