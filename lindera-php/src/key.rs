//! The keys of the arrays that `toArray()` makes.
//!
//! A program can turn millions of tokens into arrays. PHP makes a string for
//! every key that an extension gives as Rust text, so each array would have
//! copies of all its keys. The keys here are made once, when PHP loads the
//! extension, and all the arrays share them.

use std::ptr;
use std::sync::atomic::{AtomicPtr, Ordering};

use ext_php_rs::convert::IntoZval;
use ext_php_rs::prelude::*;
use ext_php_rs::types::{ZendHashTable, ZendStr};

/// The keys of `Token::toArray()`, in their order.
pub static TOKEN: [Key; 9] = [
    Key::new("surface"),
    Key::new("byte_start"),
    Key::new("byte_end"),
    Key::new("position"),
    Key::new("position_length"),
    Key::new("word_id"),
    Key::new("is_unknown"),
    Key::new("details"),
    Key::new("dependency"),
];

/// The keys of `TokenDependency::toArray()`, in their order.
pub static DEPENDENCY: [Key; 5] = [
    Key::new("sentence"),
    Key::new("bunsetsu"),
    Key::new("head"),
    Key::new("role"),
    Key::new("score"),
];

/// A key that the arrays share.
pub struct Key {
    /// The text of the key.
    name: &'static str,
    /// The interned string of PHP, or null before [`share`] ran.
    shared: AtomicPtr<ZendStr>,
}

impl Key {
    /// Makes a key that is not shared yet.
    ///
    /// # Arguments
    ///
    /// * `name` - The text of the key.
    ///
    /// # Returns
    ///
    /// The key.
    const fn new(name: &'static str) -> Self {
        Self {
            name,
            shared: AtomicPtr::new(ptr::null_mut()),
        }
    }

    /// Sets the entry of an array with this key.
    ///
    /// # Arguments
    ///
    /// * `array` - The array.
    /// * `value` - The value.
    ///
    /// # Returns
    ///
    /// Nothing, or an exception if the value cannot be converted.
    pub fn insert(&self, array: &mut ZendHashTable, value: impl IntoZval) -> PhpResult<()> {
        // SAFETY: the pointer is null or the one `share` stored in this run
        // of the extension. PHP keeps the strings that are interned while an
        // extension is loaded until it has shut the extension down, and does
        // not change them.
        match unsafe { self.shared.load(Ordering::Acquire).as_ref() } {
            Some(key) => array.insert(key, value),
            None => array.insert(self.name, value),
        }
        .map_err(|e| PhpException::from_message(e.to_string()))
    }
}

/// Makes the strings of the keys: the startup function of the extension.
///
/// PHP can shut an extension down and start it again in one process, which
/// ends the strings of the first run, so every start makes them.
///
/// # Arguments
///
/// * `_type` - Whether PHP loads the extension for good or for a request.
/// * `_module_number` - The number of the extension.
///
/// # Returns
///
/// 0, the success of a startup function.
pub extern "C" fn share(_type: i32, _module_number: i32) -> i32 {
    for key in TOKEN.iter().chain(&DEPENDENCY) {
        let shared = ZendStr::new_interned(key.name, true).into_raw();
        key.shared.store(shared, Ordering::Release);
    }
    0
}
