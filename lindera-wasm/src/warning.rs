//! The warnings of Lindera, such as those about a mistake in a configuration
//! (#1728), on the console of JavaScript.
//!
//! Elsewhere they go to stderr, and what a module of WebAssembly writes there
//! goes nowhere.

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    /// `console.warn`. `catch` takes what it throws, such as a
    /// `ReferenceError` where there is no console: a warning must not make the
    /// call fail that it is about.
    #[wasm_bindgen(catch, js_namespace = console, js_name = warn)]
    fn console_warn(message: &str) -> Result<(), JsValue>;
}

/// Runs when the module is loaded, before anything can give a warning.
/// `private` keeps it out of what the module exports.
#[wasm_bindgen(start, private)]
fn send_warnings_to_the_console() {
    lindera::config::set_warning_writer(|warning| {
        // A console that throws is as good as none.
        let _ = console_warn(warning);
    });
}

#[cfg(all(test, target_arch = "wasm32"))]
mod tests {
    use js_sys::{Array, Function, Reflect};
    use wasm_bindgen_test::*;

    use super::*;
    use crate::tokenizer::TokenizerBuilder;

    /// Gives `configs` to `TokenizerBuilder.fromConfig` while `console.warn`
    /// is `warn`, a function of JavaScript.
    ///
    /// The runner of the tests leaves out the function that runs when the
    /// module is loaded, so it is called here. `tests/test_warnings.mjs`
    /// checks that a program does not have to.
    fn from_configs(warn: &Function, configs: &[&str]) {
        send_warnings_to_the_console();
        let console = Reflect::get(&js_sys::global(), &"console".into()).unwrap();
        let original = Reflect::get(&console, &"warn".into()).unwrap();
        Reflect::set(&console, &"warn".into(), warn).unwrap();
        let made: Vec<bool> = configs
            .iter()
            .map(|config| {
                let config = js_sys::JSON::parse(config).unwrap();
                TokenizerBuilder::from_config(config).is_ok()
            })
            .collect();
        Reflect::set(&console, &"warn".into(), &original).unwrap();
        assert!(made.iter().all(|made| *made), "{made:?}");
    }

    /// A mistake is a warning on the console, once.
    #[wasm_bindgen_test]
    fn a_mistake_in_a_configuration_is_on_the_console() {
        let warnings = Array::new();
        let push = Reflect::get(&warnings, &"push".into()).unwrap();
        let warn = Function::from(push).bind0(&warnings);
        let config = r#"{"token_filter": []}"#;
        from_configs(&warn, &[config, config]);
        assert_eq!(
            crate::test_utils::strings(&warnings),
            [
                "Warning: unknown key `token_filter` in the tokenizer configuration, which takes \
                 `segmenter`, `character_filters` and `token_filters`; it is ignored, and will be \
                 an error in v8.0.0"
            ]
        );
    }

    /// A console that throws does not make the call fail.
    #[wasm_bindgen_test]
    fn a_console_that_throws_is_ignored() {
        let warn = Function::new_no_args("throw new Error('no console')");
        from_configs(&warn, &[r#"{"character_filter": []}"#]);
    }
}
