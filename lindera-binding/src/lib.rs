//! FFI-independent helpers shared by the Lindera language bindings
//! (`lindera-python`, `lindera-php`, `lindera-ruby`, `lindera-nodejs`,
//! `lindera-wasm`).
//!
//! Each binding wraps the core `lindera` crate for its own FFI layer (PyO3,
//! ext-php-rs, magnus, napi, wasm-bindgen) and historically reimplemented the
//! same pure-Rust conversion logic. This crate holds that shared logic as
//! plain Rust so it can be unit-tested without any FFI toolchain.
//!
//! The C API (`lindera-c`) is built on it too, and calls its training of a
//! dictionary ([`trainer`], with the feature `train`). The training of a
//! dependency model ([`dependency_trainer`], #1544) is shared the same way.

pub mod argument;
pub mod dependency_trainer;
pub mod dictionary;
pub mod error;
pub mod filter;
pub mod metadata;
pub mod mode;
pub mod schema;
pub mod token;
pub mod tokenizer;
pub mod trainer;

pub use dependency_trainer::{CoreChunkerTrainerConfig, CoreParserTrainerConfig};
pub use error::{CoreError, CoreResult, ErrorKind};
pub use filter::{
    CoreCharacterFilter, CoreFilteredText, CoreTokenFilter, NO_OFFSET, OffsetCorrection,
    OffsetUnit, Utf16Range,
};
pub use metadata::CoreMetadata;
pub use mode::parse_mode;
pub use schema::{CoreFieldDefinition, CoreFieldType, CoreSchema};
pub use token::{DependencyView, Details, TokenView, parse_role};
pub use tokenizer::{CoreTokenizer, CoreTokenizerBuilder};
pub use trainer::CoreTrainerConfig;
