//! Shared macros for the per-dictionary crates (`lindera-ipadic`,
//! `lindera-ko-dic`, `lindera-unidic`, `lindera-sudachidict`,
//! `lindera-cc-cedict`, `lindera-jieba`, `lindera-ipadic-neologd`).
//!
//! Each of those crates' `embedded` module used to contain ~90 lines of
//! identical boilerplate that differed only in the dictionary subdirectory
//! name and the loader struct name.
//! [`embedded_dictionary!`](crate::embedded_dictionary) generates that
//! boilerplate from those two inputs.

/// Generates the embedded-dictionary loader for a dictionary crate.
///
/// The dictionary data is baked into the binary with `include_bytes!`,
/// reading from the `LINDERA_WORK_DIR` directory populated by the crate's
/// build script.
///
/// The files are returned from a private `fn` rather than bound to a `const`
/// or a `static`. A `const` body is encoded into the crate's metadata at
/// roughly 4x its size and a `static`'s initializer at 1x, so either puts
/// every dictionary byte into `lib.rmeta`, which roughly doubles the crate's
/// `rlib` and adds to the time and the memory that compiling it takes. The
/// body of a private, non-generic, non-`#[inline]` `fn` is not encoded. Keep
/// it that way: making `files()` `pub` or `load()` `#[inline]` brings the
/// bytes back into the metadata in release builds.
///
/// `include_bytes!` aligns the bytes to 1 only, which every file can take:
/// [`ConnectionCostMatrix`](crate::dictionary::connection_cost_matrix::ConnectionCostMatrix)
/// reads `matrix.mtx` in place at any address.
///
/// * `$dir` — the dictionary subdirectory inside `LINDERA_WORK_DIR`
///   (e.g. `"/lindera-ipadic"`).
/// * `$loader` — the public loader struct name (e.g. `EmbeddedIPADICLoader`).
///
/// # Example
///
/// ```ignore
/// lindera_dictionary::embedded_dictionary!("/lindera-ipadic", EmbeddedIPADICLoader);
/// ```
#[macro_export]
macro_rules! embedded_dictionary {
    ($dir:literal, $loader:ident) => {
        /// Returns the files of the dictionary: the name of each with its bytes.
        fn files() -> [(&'static str, &'static [u8]); 9] {
            [
                (
                    "metadata.json",
                    include_bytes!(concat!(env!("LINDERA_WORK_DIR"), $dir, "/metadata.json")),
                ),
                (
                    "char_def.bin",
                    include_bytes!(concat!(env!("LINDERA_WORK_DIR"), $dir, "/char_def.bin")),
                ),
                (
                    "matrix.mtx",
                    include_bytes!(concat!(env!("LINDERA_WORK_DIR"), $dir, "/matrix.mtx")),
                ),
                (
                    "dict.trie",
                    include_bytes!(concat!(env!("LINDERA_WORK_DIR"), $dir, "/dict.trie")),
                ),
                (
                    "dict.valsidx",
                    include_bytes!(concat!(env!("LINDERA_WORK_DIR"), $dir, "/dict.valsidx")),
                ),
                (
                    "dict.vals",
                    include_bytes!(concat!(env!("LINDERA_WORK_DIR"), $dir, "/dict.vals")),
                ),
                (
                    "dict.wordsidx",
                    include_bytes!(concat!(env!("LINDERA_WORK_DIR"), $dir, "/dict.wordsidx")),
                ),
                (
                    "dict.words",
                    include_bytes!(concat!(env!("LINDERA_WORK_DIR"), $dir, "/dict.words")),
                ),
                (
                    "unk.bin",
                    include_bytes!(concat!(env!("LINDERA_WORK_DIR"), $dir, "/unk.bin")),
                ),
            ]
        }

        /// Loads the embedded dictionary from data baked into the binary.
        ///
        /// The format is checked here too: `include_bytes!` bakes in whatever
        /// the build script produced, so a cache directory left behind by
        /// another format version must be caught.
        pub fn load() -> $crate::LinderaResult<$crate::dictionary::Dictionary> {
            $crate::dictionary::Dictionary::load_from_bytes(files())
        }

        /// Loader that returns the dictionary embedded in the binary.
        pub struct $loader;

        impl Default for $loader {
            fn default() -> Self {
                Self::new()
            }
        }

        impl $loader {
            pub fn new() -> Self {
                Self
            }
        }

        impl $crate::loader::DictionaryLoader for $loader {
            fn load(&self) -> $crate::LinderaResult<$crate::dictionary::Dictionary> {
                load()
            }
        }
    };
}
