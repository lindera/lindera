//! The result of a tokenization: arrays with a fixed layout, which a caller
//! reads without calling the library again, and the handle that owns them.

use std::ffi::c_char;

use lindera::token::BunsetsuRole;
use lindera_binding::TokenView;

use crate::string::LinderaStr;

/// What a token is in its bunsetsu: one of the `LINDERA_BUNSETSU_ROLE_*`
/// constants.
pub type LinderaBunsetsuRole = u32;

/// The head word of the bunsetsu.
pub const LINDERA_BUNSETSU_ROLE_HEAD: LinderaBunsetsuRole = 0;
/// The function word of the bunsetsu.
pub const LINDERA_BUNSETSU_ROLE_FUNCTION: LinderaBunsetsuRole = 1;
/// The head word and the function word at once.
pub const LINDERA_BUNSETSU_ROLE_HEAD_FUNCTION: LinderaBunsetsuRole = 2;
/// Neither of the two.
pub const LINDERA_BUNSETSU_ROLE_OTHER: LinderaBunsetsuRole = 3;

/// The `head` of the last bunsetsu of a sentence, which depends on no other.
pub const LINDERA_NO_HEAD: u32 = u32::MAX;

/// The bit of `LinderaToken.flags` that is set when the word is not in the
/// dictionary.
pub const LINDERA_TOKEN_FLAG_UNKNOWN: u32 = 1;

/// The bunsetsu of a token and what that bunsetsu depends on, which the
/// token filter `japanese_dependency` writes.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinderaTokenDependency {
    /// The score of the decision that attached the bunsetsu to its head.
    pub score: f64,
    /// The number of the sentence in the text, from 0.
    pub sentence: u32,
    /// The number of the bunsetsu of the token in its sentence, from 0.
    pub bunsetsu: u32,
    /// The number of the bunsetsu that one depends on, or `LINDERA_NO_HEAD`
    /// for the last bunsetsu of a sentence.
    pub head: u32,
    /// What the token is in its bunsetsu.
    pub role: LinderaBunsetsuRole,
}

/// A token. Its pointers are into the result it was read from, and are valid
/// until that result is freed.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LinderaToken {
    /// The surface form.
    pub surface: LinderaStr,
    /// Where the token starts in the text that was tokenized, in bytes.
    pub byte_start: usize,
    /// Where the token ends in that text (exclusive), in bytes.
    pub byte_end: usize,
    /// The position of the token among the tokens, from 0.
    pub position: usize,
    /// The details: the fields of the word in the dictionary (the part of
    /// speech, the reading and so on), `details_len` of them.
    pub details: *const LinderaStr,
    /// The number of details.
    pub details_len: usize,
    /// The dependency of the token, or null unless the token filter
    /// `japanese_dependency` wrote one.
    pub dependency: *const LinderaTokenDependency,
    /// The ID of the word in the dictionary.
    pub word_id: u32,
    /// Bits: `LINDERA_TOKEN_FLAG_UNKNOWN`. The other bits are 0.
    pub flags: u32,
}

/// The tokens of a text: what `lindera_tokenizer_tokenize` fills. The arrays
/// belong to the result the same call gave, and are valid until
/// `lindera_result_free` frees it.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LinderaTokens {
    /// The tokens, `len` of them, in the order of the text. Null when `len`
    /// is 0.
    pub tokens: *const LinderaToken,
    /// The number of tokens.
    pub len: usize,
    /// The one block of bytes every string of these tokens points into. A
    /// caller that copies the strings can copy this block once and find each
    /// string by its distance from `arena.ptr`.
    pub arena: LinderaStr,
}

impl LinderaTokens {
    /// The value of a result without tokens, and of a call that failed.
    pub(crate) const EMPTY: Self = Self {
        tokens: std::ptr::null(),
        len: 0,
        arena: LinderaStr::NONE,
    };
}

// The layout is part of the binary interface: a change here goes with a new
// LINDERA_ABI_VERSION. The C tests assert the same sizes.
#[cfg(target_pointer_width = "64")]
const _: () = {
    assert!(size_of::<LinderaStr>() == 16 && align_of::<LinderaStr>() == 8);
    assert!(size_of::<LinderaTokenDependency>() == 24 && align_of::<LinderaTokenDependency>() == 8);
    assert!(size_of::<LinderaToken>() == 72 && align_of::<LinderaToken>() == 8);
    assert!(size_of::<LinderaTokens>() == 32 && align_of::<LinderaTokens>() == 8);
};

/// What owns the memory of one tokenization. `lindera_result_free` frees it,
/// and with it every array and string the call gave.
pub struct LinderaResult {
    /// The bytes of every surface and detail.
    arena: Box<[u8]>,
    /// The details of all tokens, token after token. The tokens point into
    /// it; nothing but the tests reads the field itself.
    #[cfg_attr(not(test), allow(dead_code))]
    details: Box<[LinderaStr]>,
    /// The dependencies of the tokens that have one. The tokens point into
    /// it, as into the details.
    #[cfg_attr(not(test), allow(dead_code))]
    dependencies: Box<[LinderaTokenDependency]>,
    /// The tokens.
    tokens: Box<[LinderaToken]>,
}

// SAFETY: the pointers inside a result point into the boxes the same result
// owns, which never move and are never written after the result is made. So
// a result can be read from several threads at once, and freed by any.
unsafe impl Send for LinderaResult {}
// SAFETY: as above.
unsafe impl Sync for LinderaResult {}

/// The constant that stands for a role.
///
/// # Arguments
///
/// * `role` - The role of a token in its bunsetsu.
///
/// # Returns
///
/// One of the `LINDERA_BUNSETSU_ROLE_*` constants.
fn role_of(role: BunsetsuRole) -> LinderaBunsetsuRole {
    match role {
        BunsetsuRole::Head => LINDERA_BUNSETSU_ROLE_HEAD,
        BunsetsuRole::Function => LINDERA_BUNSETSU_ROLE_FUNCTION,
        BunsetsuRole::HeadAndFunction => LINDERA_BUNSETSU_ROLE_HEAD_FUNCTION,
        BunsetsuRole::Other => LINDERA_BUNSETSU_ROLE_OTHER,
    }
}

/// The name of a role, as text that ends with a NUL.
///
/// # Arguments
///
/// * `role` - One of the `LINDERA_BUNSETSU_ROLE_*` constants.
///
/// # Returns
///
/// The name with its NUL, or `"unknown\0"` for a value that is no role.
fn role_name(role: LinderaBunsetsuRole) -> &'static str {
    match role {
        LINDERA_BUNSETSU_ROLE_HEAD => "head\0",
        LINDERA_BUNSETSU_ROLE_FUNCTION => "function\0",
        LINDERA_BUNSETSU_ROLE_HEAD_FUNCTION => "head_function\0",
        LINDERA_BUNSETSU_ROLE_OTHER => "other\0",
        _ => "unknown\0",
    }
}

impl LinderaResult {
    /// Packs the tokens of a text into one result.
    ///
    /// The strings go into one block, so that the result is four
    /// allocations whatever the number of tokens.
    ///
    /// # Arguments
    ///
    /// * `views` - The tokens, as lindera-binding gives them.
    ///
    /// # Returns
    ///
    /// The result that owns the arrays.
    pub(crate) fn from_views(views: &[TokenView]) -> Self {
        // The bytes first: the block must have its final address before a
        // pointer into it is taken.
        let bytes = views
            .iter()
            .map(|view| {
                view.surface.len()
                    + view
                        .details
                        .iter()
                        .map(|detail| detail.len())
                        .sum::<usize>()
            })
            .sum();
        let mut arena = Vec::with_capacity(bytes);
        for view in views {
            arena.extend_from_slice(view.surface.as_bytes());
            for detail in &view.details {
                arena.extend_from_slice(detail.as_bytes());
            }
        }
        let arena = arena.into_boxed_slice();

        // The strings, in the order their bytes were written.
        let mut offset = 0;
        let mut lend = |len: usize| {
            // SAFETY: `offset + len` is at most the length of the block, as
            // the lengths are added here in the order they were written.
            let ptr = unsafe { arena.as_ptr().add(offset) };
            offset += len;
            LinderaStr { ptr, len }
        };
        let mut surfaces = Vec::with_capacity(views.len());
        let mut details = Vec::with_capacity(views.iter().map(|view| view.details.len()).sum());
        for view in views {
            surfaces.push(lend(view.surface.len()));
            for detail in &view.details {
                details.push(lend(detail.len()));
            }
        }
        let details = details.into_boxed_slice();

        let dependencies: Box<[LinderaTokenDependency]> = views
            .iter()
            .filter_map(|view| view.dependency.as_ref())
            .map(|dependency| LinderaTokenDependency {
                score: dependency.score,
                sentence: dependency.sentence,
                bunsetsu: dependency.bunsetsu,
                head: dependency.head.unwrap_or(LINDERA_NO_HEAD),
                role: role_of(dependency.role),
            })
            .collect();

        let mut first_detail = 0;
        let mut next_dependency = 0;
        let tokens: Box<[LinderaToken]> = views
            .iter()
            .zip(surfaces)
            .map(|(view, surface)| {
                // SAFETY: `first_detail` is at most the number of details,
                // as the numbers of details are added here token by token.
                let token_details = unsafe { details.as_ptr().add(first_detail) };
                first_detail += view.details.len();
                let dependency = if view.dependency.is_some() {
                    // SAFETY: there is one dependency for each token that
                    // has one, in the order of the tokens.
                    let ptr = unsafe { dependencies.as_ptr().add(next_dependency) };
                    next_dependency += 1;
                    ptr
                } else {
                    std::ptr::null()
                };
                LinderaToken {
                    surface,
                    byte_start: view.byte_start,
                    byte_end: view.byte_end,
                    position: view.position,
                    details: token_details,
                    details_len: view.details.len(),
                    dependency,
                    word_id: view.word_id,
                    flags: if view.is_unknown {
                        LINDERA_TOKEN_FLAG_UNKNOWN
                    } else {
                        0
                    },
                }
            })
            .collect();

        Self {
            arena,
            details,
            dependencies,
            tokens,
        }
    }

    /// What a caller reads the tokens of this result through.
    ///
    /// # Returns
    ///
    /// The array of the tokens, its length and the block of the strings.
    /// They are valid for as long as the result is.
    pub(crate) fn tokens(&self) -> LinderaTokens {
        if self.tokens.is_empty() {
            return LinderaTokens::EMPTY;
        }
        LinderaTokens {
            tokens: self.tokens.as_ptr(),
            len: self.tokens.len(),
            arena: LinderaStr {
                ptr: self.arena.as_ptr(),
                len: self.arena.len(),
            },
        }
    }

    /// The number of details and of dependencies the result holds, for the
    /// tests.
    #[cfg(test)]
    fn counts(&self) -> (usize, usize) {
        (self.details.len(), self.dependencies.len())
    }
}

/// Frees a result, and with it every array and string that was read from
/// it. Null does nothing.
///
/// # Safety
///
/// `result` is null or a result a function of this library gave, which was
/// not freed before. Nothing that was read from it is used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_result_free(result: *mut LinderaResult) {
    guard_or!((), {
        if !result.is_null() {
            // SAFETY: by the contract of this function, `result` came from
            // `Box::into_raw` and was not freed.
            drop(unsafe { Box::from_raw(result) });
        }
    })
}

/// The name of the role of a token in its bunsetsu, in lower case (`"head"`,
/// `"function"`, `"head_function"`, `"other"`), or `"unknown"` for a value
/// that is no role. The text ends with a NUL and is static.
#[unsafe(no_mangle)]
pub extern "C" fn lindera_bunsetsu_role_name(role: LinderaBunsetsuRole) -> *const c_char {
    guard_or!(std::ptr::null(), { role_name(role).as_ptr().cast() })
}

#[cfg(test)]
mod tests {
    use std::ffi::CStr;

    use lindera_binding::DependencyView;

    use super::*;

    /// Reads a string the library lent.
    fn text(string: LinderaStr) -> &'static str {
        // SAFETY: the strings of the tests are read while their result is
        // alive; the lifetime is only for the convenience of the tests.
        unsafe { std::str::from_utf8(std::slice::from_raw_parts(string.ptr, string.len)).unwrap() }
    }

    /// A token with the given surface and details.
    fn view(surface: &str, start: usize, position: usize, details: &[&str]) -> TokenView {
        TokenView {
            surface: surface.to_string(),
            byte_start: start,
            byte_end: start + surface.len(),
            position,
            word_id: 100 + position as u32,
            is_unknown: false,
            details: details.iter().map(|detail| detail.to_string()).collect(),
            dependency: None,
        }
    }

    #[test]
    fn a_result_gives_back_what_the_views_hold() {
        let mut views = vec![
            view("東京", 0, 0, &["名詞", "固有名詞", "トウキョウ"]),
            view("都", 6, 1, &["名詞", "接尾"]),
            view("", 9, 2, &[]),
            view("X", 9, 3, &["UNK"]),
        ];
        views[3].is_unknown = true;
        views[1].dependency = Some(DependencyView {
            sentence: 2,
            bunsetsu: 0,
            head: Some(1),
            role: BunsetsuRole::HeadAndFunction,
            score: 1.5,
        });
        views[3].dependency = Some(DependencyView {
            sentence: 2,
            bunsetsu: 1,
            head: None,
            role: BunsetsuRole::Other,
            score: 0.0,
        });

        let result = LinderaResult::from_views(&views);
        assert_eq!(result.counts(), (6, 2));
        let tokens = result.tokens();
        assert_eq!(tokens.len, 4);
        // SAFETY: the array has `len` tokens and lives as long as `result`.
        let array = unsafe { std::slice::from_raw_parts(tokens.tokens, tokens.len) };

        for (token, view) in array.iter().zip(&views) {
            assert_eq!(text(token.surface), view.surface);
            assert_eq!(token.byte_start, view.byte_start);
            assert_eq!(token.byte_end, view.byte_end);
            assert_eq!(token.position, view.position);
            assert_eq!(token.word_id, view.word_id);
            assert_eq!(
                token.flags & LINDERA_TOKEN_FLAG_UNKNOWN != 0,
                view.is_unknown
            );
            assert_eq!(token.details_len, view.details.len());
            // SAFETY: the array has `details_len` strings.
            let details = unsafe { std::slice::from_raw_parts(token.details, token.details_len) };
            let details: Vec<&str> = details.iter().map(|detail| text(*detail)).collect();
            assert_eq!(details, view.details);
            assert_eq!(token.dependency.is_null(), view.dependency.is_none());
        }
        assert_eq!(array[3].flags, LINDERA_TOKEN_FLAG_UNKNOWN);
        assert_eq!(array[0].flags, 0);

        // SAFETY: the two tokens have a dependency.
        let (first, second) = unsafe { (*array[1].dependency, *array[3].dependency) };
        assert_eq!(
            first,
            LinderaTokenDependency {
                score: 1.5,
                sentence: 2,
                bunsetsu: 0,
                head: 1,
                role: LINDERA_BUNSETSU_ROLE_HEAD_FUNCTION,
            }
        );
        assert_eq!(second.head, LINDERA_NO_HEAD);
        assert_eq!(second.role, LINDERA_BUNSETSU_ROLE_OTHER);

        // Every string is inside the one block, and the block is exactly
        // the bytes of the strings.
        let total: usize = views
            .iter()
            .map(|view| view.surface.len() + view.details.iter().map(String::len).sum::<usize>())
            .sum();
        assert_eq!(tokens.arena.len, total);
        let begin = tokens.arena.ptr as usize;
        let end = begin + tokens.arena.len;
        for token in array {
            let surface = token.surface.ptr as usize;
            assert!(begin <= surface && surface + token.surface.len <= end);
        }
        assert_eq!(
            text(tokens.arena),
            "東京名詞固有名詞トウキョウ都名詞接尾XUNK"
        );
    }

    #[test]
    fn a_result_of_no_token_is_empty() {
        let result = LinderaResult::from_views(&[]);
        let tokens = result.tokens();
        assert!(tokens.tokens.is_null());
        assert_eq!(tokens.len, 0);
        assert!(tokens.arena.ptr.is_null());
        assert_eq!(tokens.arena.len, 0);
    }

    #[test]
    fn the_roles_have_the_numbers_and_the_names_of_the_header() {
        let cases = [
            (BunsetsuRole::Head, 0, "head"),
            (BunsetsuRole::Function, 1, "function"),
            (BunsetsuRole::HeadAndFunction, 2, "head_function"),
            (BunsetsuRole::Other, 3, "other"),
        ];
        for (role, number, name) in cases {
            assert_eq!(role_of(role), number);
            // The name is the one lindera gives the role.
            assert_eq!(role.as_str(), name);
            // SAFETY: the function returns static text that ends with a NUL.
            let given = unsafe { CStr::from_ptr(lindera_bunsetsu_role_name(number)) };
            assert_eq!(given.to_str().unwrap(), name);
        }
        // SAFETY: as above.
        let unknown = unsafe { CStr::from_ptr(lindera_bunsetsu_role_name(4)) };
        assert_eq!(unknown.to_str().unwrap(), "unknown");
        assert_eq!(LINDERA_NO_HEAD, u32::MAX);
    }

    #[test]
    fn a_result_is_freed_through_its_pointer() {
        let result = Box::into_raw(Box::new(LinderaResult::from_views(&[view(
            "語",
            0,
            0,
            &["名詞"],
        )])));
        // SAFETY: `result` is a live result, freed once; null is allowed.
        unsafe {
            lindera_result_free(result);
            lindera_result_free(std::ptr::null_mut());
        }
    }

    #[test]
    fn a_result_can_cross_threads() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<LinderaResult>();
    }
}
