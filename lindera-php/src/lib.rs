//! # Lindera PHP Bindings
//!
//! PHP bindings for [Lindera](https://github.com/lindera/lindera), a morphological analysis library for CJK text.
//!
//! Lindera provides high-performance tokenization and morphological analysis for:
//! - Japanese (IPADIC, IPADIC NEologd, UniDic)
//! - Korean (ko-dic)
//! - Chinese (CC-CEDICT, Jieba)
//!
//! ## Features
//!
//! - **Dictionary management**: Build, load, and use custom dictionaries
//! - **Tokenization**: Multiple tokenization modes (normal, decompose)
//! - **Filters**: Character and token filters, on their own or in the pipeline of a tokenizer
//! - **Training**: Train custom morphological models (with `train` feature)
//! - **User dictionaries**: Support for custom user dictionaries

pub mod character_filter;
pub mod convert;
pub mod dictionary;
pub mod error;
pub mod key;
pub mod metadata;
pub mod mode;
pub mod schema;
pub mod token;
pub mod token_filter;
pub mod tokenizer;

#[cfg(feature = "train")]
pub mod trainer;

use ext_php_rs::prelude::*;

/// PHP module entry point.
///
/// Registers all classes with the PHP extension system.
///
/// The module is registered as `lindera`, not under the crate name
/// `lindera-php` that ext-php-rs uses by default. PIE requires the
/// `extension-name` in `composer.json` to match `^[A-Za-z][a-zA-Z0-9_]+$`,
/// so the hyphenated crate name cannot be used there, and `php -m`,
/// `extension_loaded()`, `extension=lindera` and the installed `lindera.so`
/// all have to agree on one name.
///
/// # Arguments
///
/// * `module` - The module builder PHP supplies at load time.
///
/// # Returns
///
/// The builder with every class registered.
#[php_module]
pub fn get_module(module: ModuleBuilder) -> ModuleBuilder {
    let module = module
        .name("lindera")
        .startup_function(key::share)
        // Token
        .class::<token::PhpToken>()
        .class::<token::PhpTokenDependency>()
        // Mode and penalty
        .class::<mode::PhpMode>()
        .class::<mode::PhpPenalty>()
        // Schema types
        .class::<schema::PhpFieldType>()
        .class::<schema::PhpFieldDefinition>()
        .class::<schema::PhpSchema>()
        // Metadata types
        .class::<metadata::PhpMetadata>()
        // Dictionary types
        .class::<dictionary::PhpDictionary>()
        .class::<dictionary::PhpUserDictionary>()
        // Filters
        .class::<character_filter::PhpCharacterFilter>()
        .class::<character_filter::PhpFilteredText>()
        .class::<token_filter::PhpTokenFilter>()
        // Tokenizer types
        .class::<tokenizer::PhpTokenizerBuilder>()
        .class::<tokenizer::PhpTokenizer>()
        .class::<tokenizer::PhpNbestResult>();

    #[cfg(feature = "train")]
    let module = module.class::<trainer::PhpTrainer>();

    module
}
