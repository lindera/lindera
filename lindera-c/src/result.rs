//! The result of a tokenization: arrays with a fixed layout, which a caller
//! reads without calling the library again, and the handle that owns them.

use std::ffi::c_char;

use lindera::token::BunsetsuRole;

use crate::part::{NbestPart, SurfacesPart, TokensPart};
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

/// The `byte_start` and the `byte_end` of a token whose offsets in bytes are
/// not known. Only `lindera_token_filter_apply_utf16` takes and gives such
/// tokens.
// The largest value, as cbindgen can write it: it leaves out `usize::MAX`.
#[allow(clippy::unnecessary_cast)]
pub const LINDERA_NO_OFFSET: usize = !(0 as usize);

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

/// A token.
///
/// The pointers of one the library gives are into the result it was read
/// from, and are valid until that result is freed. A program can also fill
/// one, or change a copy of one, for `lindera_token_filter_apply`, which
/// reads what it points to during the call alone.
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
    /// The number of positions the token spans: 1, or more for a token that a
    /// token filter made of several. Never 0.
    pub position_length: usize,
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
    /// The one block of bytes every string of the result points into. A
    /// caller that copies the strings can copy this block once and find each
    /// string by its distance from `arena.ptr`.
    ///
    /// The lists of one result (the texts of a batch, the tokenizations of
    /// an N-best result) all give this same block. In it the bytes of the
    /// tokens follow each other in the order of the lists, so those of one
    /// list are one run of bytes, which can be copied alone.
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

/// A token without its details: the surface form and where it is in the
/// text. Its string is valid until the result it was read from is freed.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LinderaSurface {
    /// The surface form.
    pub surface: LinderaStr,
    /// Where the token starts in the text that was tokenized, in bytes.
    pub byte_start: usize,
    /// Where the token ends in that text (exclusive), in bytes.
    pub byte_end: usize,
}

/// The surfaces of a text: what `lindera_tokenizer_tokenize_surfaces` fills.
/// The array belongs to the result the same call gave.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LinderaSurfaces {
    /// The surfaces, `len` of them, in the order of the text. Null when
    /// `len` is 0.
    pub surfaces: *const LinderaSurface,
    /// The number of surfaces.
    pub len: usize,
    /// The one block of bytes every string of the result points into. The
    /// lists of a batch all give this same block, in which the bytes of one
    /// list are one run, as for `LinderaTokens`.
    pub arena: LinderaStr,
}

impl LinderaSurfaces {
    /// The value of a result without tokens, and of a call that failed.
    pub(crate) const EMPTY: Self = Self {
        surfaces: std::ptr::null(),
        len: 0,
        arena: LinderaStr::NONE,
    };
}

/// One of the N-best tokenizations of a text: its tokens and its cost.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LinderaNbestResult {
    /// The tokens of this tokenization.
    pub tokens: LinderaTokens,
    /// Its cost: the lower, the better.
    pub cost: i64,
}

/// The N-best tokenizations of a text: what
/// `lindera_tokenizer_tokenize_nbest` fills. The array belongs to the result
/// the same call gave.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LinderaNbest {
    /// The tokenizations, `len` of them, the best first. Null when `len` is
    /// 0.
    pub results: *const LinderaNbestResult,
    /// The number of tokenizations.
    pub len: usize,
}

impl LinderaNbest {
    /// The value of a call that failed.
    pub(crate) const EMPTY: Self = Self {
        results: std::ptr::null(),
        len: 0,
    };
}

/// The tokens of several texts: what `lindera_tokenizer_tokenize_batch`
/// fills. The array belongs to the result the same call gave.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LinderaTokensBatch {
    /// The tokens of each text, `len` of them, in the order of the texts.
    /// Null when `len` is 0.
    pub texts: *const LinderaTokens,
    /// The number of texts.
    pub len: usize,
}

impl LinderaTokensBatch {
    /// The value of a call that failed.
    pub(crate) const EMPTY: Self = Self {
        texts: std::ptr::null(),
        len: 0,
    };
}

/// The surfaces of several texts: what
/// `lindera_tokenizer_tokenize_surfaces_batch` fills. The array belongs to
/// the result the same call gave.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LinderaSurfacesBatch {
    /// The surfaces of each text, `len` of them, in the order of the texts.
    /// Null when `len` is 0.
    pub texts: *const LinderaSurfaces,
    /// The number of texts.
    pub len: usize,
}

impl LinderaSurfacesBatch {
    /// The value of a call that failed.
    pub(crate) const EMPTY: Self = Self {
        texts: std::ptr::null(),
        len: 0,
    };
}

/// The N-best tokenizations of several texts: what
/// `lindera_tokenizer_tokenize_nbest_batch` fills. The array belongs to the
/// result the same call gave.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LinderaNbestBatch {
    /// The N-best tokenizations of each text, `len` of them, in the order of
    /// the texts. Null when `len` is 0.
    pub texts: *const LinderaNbest,
    /// The number of texts.
    pub len: usize,
}

impl LinderaNbestBatch {
    /// The value of a call that failed.
    pub(crate) const EMPTY: Self = Self {
        texts: std::ptr::null(),
        len: 0,
    };
}

/// Where a token is in its text, in code units of UTF-16.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinderaUtf16Range {
    /// Where the token starts.
    pub start: usize,
    /// Where the token ends (exclusive).
    pub end: usize,
}

/// Tokens with their offsets in UTF-16, which
/// `lindera_token_filter_apply_utf16` fills. The arrays belong to the result
/// the same call gave.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LinderaUtf16Tokens {
    /// The tokens.
    pub tokens: LinderaTokens,
    /// The offsets of each token in UTF-16, `tokens.len` of them. Null when
    /// `tokens.len` is 0.
    pub ranges: *const LinderaUtf16Range,
}

impl LinderaUtf16Tokens {
    /// The value of a call that failed.
    pub(crate) const EMPTY: Self = Self {
        tokens: LinderaTokens::EMPTY,
        ranges: std::ptr::null(),
    };
}

// The layout is part of the binary interface: a change here goes with a new
// LINDERA_ABI_VERSION. The C tests assert the same sizes.
#[cfg(target_pointer_width = "64")]
const _: () = {
    assert!(size_of::<LinderaStr>() == 16 && align_of::<LinderaStr>() == 8);
    assert!(size_of::<LinderaTokenDependency>() == 24 && align_of::<LinderaTokenDependency>() == 8);
    assert!(size_of::<LinderaToken>() == 80 && align_of::<LinderaToken>() == 8);
    assert!(size_of::<LinderaTokens>() == 32 && align_of::<LinderaTokens>() == 8);
    assert!(size_of::<LinderaSurface>() == 32 && align_of::<LinderaSurface>() == 8);
    assert!(size_of::<LinderaSurfaces>() == 32 && align_of::<LinderaSurfaces>() == 8);
    assert!(size_of::<LinderaNbestResult>() == 40 && align_of::<LinderaNbestResult>() == 8);
    assert!(size_of::<LinderaNbest>() == 16 && align_of::<LinderaNbest>() == 8);
    assert!(size_of::<LinderaTokensBatch>() == 16 && align_of::<LinderaTokensBatch>() == 8);
    assert!(size_of::<LinderaSurfacesBatch>() == 16 && align_of::<LinderaSurfacesBatch>() == 8);
    assert!(size_of::<LinderaNbestBatch>() == 16 && align_of::<LinderaNbestBatch>() == 8);
    assert!(size_of::<LinderaUtf16Range>() == 16 && align_of::<LinderaUtf16Range>() == 8);
    assert!(size_of::<LinderaUtf16Tokens>() == 40 && align_of::<LinderaUtf16Tokens>() == 8);
};

/// What owns the memory of one call that tokenizes (one text or a batch,
/// with details or surfaces alone, the best tokenization or the N best) or
/// that applies a token filter.
/// `lindera_result_free` frees it, and with it every array and string the
/// call gave.
///
/// Each field is one allocation, whatever the number of texts and of
/// tokens. The fields a call does not need are empty. The arrays point into
/// one another, which is why most fields are read by nothing but the tests.
///
/// The arrays are `Vec`s that are never changed once they are filled, and
/// not boxed slices: moving a `Box` asserts that it is the only pointer to
/// its allocation, which would end the validity of the pointers the other
/// arrays hold into it (Miri reports it). A `Vec` owns its buffer through a
/// raw pointer, so those pointers stay valid when the result is assembled
/// and moved.
#[derive(Default)]
pub struct LinderaResult {
    /// The bytes of every surface and detail. The strings point into it.
    #[cfg_attr(not(test), allow(dead_code))]
    arena: Vec<u8>,
    /// The details of all tokens, token after token. The tokens point into
    /// it.
    #[cfg_attr(not(test), allow(dead_code))]
    details: Vec<LinderaStr>,
    /// The dependencies of the tokens that have one. The tokens point into
    /// it.
    #[cfg_attr(not(test), allow(dead_code))]
    dependencies: Vec<LinderaTokenDependency>,
    /// The tokens of all lists, list after list. The lists point into it.
    #[cfg_attr(not(test), allow(dead_code))]
    tokens: Vec<LinderaToken>,
    /// The surfaces of all lists, list after list. The lists point into it.
    #[cfg_attr(not(test), allow(dead_code))]
    surfaces: Vec<LinderaSurface>,
    /// The lists of tokens: one for a text, one for each text of a batch.
    /// Empty for an N-best result, whose lists are in `nbest_results`.
    token_lists: Vec<LinderaTokens>,
    /// The lists of surfaces: one for a text, one for each text of a batch.
    surface_lists: Vec<LinderaSurfaces>,
    /// The N-best tokenizations of all texts, text after text.
    nbest_results: Vec<LinderaNbestResult>,
    /// The N-best tokenizations of each text of a batch, which point into
    /// `nbest_results`.
    nbest_lists: Vec<LinderaNbest>,
    /// The offsets of the tokens in UTF-16, for a filter that was applied to
    /// tokens with such offsets.
    utf16_ranges: Vec<LinderaUtf16Range>,
}

// SAFETY: the pointers inside a result point into the buffers the same result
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
pub(crate) fn role_of(role: BunsetsuRole) -> LinderaBunsetsuRole {
    match role {
        BunsetsuRole::Head => LINDERA_BUNSETSU_ROLE_HEAD,
        BunsetsuRole::Function => LINDERA_BUNSETSU_ROLE_FUNCTION,
        BunsetsuRole::HeadAndFunction => LINDERA_BUNSETSU_ROLE_HEAD_FUNCTION,
        BunsetsuRole::Other => LINDERA_BUNSETSU_ROLE_OTHER,
    }
}

/// The role a constant stands for.
///
/// # Arguments
///
/// * `role` - One of the `LINDERA_BUNSETSU_ROLE_*` constants.
///
/// # Returns
///
/// The role, or `None` for a value that is no role.
pub(crate) fn role_from(role: LinderaBunsetsuRole) -> Option<BunsetsuRole> {
    match role {
        LINDERA_BUNSETSU_ROLE_HEAD => Some(BunsetsuRole::Head),
        LINDERA_BUNSETSU_ROLE_FUNCTION => Some(BunsetsuRole::Function),
        LINDERA_BUNSETSU_ROLE_HEAD_FUNCTION => Some(BunsetsuRole::HeadAndFunction),
        LINDERA_BUNSETSU_ROLE_OTHER => Some(BunsetsuRole::Other),
        _ => None,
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

/// The block of the strings of a result, as a caller sees it.
///
/// # Arguments
///
/// * `arena` - The bytes of every string of the result.
///
/// # Returns
///
/// The pointer and the length of the block, or no string for an empty one.
fn lend_arena(arena: &[u8]) -> LinderaStr {
    if arena.is_empty() {
        LinderaStr::NONE
    } else {
        LinderaStr {
            ptr: arena.as_ptr(),
            len: arena.len(),
        }
    }
}

/// A pointer to a run of the elements of an array, as the lists of a result
/// give it.
///
/// # Arguments
///
/// * `array` - The array.
/// * `first` - The index of the first element of the run.
/// * `len` - The number of elements of the run.
///
/// # Returns
///
/// The pointer to the first element, or null for an empty run.
fn run<T>(array: &[T], first: usize, len: usize) -> *const T {
    if len == 0 {
        std::ptr::null()
    } else {
        array[first..first + len].as_ptr()
    }
}

impl LinderaResult {
    /// Joins the parts of the texts into one result: the strings of all
    /// parts into one block, the tokens of all lists into one array, and one
    /// list of `token_lists` for each list of the parts, in order.
    ///
    /// The parts were packed on the threads that tokenized the texts; this
    /// runs on the thread that called the library. The block is complete
    /// before a pointer into it is taken, and so is each array before a
    /// pointer into it is taken: the pointers stay valid when the arrays
    /// move into the result.
    ///
    /// # Arguments
    ///
    /// * `parts` - The parts, in the order of the texts.
    ///
    /// # Returns
    ///
    /// The result. Its strings are the bytes of the parts, one after the
    /// other, so the bytes of each list are one run of the block.
    pub(crate) fn from_token_parts(mut parts: Vec<TokensPart>) -> Self {
        // The bytes first. One part (a call for one text) gives its own;
        // nothing below reads the bytes of the parts.
        let arena = if parts.len() == 1 {
            std::mem::take(&mut parts[0].bytes)
        } else {
            let mut arena = Vec::with_capacity(parts.iter().map(|part| part.bytes.len()).sum());
            for part in &parts {
                arena.extend_from_slice(&part.bytes);
            }
            arena
        };
        let dependencies: Vec<LinderaTokenDependency> = parts
            .iter()
            .flat_map(|part| part.dependencies.iter().copied())
            .collect();

        // The strings, in the order their bytes were written: the surface of
        // a token, then its details. The block is complete.
        let mut offset = 0;
        let mut lend = |len: usize| {
            let string = &arena[offset..offset + len];
            offset += len;
            LinderaStr {
                ptr: string.as_ptr(),
                len,
            }
        };
        let token_count = parts.iter().map(|part| part.tokens.len()).sum();
        let mut surfaces = Vec::with_capacity(token_count);
        let mut details = Vec::with_capacity(parts.iter().map(|part| part.detail_lens.len()).sum());
        for part in &parts {
            let mut detail_lens = part.detail_lens.iter();
            for token in &part.tokens {
                surfaces.push(lend(token.surface_len));
                for len in detail_lens.by_ref().take(token.details_len) {
                    details.push(lend(*len));
                }
            }
        }
        debug_assert_eq!(offset, arena.len());

        // The tokens. The details of the tokens are in the order of the
        // tokens, and so are the dependencies of the tokens that have one,
        // across the parts.
        let mut first_detail = 0;
        let mut next_dependency = 0;
        let mut tokens = Vec::with_capacity(token_count);
        for (token, surface) in parts
            .iter()
            .flat_map(|part| part.tokens.iter())
            .zip(surfaces)
        {
            let token_details = details[first_detail..first_detail + token.details_len].as_ptr();
            first_detail += token.details_len;
            let dependency = if token.has_dependency {
                let dependency: *const LinderaTokenDependency = &dependencies[next_dependency];
                next_dependency += 1;
                dependency
            } else {
                std::ptr::null()
            };
            tokens.push(LinderaToken {
                surface,
                byte_start: token.byte_start,
                byte_end: token.byte_end,
                position: token.position,
                position_length: token.position_length,
                details: token_details,
                details_len: token.details_len,
                dependency,
                word_id: token.word_id,
                flags: token.flags,
            });
        }
        debug_assert_eq!(next_dependency, dependencies.len());

        let strings = lend_arena(&arena);
        let mut first = 0;
        let token_lists = parts
            .iter()
            .flat_map(|part| part.list_lens.iter())
            .map(|&len| {
                let list = LinderaTokens {
                    tokens: run(&tokens, first, len),
                    len,
                    arena: strings,
                };
                first += len;
                list
            })
            .collect();

        Self {
            arena,
            details,
            dependencies,
            tokens,
            token_lists,
            ..Self::default()
        }
    }

    /// Joins the N-best tokenizations of the texts into one result, as
    /// [`Self::from_token_parts`] joins lists of tokens.
    ///
    /// # Arguments
    ///
    /// * `parts` - The tokenizations of each text, in the order of the
    ///   texts.
    ///
    /// # Returns
    ///
    /// The result, which [`Self::nbest_batch`] reads, with one list for each
    /// text.
    pub(crate) fn from_nbest_parts(parts: Vec<NbestPart>) -> Self {
        let mut counts = Vec::with_capacity(parts.len());
        let mut costs = Vec::with_capacity(parts.iter().map(|part| part.costs.len()).sum());
        let mut token_parts = Vec::with_capacity(parts.len());
        for part in parts {
            debug_assert_eq!(part.costs.len(), part.tokens.list_lens.len());
            counts.push(part.costs.len());
            costs.extend(part.costs);
            token_parts.push(part.tokens);
        }
        let mut result = Self::from_token_parts(token_parts);

        // The lists of the tokenizations move into the array of the N-best
        // results, each with its cost.
        let nbest_results: Vec<LinderaNbestResult> = std::mem::take(&mut result.token_lists)
            .into_iter()
            .zip(costs)
            .map(|(tokens, cost)| LinderaNbestResult { tokens, cost })
            .collect();
        let mut first = 0;
        result.nbest_lists = counts
            .into_iter()
            .map(|len| {
                let list = LinderaNbest {
                    results: run(&nbest_results, first, len),
                    len,
                };
                first += len;
                list
            })
            .collect();
        result.nbest_results = nbest_results;
        result
    }

    /// Joins the surfaces of the texts into one result: their strings into
    /// one block, and one list of `surface_lists` for each part.
    ///
    /// # Arguments
    ///
    /// * `parts` - The surfaces of each text, in the order of the texts.
    ///
    /// # Returns
    ///
    /// The result, which [`Self::surfaces_batch`] reads.
    pub(crate) fn from_surface_parts(mut parts: Vec<SurfacesPart>) -> Self {
        let arena = if parts.len() == 1 {
            std::mem::take(&mut parts[0].bytes)
        } else {
            let mut arena = Vec::with_capacity(parts.iter().map(|part| part.bytes.len()).sum());
            for part in &parts {
                arena.extend_from_slice(&part.bytes);
            }
            arena
        };

        let mut offset = 0;
        let mut surfaces = Vec::with_capacity(parts.iter().map(|part| part.surfaces.len()).sum());
        for surface in parts.iter().flat_map(|part| part.surfaces.iter()) {
            let string = &arena[offset..offset + surface.len];
            offset += surface.len;
            surfaces.push(LinderaSurface {
                surface: LinderaStr {
                    ptr: string.as_ptr(),
                    len: string.len(),
                },
                byte_start: surface.byte_start,
                byte_end: surface.byte_end,
            });
        }
        debug_assert_eq!(offset, arena.len());

        let strings = lend_arena(&arena);
        let mut first = 0;
        let surface_lists = parts
            .iter()
            .map(|part| {
                let len = part.surfaces.len();
                let list = LinderaSurfaces {
                    surfaces: run(&surfaces, first, len),
                    len,
                    arena: strings,
                };
                first += len;
                list
            })
            .collect();

        Self {
            arena,
            surfaces,
            surface_lists,
            ..Self::default()
        }
    }

    /// What a caller reads the tokens of a text through.
    ///
    /// # Returns
    ///
    /// The array of the tokens, its length and the block of the strings.
    /// They are valid for as long as the result is.
    pub(crate) fn tokens(&self) -> LinderaTokens {
        self.token_lists
            .first()
            .copied()
            .unwrap_or(LinderaTokens::EMPTY)
    }

    /// Adds the offsets of the tokens in UTF-16, which
    /// [`Self::utf16_tokens`] gives.
    ///
    /// # Arguments
    ///
    /// * `ranges` - The offsets, one pair for each token of the one list.
    ///
    /// # Returns
    ///
    /// The result with them.
    pub(crate) fn with_utf16_ranges(mut self, ranges: Vec<LinderaUtf16Range>) -> Self {
        debug_assert_eq!(ranges.len(), self.tokens.len());
        self.utf16_ranges = ranges;
        self
    }

    /// What a caller reads the tokens and their offsets in UTF-16 through.
    ///
    /// # Returns
    ///
    /// The array of the tokens, its length, and the array of the offsets.
    pub(crate) fn utf16_tokens(&self) -> LinderaUtf16Tokens {
        LinderaUtf16Tokens {
            tokens: self.tokens(),
            ranges: run(&self.utf16_ranges, 0, self.utf16_ranges.len()),
        }
    }

    /// What a caller reads the tokens of the texts of a batch through.
    ///
    /// # Returns
    ///
    /// The array of the lists of tokens, one for each text, and its length.
    pub(crate) fn tokens_batch(&self) -> LinderaTokensBatch {
        LinderaTokensBatch {
            texts: run(&self.token_lists, 0, self.token_lists.len()),
            len: self.token_lists.len(),
        }
    }

    /// What a caller reads the N-best tokenizations of a text through.
    ///
    /// # Returns
    ///
    /// The array of the tokenizations and its length.
    pub(crate) fn nbest(&self) -> LinderaNbest {
        self.nbest_lists
            .first()
            .copied()
            .unwrap_or(LinderaNbest::EMPTY)
    }

    /// What a caller reads the N-best tokenizations of the texts of a batch
    /// through.
    ///
    /// # Returns
    ///
    /// The array of the N-best tokenizations of each text, and its length.
    pub(crate) fn nbest_batch(&self) -> LinderaNbestBatch {
        LinderaNbestBatch {
            texts: run(&self.nbest_lists, 0, self.nbest_lists.len()),
            len: self.nbest_lists.len(),
        }
    }

    /// What a caller reads the surfaces of a text through.
    ///
    /// # Returns
    ///
    /// The array of the surfaces, its length and the block of the strings.
    pub(crate) fn surfaces(&self) -> LinderaSurfaces {
        self.surface_lists
            .first()
            .copied()
            .unwrap_or(LinderaSurfaces::EMPTY)
    }

    /// What a caller reads the surfaces of the texts of a batch through.
    ///
    /// # Returns
    ///
    /// The array of the lists of surfaces, one for each text, and its
    /// length.
    pub(crate) fn surfaces_batch(&self) -> LinderaSurfacesBatch {
        LinderaSurfacesBatch {
            texts: run(&self.surface_lists, 0, self.surface_lists.len()),
            len: self.surface_lists.len(),
        }
    }

    /// The numbers of elements the arrays of the result hold, for the
    /// tests: the bytes, the details, the dependencies, the tokens, the
    /// surfaces and the N-best results.
    #[cfg(test)]
    fn counts(&self) -> [usize; 6] {
        [
            self.arena.len(),
            self.details.len(),
            self.dependencies.len(),
            self.tokens.len(),
            self.surfaces.len(),
            self.nbest_results.len(),
        ]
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

    use lindera_binding::token::SurfaceView;
    use lindera_binding::tokenizer::NbestViews;
    use lindera_binding::{DependencyView, TokenView};

    use super::*;
    use crate::part::NewToken;

    /// Reads a string the library lent.
    fn text(string: LinderaStr) -> &'static str {
        // SAFETY: the strings of the tests are read while their result is
        // alive; the lifetime is only for the convenience of the tests.
        unsafe { std::str::from_utf8(std::slice::from_raw_parts(string.ptr, string.len)).unwrap() }
    }

    /// A token with the given surface and details.
    fn view(surface: &str, start: usize, position: usize, details: &[&str]) -> TokenView {
        let mut view = TokenView::from_strings(surface, details.iter().copied());
        view.byte_start = start;
        view.byte_end = start + surface.len();
        view.position = position;
        // A value of its own for each token, which a filter would write.
        view.position_length = position + 1;
        view.word_id = 100 + position as u32;
        view
    }

    /// Adds the tokens of views to a part, as one list.
    fn push_views(part: &mut TokensPart, views: &[TokenView]) {
        for view in views {
            let token = NewToken {
                byte_start: view.byte_start,
                byte_end: view.byte_end,
                position: view.position,
                position_length: view.position_length,
                word_id: view.word_id,
                unknown: view.is_unknown,
                dependency: view
                    .dependency
                    .as_ref()
                    .map(|dependency| LinderaTokenDependency {
                        score: dependency.score,
                        sentence: dependency.sentence,
                        bunsetsu: dependency.bunsetsu,
                        head: dependency.head.unwrap_or(LINDERA_NO_HEAD),
                        role: role_of(dependency.role),
                    }),
            };
            part.push_token(view.surface(), token, view.details());
        }
    }

    /// The part of a text with the tokens of the views.
    fn part(views: &[TokenView]) -> TokensPart {
        let mut part = TokensPart::default();
        push_views(&mut part, views);
        part.end_list();
        part
    }

    /// The part of the N-best tokenizations of a text.
    fn nbest_part(results: &NbestViews) -> NbestPart {
        let mut part = NbestPart::default();
        for (views, cost) in results {
            push_views(&mut part.tokens, views);
            part.end_result(*cost);
        }
        part
    }

    /// The part of the surfaces of a text.
    fn surfaces_part(views: &[SurfaceView]) -> SurfacesPart {
        let mut part = SurfacesPart::default();
        for view in views {
            part.push_surface(&view.surface, view.byte_start, view.byte_end);
        }
        part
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

        let result = LinderaResult::from_token_parts(vec![part(&views)]);
        // The details, the dependencies, the tokens; no surface and no
        // N-best result.
        assert_eq!(result.counts()[1..], [6, 2, 4, 0, 0]);
        let tokens = result.tokens();
        assert_eq!(tokens.len, 4);
        // SAFETY: the array has `len` tokens and lives as long as `result`.
        let array = unsafe { std::slice::from_raw_parts(tokens.tokens, tokens.len) };

        for (token, view) in array.iter().zip(&views) {
            assert_eq!(text(token.surface), view.surface());
            assert_eq!(token.byte_start, view.byte_start);
            assert_eq!(token.byte_end, view.byte_end);
            assert_eq!(token.position, view.position);
            assert_eq!(token.position_length, view.position_length);
            assert_eq!(token.word_id, view.word_id);
            assert_eq!(
                token.flags & LINDERA_TOKEN_FLAG_UNKNOWN != 0,
                view.is_unknown
            );
            assert_eq!(token.details_len, view.details_len());
            // SAFETY: the array has `details_len` strings.
            let details = unsafe { std::slice::from_raw_parts(token.details, token.details_len) };
            let details: Vec<&str> = details.iter().map(|detail| text(*detail)).collect();
            assert_eq!(details, view.details().collect::<Vec<_>>());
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
            .map(|view| view.surface().len() + view.details().map(str::len).sum::<usize>())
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
        let result = LinderaResult::from_token_parts(vec![part(&[])]);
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
        let result = Box::into_raw(Box::new(LinderaResult::from_token_parts(vec![part(&[
            view("語", 0, 0, &["名詞"]),
        ])])));
        // SAFETY: `result` is a live result, freed once; null is allowed.
        unsafe {
            lindera_result_free(result);
            lindera_result_free(std::ptr::null_mut());
        }
    }

    /// The surfaces of a list of tokens.
    fn surfaces_of(tokens: LinderaTokens) -> Vec<&'static str> {
        if tokens.len == 0 {
            assert!(tokens.tokens.is_null());
            return Vec::new();
        }
        // SAFETY: the list has `len` tokens, and the result of the test is
        // alive while they are read.
        unsafe { std::slice::from_raw_parts(tokens.tokens, tokens.len) }
            .iter()
            .map(|token| text(token.surface))
            .collect()
    }

    #[test]
    fn a_batch_has_one_list_for_each_text() {
        let texts = [
            vec![view("東京", 0, 0, &["名詞"]), view("都", 6, 1, &["接尾"])],
            Vec::new(),
            vec![view("京都", 0, 0, &["名詞", "固有名詞"])],
        ];
        let result = LinderaResult::from_token_parts(texts.iter().map(|text| part(text)).collect());
        // The bytes, the details, the dependencies, the tokens.
        assert_eq!(result.counts(), [45, 4, 0, 3, 0, 0]);
        let batch = result.tokens_batch();
        assert_eq!(batch.len, 3);
        // SAFETY: the array has `len` lists and lives as long as `result`.
        let lists = unsafe { std::slice::from_raw_parts(batch.texts, batch.len) };
        assert_eq!(surfaces_of(lists[0]), ["東京", "都"]);
        assert_eq!(surfaces_of(lists[1]), [""; 0]);
        assert_eq!(surfaces_of(lists[2]), ["京都"]);

        // The tokens of the third text start after those of the first, in
        // the one array, and every list gives the one block of the strings.
        // SAFETY: both pointers are into the array of the tokens.
        assert_eq!(unsafe { lists[2].tokens.offset_from(lists[0].tokens) }, 2);
        for list in lists {
            assert_eq!(list.arena.ptr, lists[0].arena.ptr);
            assert_eq!(list.arena.len, 45);
        }
        // The bytes of a list are one run of the block, and the runs follow
        // each other in the order of the lists: the first list starts the
        // block, and the third starts where the first ends (the second has
        // no token).
        // SAFETY: the first list has two tokens and the third one, and the
        // last token of the first has details.
        unsafe {
            let first = std::slice::from_raw_parts(lists[0].tokens, lists[0].len);
            let third = &*lists[2].tokens;
            assert_eq!(first[0].surface.ptr, lists[0].arena.ptr);
            let last = *first[1].details.add(first[1].details_len - 1);
            assert!(last.len > 0);
            assert_eq!(last.ptr.add(last.len), third.surface.ptr);
        }
        // SAFETY: the third list has one token, with two details.
        let details = unsafe {
            let token = &*lists[2].tokens;
            std::slice::from_raw_parts(token.details, token.details_len)
        };
        assert_eq!(text(details[0]), "名詞");
        assert_eq!(text(details[1]), "固有名詞");

        // The first list is what a call for one text reads.
        assert_eq!(surfaces_of(result.tokens()), ["東京", "都"]);
    }

    #[test]
    fn a_batch_of_no_text_is_empty() {
        let result = LinderaResult::from_token_parts(Vec::new());
        let batch = result.tokens_batch();
        assert!(batch.texts.is_null());
        assert_eq!(batch.len, 0);
        assert_eq!(result.tokens().len, 0);
    }

    #[test]
    fn the_nbest_results_have_their_tokens_and_their_costs() {
        let results: NbestViews = vec![
            (vec![view("東京都", 0, 0, &["名詞"])], 100),
            (
                vec![view("東京", 0, 0, &["名詞"]), view("都", 6, 1, &["接尾"])],
                -250,
            ),
        ];
        let result = LinderaResult::from_nbest_parts(vec![nbest_part(&results)]);
        // Three tokens, and two N-best results.
        assert_eq!(result.counts()[3..], [3, 0, 2]);
        let nbest = result.nbest();
        assert_eq!(nbest.len, 2);
        // SAFETY: the array has `len` results and lives as long as `result`.
        let array = unsafe { std::slice::from_raw_parts(nbest.results, nbest.len) };
        assert_eq!(surfaces_of(array[0].tokens), ["東京都"]);
        assert_eq!(array[0].cost, 100);
        assert_eq!(surfaces_of(array[1].tokens), ["東京", "都"]);
        assert_eq!(array[1].cost, -250);

        // The lists of an N-best result are read through it alone.
        assert_eq!(result.tokens().len, 0);
        assert_eq!(result.tokens_batch().len, 0);

        let none = LinderaResult::from_nbest_parts(vec![nbest_part(&Vec::new())]);
        assert!(none.nbest().results.is_null());
        assert_eq!(none.nbest().len, 0);
    }

    #[test]
    fn an_nbest_batch_has_the_results_of_each_text() {
        let texts: Vec<NbestViews> = vec![
            vec![
                (vec![view("東京都", 0, 0, &[])], 1),
                (vec![view("東京", 0, 0, &[]), view("都", 6, 1, &[])], 2),
            ],
            Vec::new(),
            vec![(vec![view("京都", 0, 0, &[])], 3)],
        ];
        let result = LinderaResult::from_nbest_parts(texts.iter().map(nbest_part).collect());
        assert_eq!(result.counts()[3..], [4, 0, 3]);
        let batch = result.nbest_batch();
        assert_eq!(batch.len, 3);
        // SAFETY: the array has `len` lists and lives as long as `result`.
        let lists = unsafe { std::slice::from_raw_parts(batch.texts, batch.len) };
        assert_eq!(
            lists.iter().map(|list| list.len).collect::<Vec<_>>(),
            [2, 0, 1]
        );
        assert!(lists[1].results.is_null());
        // SAFETY: the lists have the numbers of results checked above.
        let (first, third) = unsafe {
            (
                std::slice::from_raw_parts(lists[0].results, 2),
                std::slice::from_raw_parts(lists[2].results, 1),
            )
        };
        assert_eq!(surfaces_of(first[0].tokens), ["東京都"]);
        assert_eq!(surfaces_of(first[1].tokens), ["東京", "都"]);
        assert_eq!(surfaces_of(third[0].tokens), ["京都"]);
        assert_eq!((first[0].cost, first[1].cost, third[0].cost), (1, 2, 3));

        // The first list is what a call for one text reads.
        assert_eq!(result.nbest().len, 2);
    }

    #[test]
    fn surfaces_have_their_strings_and_their_positions() {
        /// A surface at a position.
        fn surface(text: &str, start: usize) -> SurfaceView {
            SurfaceView {
                surface: text.to_string(),
                byte_start: start,
                byte_end: start + text.len(),
            }
        }
        let texts = [
            vec![surface("東京", 0), surface("都", 6)],
            Vec::new(),
            vec![surface("京都", 3)],
        ];
        let result = LinderaResult::from_surface_parts(
            texts.iter().map(|text| surfaces_part(text)).collect(),
        );
        // The bytes and the surfaces; no token.
        assert_eq!(result.counts(), [15, 0, 0, 0, 3, 0]);
        let batch = result.surfaces_batch();
        assert_eq!(batch.len, 3);
        // SAFETY: the array has `len` lists and lives as long as `result`.
        let lists = unsafe { std::slice::from_raw_parts(batch.texts, batch.len) };
        assert_eq!(
            lists.iter().map(|list| list.len).collect::<Vec<_>>(),
            [2, 0, 1]
        );
        assert!(lists[1].surfaces.is_null());
        // SAFETY: the lists have the numbers of surfaces checked above.
        let (first, third) = unsafe {
            (
                std::slice::from_raw_parts(lists[0].surfaces, 2),
                std::slice::from_raw_parts(lists[2].surfaces, 1),
            )
        };
        assert_eq!(text(first[0].surface), "東京");
        assert_eq!((first[0].byte_start, first[0].byte_end), (0, 6));
        assert_eq!(text(first[1].surface), "都");
        assert_eq!((first[1].byte_start, first[1].byte_end), (6, 9));
        assert_eq!(text(third[0].surface), "京都");
        assert_eq!((third[0].byte_start, third[0].byte_end), (3, 9));
        assert_eq!(text(lists[0].arena), "東京都京都");

        // One text: the first list.
        let one = LinderaResult::from_surface_parts(vec![surfaces_part(&texts[0])]);
        let surfaces = one.surfaces();
        assert_eq!(surfaces.len, 2);
        assert_eq!(text(surfaces.arena), "東京都");
        let none = LinderaResult::from_surface_parts(vec![surfaces_part(&[])]);
        assert!(none.surfaces().surfaces.is_null());
        assert_eq!(none.surfaces().len, 0);
        assert!(none.surfaces().arena.ptr.is_null());
    }

    /// A dependency with a number to tell it from the others.
    fn dependency(bunsetsu: u32) -> DependencyView {
        DependencyView {
            sentence: 0,
            bunsetsu,
            head: Some(bunsetsu + 1),
            role: BunsetsuRole::Head,
            score: f64::from(bunsetsu),
        }
    }

    /// The bunsetsu of the dependency of each token of a list, or `None`.
    fn bunsetsu_of(tokens: LinderaTokens) -> Vec<Option<u32>> {
        if tokens.len == 0 {
            return Vec::new();
        }
        // SAFETY: the list has `len` tokens, and the result is alive.
        unsafe { std::slice::from_raw_parts(tokens.tokens, tokens.len) }
            .iter()
            // SAFETY: a dependency that is not null is in the result.
            .map(|token| unsafe { token.dependency.as_ref() }.map(|d| d.bunsetsu))
            .collect()
    }

    #[test]
    fn the_dependencies_of_the_parts_follow_each_other() {
        // The dependencies of a part are counted on from those of the parts
        // before it: A has one of two, B none, C two.
        let mut a = vec![view("東京", 0, 0, &[]), view("都", 6, 1, &[])];
        a[1].dependency = Some(dependency(1));
        let b = vec![view("に", 0, 0, &[])];
        let mut c = vec![view("住む", 0, 0, &[]), view("人", 6, 1, &[])];
        c[0].dependency = Some(dependency(2));
        c[1].dependency = Some(dependency(3));
        let result = LinderaResult::from_token_parts(vec![part(&a), part(&b), part(&c)]);
        assert_eq!(result.counts()[2], 3);
        let batch = result.tokens_batch();
        // SAFETY: the array has `len` lists and lives as long as `result`.
        let lists = unsafe { std::slice::from_raw_parts(batch.texts, batch.len) };
        assert_eq!(bunsetsu_of(lists[0]), [None, Some(1)]);
        assert_eq!(bunsetsu_of(lists[1]), [None]);
        assert_eq!(bunsetsu_of(lists[2]), [Some(2), Some(3)]);

        // Every dependency is in the array of the result.
        let range = result.dependencies.as_ptr_range();
        for list in lists {
            // SAFETY: the list has `len` tokens.
            for token in unsafe { std::slice::from_raw_parts(list.tokens, list.len) } {
                if !token.dependency.is_null() {
                    assert!(range.contains(&token.dependency));
                }
            }
        }
    }

    #[test]
    fn parts_without_strings_make_empty_lists() {
        // A part with no token, and one whose tokens have empty strings and
        // no details: lists, with no byte in the block.
        let result = LinderaResult::from_token_parts(vec![
            part(&[]),
            part(&[view("", 0, 0, &[]), view("", 0, 1, &[""])]),
        ]);
        assert_eq!(result.counts(), [0, 1, 0, 2, 0, 0]);
        let batch = result.tokens_batch();
        assert_eq!(batch.len, 2);
        // SAFETY: the array has `len` lists and lives as long as `result`.
        let lists = unsafe { std::slice::from_raw_parts(batch.texts, batch.len) };
        assert!(lists[0].tokens.is_null());
        assert_eq!(lists[0].len, 0);
        assert_eq!(surfaces_of(lists[1]), ["", ""]);
        assert!(lists[1].arena.ptr.is_null());
        assert_eq!(lists[1].arena.len, 0);
        // SAFETY: the second token has one detail.
        let detail = unsafe { *(*lists[1].tokens.add(1)).details };
        assert_eq!(detail.len, 0);

        // No part: no list.
        let none = LinderaResult::from_surface_parts(Vec::new());
        assert!(none.surfaces_batch().texts.is_null());
        assert_eq!(none.surfaces_batch().len, 0);
    }

    #[test]
    fn nbest_parts_keep_their_texts_apart() {
        // A text with no tokenization (n = 0) between one with an empty
        // tokenization (the empty text) and one with two.
        let texts: Vec<NbestViews> = vec![
            vec![(Vec::new(), 0)],
            Vec::new(),
            vec![
                (vec![view("東京都", 0, 0, &["名詞"])], 7),
                (
                    vec![view("東京", 0, 0, &["名詞"]), view("都", 6, 1, &[])],
                    9,
                ),
            ],
        ];
        let result = LinderaResult::from_nbest_parts(texts.iter().map(nbest_part).collect());
        let batch = result.nbest_batch();
        // SAFETY: the array has `len` lists and lives as long as `result`.
        let lists = unsafe { std::slice::from_raw_parts(batch.texts, batch.len) };
        assert_eq!(
            lists.iter().map(|list| list.len).collect::<Vec<_>>(),
            [1, 0, 2]
        );
        assert!(lists[1].results.is_null());
        // SAFETY: the lists have the numbers of results checked above.
        let (first, third) = unsafe {
            (
                std::slice::from_raw_parts(lists[0].results, 1),
                std::slice::from_raw_parts(lists[2].results, 2),
            )
        };
        assert_eq!(first[0].tokens.len, 0);
        assert_eq!(first[0].cost, 0);
        assert_eq!(surfaces_of(third[0].tokens), ["東京都"]);
        assert_eq!(surfaces_of(third[1].tokens), ["東京", "都"]);
        assert_eq!((third[0].cost, third[1].cost), (7, 9));
        assert_eq!(text(third[0].tokens.arena), "東京都名詞東京名詞都");
    }

    #[test]
    fn a_result_can_cross_threads() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<LinderaResult>();
    }
}
