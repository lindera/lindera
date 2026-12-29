//! The token filters as objects of their own (#1704).
//!
//! The work is done by [`lindera_binding::CoreTokenFilter`]; this module
//! only adds the wasm-bindgen wrapper. The tokens cross in both directions as
//! [`crate::token`] says.

use std::rc::Rc;

use serde_json::Value;
use wasm_bindgen::prelude::*;

use lindera_binding::CoreTokenFilter;

#[cfg(feature = "dependency")]
use crate::argument::is_builtin;
use crate::argument::{NamedArgument, string_arg};
use crate::dictionary::JsDictionary;
use crate::json::filter_args_from_js;
use crate::token::{tokens_from_js, tokens_to_js};

/// The filter whose model is given as bytes.
#[cfg(feature = "dependency")]
const JAPANESE_DEPENDENCY: &str = "japanese_dependency";

/// A token filter on its own.
///
/// It is applied to the tokens of a text, or appended to a
/// `TokenizerBuilder` in place of its name. It cannot be changed after it is
/// made, and one filter can be used for any number of texts and builders.
#[wasm_bindgen]
#[derive(Clone)]
pub struct TokenFilter {
    pub(crate) inner: Rc<CoreTokenFilter>,
}

impl NamedArgument for TokenFilter {
    const EXPECTED: &'static str = "kind must be a string or a TokenFilter";
}

#[wasm_bindgen]
impl TokenFilter {
    /// Makes a token filter.
    ///
    /// # Arguments
    ///
    /// * `kind` - The type of the filter, as
    ///   `TokenizerBuilder.appendTokenFilter` takes it.
    /// * `args` - The arguments of the filter, an object; `null` or
    ///   `undefined` for none. The `model` of `japanese_dependency` is the
    ///   bytes of the model, a `Uint8Array`.
    ///
    /// # Returns
    ///
    /// The filter, or an error string for a type that is not a token filter and
    /// for arguments the filter cannot work with. Some mistakes, such as an
    /// argument that the filter does not know, are ignored with a warning in
    /// v7, and will be errors in v8.0.0.
    #[wasm_bindgen(constructor)]
    pub fn new(
        #[wasm_bindgen(unchecked_param_type = "string")] kind: JsValue,
        #[wasm_bindgen(unchecked_optional_param_type = "any")] args: Option<JsValue>,
    ) -> Result<TokenFilter, JsValue> {
        let kind = string_arg("kind", &kind)?;
        let inner = match TokenFilterArgs::from_js(&kind, args.unwrap_or_default())? {
            TokenFilterArgs::Json(args) => CoreTokenFilter::new(&kind, &args),
            #[cfg(feature = "dependency")]
            TokenFilterArgs::DependencyModel(model) => {
                CoreTokenFilter::from_dependency_model(model)
            }
        }
        .map_err(|err| JsValue::from_str(&err.to_string()))?;
        Ok(Self {
            inner: Rc::new(inner),
        })
    }

    /// Applies the filter to the tokens of a text.
    ///
    /// # Arguments
    ///
    /// * `tokens` - The tokens, of a tokenizer or made by a program, in the
    ///   order of the text. They stay as they are.
    /// * `dictionary` - The `Dictionary` of the tokens. The filter reads its
    ///   schema, which names the details of a token, and its name; it does
    ///   not look a word up.
    ///
    /// # Returns
    ///
    /// The filtered tokens, as new objects, or an error string for a token
    /// whose property is missing or has a wrong value, which names the
    /// property, for a token that ends before its start or has the position
    /// length 0, and for tokens the filter refuses.
    #[wasm_bindgen(unchecked_return_type = "Token[]")]
    pub fn apply(
        &self,
        #[wasm_bindgen(unchecked_param_type = "TokenInit[]")] tokens: JsValue,
        dictionary: &JsDictionary,
    ) -> Result<JsValue, JsValue> {
        let tokens = tokens_from_js(&tokens)?;
        let filtered = self
            .inner
            .apply(&tokens, &dictionary.inner)
            .map_err(|err| JsValue::from_str(&err.to_string()))?;
        Ok(tokens_to_js(&filtered))
    }

    /// Returns a handle sharing the filter of `filter`, for
    /// the arguments that take one and leave it usable; hidden from the
    /// TypeScript declarations.
    #[wasm_bindgen(js_name = "__copyOf", skip_typescript)]
    pub fn copy_of(filter: &TokenFilter) -> TokenFilter {
        filter.clone()
    }
}

/// The arguments of a token filter.
pub(crate) enum TokenFilterArgs {
    /// As JSON: those of every filter.
    Json(Value),
    /// The bytes of the model of `japanese_dependency`, which JSON does not
    /// have.
    #[cfg(feature = "dependency")]
    DependencyModel(Vec<u8>),
}

impl TokenFilterArgs {
    /// Reads the arguments of a token filter.
    ///
    /// # Arguments
    ///
    /// * `kind` - The type of the filter.
    /// * `args` - Its arguments; `null` or `undefined` for none.
    ///
    /// # Returns
    ///
    /// The arguments, or an error string when they have no JSON form, and
    /// for a `japanese_dependency` without a model it can read.
    #[cfg_attr(not(feature = "dependency"), allow(unused_variables))]
    pub(crate) fn from_js(kind: &str, args: JsValue) -> Result<Self, JsValue> {
        #[cfg(feature = "dependency")]
        if kind == JAPANESE_DEPENDENCY {
            return Self::dependency(args);
        }
        filter_args_from_js(args).map(Self::Json)
    }

    /// Reads the arguments of `japanese_dependency`.
    ///
    /// # Arguments
    ///
    /// * `args` - The arguments, an object or a `Map` with a `model`.
    ///
    /// # Returns
    ///
    /// The bytes of the model, or the arguments that name a model embedded in
    /// the build; or an error string. A path cannot be read in WebAssembly,
    /// and the error of the read would not say what to do.
    #[cfg(feature = "dependency")]
    fn dependency(args: JsValue) -> Result<Self, JsValue> {
        let key = JsValue::from("model");
        let model = if is_builtin(&args, "Map") {
            args.unchecked_ref::<js_sys::Map>().get(&key)
        } else if args.is_object() {
            js_sys::Reflect::get(&args, &key)?
        } else {
            JsValue::UNDEFINED
        };
        if is_builtin(&model, "Uint8Array") {
            let model = js_sys::Uint8Array::new(&model);
            return Ok(Self::DependencyModel(model.to_vec()));
        }
        match model.as_string() {
            Some(model) if model.starts_with("embedded://") => {
                filter_args_from_js(args).map(Self::Json)
            }
            _ => Err(JsValue::from_str(
                "japanese_dependency cannot read a model from a path in WebAssembly: \
                 give the bytes of the model, a Uint8Array, as the argument model, or \
                 embedded://ipadic in a build with embed-dependency-ipadic",
            )),
        }
    }
}
