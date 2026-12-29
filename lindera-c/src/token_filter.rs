//! The token filters as objects of their own, and the tokens a caller passes
//! to them.

use lindera_binding::{
    CoreError, CoreResult, CoreTokenFilter, DependencyView, NO_OFFSET, TokenView, Utf16Range,
};

use crate::dictionary::LinderaDictionary;
use crate::error::{LinderaError, LinderaStatus};
use crate::part::TokensPart;
use crate::result::{
    LINDERA_NO_HEAD, LINDERA_NO_OFFSET, LINDERA_TOKEN_FLAG_UNKNOWN, LinderaResult, LinderaToken,
    LinderaTokenDependency, LinderaTokens, LinderaUtf16Range, LinderaUtf16Tokens, role_from,
};
use crate::string::{slice_arg, strs_arg, text_arg};
use crate::tokenizer::{filter_args, store_result};

// The two stand for the same: the offsets go through as they are.
const _: () = assert!(LINDERA_NO_OFFSET == NO_OFFSET);

/// A token filter on its own. `lindera_token_filter_new` makes one and
/// `lindera_token_filter_free` frees it.
///
/// A filter does not change after it is made: several threads may apply one
/// filter at the same time, and one filter can be appended to several
/// builders (`lindera_tokenizer_builder_append_token_filter_instance`).
pub struct LinderaTokenFilter {
    /// The filter of lindera-binding.
    inner: CoreTokenFilter,
}

impl LinderaTokenFilter {
    /// The filter of lindera-binding this handle holds.
    pub(crate) fn inner(&self) -> &CoreTokenFilter {
        &self.inner
    }
}

/// Borrows the token filter behind a pointer.
///
/// # Arguments
///
/// * `filter` - The pointer a caller passed.
///
/// # Returns
///
/// The filter, or an invalid-argument error for null.
///
/// # Safety
///
/// `filter` is null or a token filter that was not freed.
pub(crate) unsafe fn token_filter_ref<'a>(
    filter: *const LinderaTokenFilter,
) -> CoreResult<&'a LinderaTokenFilter> {
    // SAFETY: by the contract of this function.
    unsafe { filter.as_ref() }.ok_or_else(|| CoreError::invalid_argument("filter is null"))
}

/// Reads the dependency of a token a caller passed.
///
/// # Arguments
///
/// * `index` - The index of the token, for the message of an error.
/// * `dependency` - The dependency.
///
/// # Returns
///
/// The dependency, or an invalid-argument error when its role is none of the
/// `LINDERA_BUNSETSU_ROLE_*` constants.
fn dependency_view(
    index: usize,
    dependency: &LinderaTokenDependency,
) -> CoreResult<DependencyView> {
    let role = role_from(dependency.role).ok_or_else(|| {
        CoreError::invalid_argument(format!(
            "tokens[{index}].dependency->role is not a role: {}",
            dependency.role
        ))
    })?;
    Ok(DependencyView {
        sentence: dependency.sentence,
        bunsetsu: dependency.bunsetsu,
        head: (dependency.head != LINDERA_NO_HEAD).then_some(dependency.head),
        role,
        score: dependency.score,
    })
}

/// Reads the tokens a caller passed, which are copied.
///
/// # Arguments
///
/// * `tokens` - The first of `len` tokens. Null is no token when `len` is 0.
/// * `len` - The number of tokens.
///
/// # Returns
///
/// The tokens, or an invalid-argument error, with the index of the token in
/// the message, when the array or a string is not valid, or when the flags or
/// the role of a dependency have a value this library does not know. Whether
/// the offsets and the position length can be those of a token is checked
/// where the filter is applied.
///
/// # Safety
///
/// When `tokens` is not null, it points to `len` readable tokens. The strings
/// of each, and its `details`, are null with a length of 0 or point to that
/// much readable memory, and its `dependency` is null or points to a readable
/// dependency.
unsafe fn tokens_arg(tokens: *const LinderaToken, len: usize) -> CoreResult<Vec<TokenView>> {
    // SAFETY: by the contract of this function.
    unsafe { slice_arg("tokens", tokens, len) }?
        .iter()
        .enumerate()
        .map(|(index, token)| {
            // SAFETY: by the contract of this function.
            let (surface, details, dependency) = unsafe {
                (
                    text_arg(
                        format_args!("tokens[{index}].surface"),
                        token.surface.ptr,
                        token.surface.len,
                    )?,
                    strs_arg(
                        format_args!("tokens[{index}].details"),
                        token.details,
                        token.details_len,
                    )?,
                    token.dependency.as_ref(),
                )
            };
            if token.flags & !LINDERA_TOKEN_FLAG_UNKNOWN != 0 {
                return Err(CoreError::invalid_argument(format!(
                    "tokens[{index}].flags has bits that are not flags: {:#x}",
                    token.flags
                )));
            }
            let mut view = TokenView::from_strings(surface, details);
            view.byte_start = token.byte_start;
            view.byte_end = token.byte_end;
            view.position = token.position;
            view.position_length = token.position_length;
            view.word_id = token.word_id;
            view.is_unknown = token.flags & LINDERA_TOKEN_FLAG_UNKNOWN != 0;
            view.dependency = dependency
                .map(|dependency| dependency_view(index, dependency))
                .transpose()?;
            Ok(view)
        })
        .collect()
}

/// Makes a token filter, and stores it in `out`. `kind` (`kind_len` bytes of
/// UTF-8) is the name of the filter, for example `japanese_stop_tags`, and
/// `args_json` (`args_json_len` bytes) its arguments as a JSON object, for
/// example `{"tags":["助動詞"]}`; an empty text is no arguments.
///
/// Fails when the name is not that of a token filter, when the filter cannot
/// work with the arguments, and when a file they name cannot be read. Some
/// mistakes, such as an argument that the filter does not know, are ignored
/// with a warning in v7, and will be errors in v8.0.0.
///
/// # Safety
///
/// `kind` and `args_json` are null with a length of 0, or point to that many
/// readable bytes. `out` and `error` are null or pointers the function may
/// write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_token_filter_new(
    kind: *const u8,
    kind_len: usize,
    args_json: *const u8,
    args_json_len: usize,
    out: *mut *mut LinderaTokenFilter,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        if out.is_null() {
            return Err(CoreError::invalid_argument("out is null"));
        }
        // SAFETY: by the contract of this function.
        let kind = unsafe { text_arg("kind", kind, kind_len) }?;
        // SAFETY: by the contract of this function.
        let args = filter_args(unsafe { text_arg("args_json", args_json, args_json_len) }?)?;
        let filter = LinderaTokenFilter {
            inner: CoreTokenFilter::new(kind, &args)?,
        };
        // SAFETY: `out` is not null and, by the contract of this function,
        // may be written through.
        unsafe { *out = Box::into_raw(Box::new(filter)) };
        Ok(())
    })
}

/// Frees a token filter. Null does nothing. The results it gave and the
/// builders it was appended to do not need it.
///
/// # Safety
///
/// `filter` is null or a token filter a function of this library gave, which
/// was not freed before and which no other call is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_token_filter_free(filter: *mut LinderaTokenFilter) {
    guard_or!((), {
        if !filter.is_null() {
            // SAFETY: by the contract of this function, `filter` came from
            // `Box::into_raw` and was not freed.
            drop(unsafe { Box::from_raw(filter) });
        }
    })
}

/// Applies a token filter to `tokens_len` tokens, in the order of the text:
/// those of a result, or tokens a program filled itself.
///
/// The tokens and what they point to are read during the call and are not
/// changed. `dictionary` is the dictionary the tokens are from: the filters
/// read its name and its schema, which names the details. The details of the
/// tokens are taken as they are, and a word is never looked up again.
///
/// On success it stores a result in `out_result` and fills `out_tokens` with
/// the filtered tokens, as `lindera_tokenizer_tokenize` does. The result has
/// copies of all it gives: the tokens passed in, and the result they are
/// from, can be freed before it. `out_result` must not be the variable that
/// holds that result, which could not be freed any more.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when a token cannot be one:
/// `byte_end` is less than `byte_start`, `position_length` is 0, a string is
/// not UTF-8, or `flags` or the role of the dependency has another value than
/// the constants of this header. On a failure, `*out_result` is null and
/// `out_tokens->len` is 0.
///
/// # Safety
///
/// `filter` is null or a token filter that was not freed. `tokens` is null
/// with a `tokens_len` of 0, or points to `tokens_len` readable tokens; the
/// strings of each, and its `details`, are null with a length of 0 or point
/// to that much readable memory, and its `dependency` is null or points to a
/// readable dependency. `dictionary` is null or a dictionary that was not
/// freed. `out_result`, `out_tokens` and `error` are null or pointers the
/// function may write through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_token_filter_apply(
    filter: *const LinderaTokenFilter,
    tokens: *const LinderaToken,
    tokens_len: usize,
    dictionary: *const LinderaDictionary,
    out_result: *mut *mut LinderaResult,
    out_tokens: *mut LinderaTokens,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe {
            store_result(
                out_result,
                out_tokens,
                "out_tokens",
                LinderaTokens::EMPTY,
                || {
                    let filter = token_filter_ref(filter)?;
                    let dictionary = dictionary
                        .as_ref()
                        .ok_or_else(|| CoreError::invalid_argument("dictionary is null"))?;
                    let tokens = tokens_arg(tokens, tokens_len)?;
                    let part = filter.inner.apply_with(
                        &tokens,
                        dictionary.inner(),
                        TokensPart::from_tokens,
                    )?;
                    Ok(LinderaResult::from_token_parts(vec![part]))
                },
                LinderaResult::tokens,
            )
        }
    })
}

/// Applies a token filter as `lindera_token_filter_apply` does, for a program
/// whose strings count UTF-16, such as a binding for another language: each
/// token has its offsets in UTF-16 (`ranges`, `tokens_len` of them) next to
/// those in bytes, and keeps both.
///
/// The filter gives what it gives with the offsets in bytes. A token the
/// program made may have none: its `byte_start` and `byte_end` are
/// `LINDERA_NO_OFFSET`. It is then its offsets in UTF-16 that say whether it
/// overlaps another token and whether its surface is as long as its range.
/// A filtered token that was made from such a token has none either. A token
/// that starts before the one before it in UTF-16, as the first of the next
/// text does, counts as one that overlaps it.
///
/// Fails as `lindera_token_filter_apply` does, and with
/// `LINDERA_STATUS_INVALID_ARGUMENT` when the `end` of a range is less than
/// its `start`. On a failure, `*out_result` is null, `out_tokens->tokens.len`
/// is 0 and `out_tokens->ranges` is null.
///
/// # Safety
///
/// As `lindera_token_filter_apply`, and `ranges` is null with a `tokens_len`
/// of 0, or points to `tokens_len` readable ranges.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_token_filter_apply_utf16(
    filter: *const LinderaTokenFilter,
    tokens: *const LinderaToken,
    ranges: *const LinderaUtf16Range,
    tokens_len: usize,
    dictionary: *const LinderaDictionary,
    out_result: *mut *mut LinderaResult,
    out_tokens: *mut LinderaUtf16Tokens,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe {
            store_result(
                out_result,
                out_tokens,
                "out_tokens",
                LinderaUtf16Tokens::EMPTY,
                || {
                    let filter = token_filter_ref(filter)?;
                    let dictionary = dictionary
                        .as_ref()
                        .ok_or_else(|| CoreError::invalid_argument("dictionary is null"))?;
                    let tokens = tokens_arg(tokens, tokens_len)?;
                    let ranges: Vec<Utf16Range> = slice_arg("ranges", ranges, tokens_len)?
                        .iter()
                        .map(|range| Utf16Range {
                            start: range.start,
                            end: range.end,
                        })
                        .collect();
                    let (part, ranges) = filter.inner.apply_utf16(
                        &tokens,
                        &ranges,
                        dictionary.inner(),
                        |tokens, ranges| (TokensPart::from_tokens(tokens), ranges),
                    )?;
                    let ranges = ranges
                        .into_iter()
                        .map(|range| LinderaUtf16Range {
                            start: range.start,
                            end: range.end,
                        })
                        .collect();
                    Ok(LinderaResult::from_token_parts(vec![part]).with_utf16_ranges(ranges))
                },
                LinderaResult::utf16_tokens,
            )
        }
    })
}

#[cfg(test)]
mod tests {
    use lindera_binding::ErrorKind;

    use super::*;
    use crate::error::{LINDERA_STATUS_INVALID_ARGUMENT, LINDERA_STATUS_OK};
    use crate::result::{LINDERA_BUNSETSU_ROLE_HEAD_FUNCTION, LINDERA_BUNSETSU_ROLE_OTHER};
    use crate::string::LinderaStr;
    use crate::test_support::{lend, outcome};

    /// A token as a program fills it: a surface, with one position and
    /// nothing else.
    fn token(surface: &str) -> LinderaToken {
        LinderaToken {
            surface: lend(surface),
            byte_start: 0,
            byte_end: surface.len(),
            position: 0,
            position_length: 1,
            details: std::ptr::null(),
            details_len: 0,
            dependency: std::ptr::null(),
            word_id: 0,
            flags: 0,
        }
    }

    /// Makes a token filter from its name and its arguments, which must
    /// succeed.
    fn new_filter(kind: &str, args: &str) -> *mut LinderaTokenFilter {
        let mut filter = std::ptr::null_mut();
        let (kind, args) = (lend(kind), lend(args));
        // SAFETY: the texts are alive during the call, and `filter` can be
        // written.
        let (status, message) = outcome(|error| unsafe {
            lindera_token_filter_new(kind.ptr, kind.len, args.ptr, args.len, &mut filter, error)
        });
        assert_eq!(status, LINDERA_STATUS_OK, "{message}");
        assert!(!filter.is_null());
        filter
    }

    #[test]
    fn tokens_arg_reads_every_field() {
        let details = [lend("名詞"), lend(""), LinderaStr::NONE];
        let dependencies = [
            LinderaTokenDependency {
                score: -0.5,
                sentence: 1,
                bunsetsu: 2,
                head: 3,
                role: LINDERA_BUNSETSU_ROLE_HEAD_FUNCTION,
            },
            LinderaTokenDependency {
                score: 0.0,
                sentence: 0,
                bunsetsu: 0,
                head: LINDERA_NO_HEAD,
                role: LINDERA_BUNSETSU_ROLE_OTHER,
            },
        ];
        let tokens = [
            LinderaToken {
                byte_start: 3,
                byte_end: 9,
                position: 4,
                position_length: 2,
                details: details.as_ptr(),
                details_len: details.len(),
                dependency: &dependencies[0],
                word_id: 7,
                flags: LINDERA_TOKEN_FLAG_UNKNOWN,
                ..token("東京")
            },
            LinderaToken {
                dependency: &dependencies[1],
                ..token("")
            },
            token("都"),
        ];
        // SAFETY: the tokens and what they point to are alive.
        let views = unsafe { tokens_arg(tokens.as_ptr(), tokens.len()) }.unwrap();
        assert_eq!(views.len(), 3);

        let first = &views[0];
        assert_eq!(first.surface(), "東京");
        assert_eq!((first.byte_start, first.byte_end), (3, 9));
        assert_eq!((first.position, first.position_length), (4, 2));
        assert_eq!((first.word_id, first.is_unknown), (7, true));
        assert_eq!(first.details().collect::<Vec<_>>(), ["名詞", "", ""]);
        let dependency = first.dependency.as_ref().unwrap();
        assert_eq!((dependency.sentence, dependency.bunsetsu), (1, 2));
        assert_eq!((dependency.head, dependency.score), (Some(3), -0.5));
        assert_eq!(dependency.role(), "head_function");

        assert_eq!(views[1].surface(), "");
        assert_eq!((views[1].position_length, views[1].is_unknown), (1, false));
        let dependency = views[1].dependency.as_ref().unwrap();
        assert_eq!((dependency.head, dependency.role()), (None, "other"));
        assert_eq!(views[2].details_len(), 0);
        assert!(views[2].dependency.is_none());

        // SAFETY: a null pointer is not read.
        assert!(
            unsafe { tokens_arg(std::ptr::null(), 0) }
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn tokens_arg_names_what_is_not_valid() {
        let not_utf8 = [0xe6, 0x9d];
        let broken = LinderaStr {
            ptr: not_utf8.as_ptr(),
            len: 2,
        };
        let details = [lend("名詞"), broken];
        let dependency = LinderaTokenDependency {
            score: 0.0,
            sentence: 0,
            bunsetsu: 0,
            head: 0,
            role: 4,
        };
        for (second, expected) in [
            (
                LinderaToken {
                    surface: broken,
                    ..token("")
                },
                "tokens[1].surface is not valid UTF-8",
            ),
            (
                LinderaToken {
                    details: details.as_ptr(),
                    details_len: 2,
                    ..token("東京")
                },
                "tokens[1].details[1] is not valid UTF-8",
            ),
            (
                LinderaToken {
                    details_len: 3,
                    ..token("東京")
                },
                "tokens[1].details is null with a length of 3",
            ),
            (
                LinderaToken {
                    flags: 3,
                    ..token("東京")
                },
                "tokens[1].flags has bits that are not flags: 0x3",
            ),
            (
                LinderaToken {
                    dependency: &dependency,
                    ..token("東京")
                },
                "tokens[1].dependency->role is not a role: 4",
            ),
        ] {
            let tokens = [token("東京"), second];
            // SAFETY: the tokens and what they point to are alive.
            let error = unsafe { tokens_arg(tokens.as_ptr(), 2) }.unwrap_err();
            assert_eq!(error.kind(), ErrorKind::InvalidArgument, "{expected}");
            assert!(error.message().starts_with(expected), "{}", error.message());
        }

        for (tokens, len, expected) in [
            (std::ptr::null(), 2, "tokens is null with a length of 2"),
            (
                &token(""),
                usize::MAX / 80,
                "the number of tokens is too large",
            ),
        ] {
            // SAFETY: both are refused before a token is read.
            let error = unsafe { tokens_arg(tokens, len) }.unwrap_err();
            assert_eq!(error.kind(), ErrorKind::InvalidArgument, "{expected}");
            assert!(error.message().starts_with(expected), "{}", error.message());
        }
    }

    #[test]
    fn what_is_not_a_token_filter_fails_when_it_is_made() {
        for (kind, args, expected) in [
            // The name of a character filter is no name of a token filter.
            (
                "unicode_normalize",
                r#"{"kind":"nfkc"}"#,
                "unicode_normalize",
            ),
            ("stop_words", "", "words is required"),
            ("stop_words", "[]", "args_json must be a JSON object"),
            ("stop_words", "{", "args_json is not valid JSON"),
        ] {
            let mut filter = std::ptr::null_mut();
            let (kind, args) = (lend(kind), lend(args));
            // SAFETY: the texts are alive during the call, and `filter` can
            // be written.
            let (status, message) = outcome(|error| unsafe {
                lindera_token_filter_new(kind.ptr, kind.len, args.ptr, args.len, &mut filter, error)
            });
            assert_ne!(status, LINDERA_STATUS_OK, "{expected}");
            assert!(message.contains(expected), "{message}");
            assert!(filter.is_null(), "{expected}");
        }
    }

    #[test]
    fn null_is_refused_and_leaves_empty_outputs() {
        let kind = lend("lowercase");
        let not_utf8 = [0xe6, 0x9d];
        let filter = new_filter("lowercase", "");
        let mut made = std::ptr::null_mut();
        // SAFETY: each pointer is null, or points to what is alive during
        // its call; the filter is freed once.
        unsafe {
            for (call, expected) in [
                (
                    outcome(|error| {
                        lindera_token_filter_new(
                            kind.ptr,
                            kind.len,
                            std::ptr::null(),
                            0,
                            std::ptr::null_mut(),
                            error,
                        )
                    }),
                    "out is null",
                ),
                (
                    outcome(|error| {
                        lindera_token_filter_new(
                            not_utf8.as_ptr(),
                            2,
                            std::ptr::null(),
                            0,
                            &mut made,
                            error,
                        )
                    }),
                    "kind is not valid UTF-8",
                ),
                (
                    outcome(|error| {
                        lindera_token_filter_new(
                            kind.ptr,
                            kind.len,
                            not_utf8.as_ptr(),
                            2,
                            &mut made,
                            error,
                        )
                    }),
                    "args_json is not valid UTF-8",
                ),
            ] {
                assert_eq!(call.0, LINDERA_STATUS_INVALID_ARGUMENT, "{expected}");
                assert!(call.1.starts_with(expected), "{} / {expected}", call.1);
            }
            assert!(made.is_null());

            let tokens = [token("ABC")];
            for (filter, expected) in [
                (std::ptr::null(), "filter is null"),
                (filter.cast_const(), "dictionary is null"),
            ] {
                let mut result = std::ptr::dangling_mut();
                let mut out = LinderaTokens {
                    tokens: tokens.as_ptr(),
                    len: 1,
                    arena: LinderaStr::NONE,
                };
                let (status, message) = outcome(|error| {
                    lindera_token_filter_apply(
                        filter,
                        tokens.as_ptr(),
                        1,
                        std::ptr::null(),
                        &mut result,
                        &mut out,
                        error,
                    )
                });
                assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
                assert_eq!(message, expected);
                assert!(result.is_null() && out.tokens.is_null() && out.len == 0);
            }

            lindera_token_filter_free(std::ptr::null_mut());
            lindera_token_filter_free(filter);
        }
    }

    /// The tests with a dictionary: the cases every binding runs, through the
    /// C functions.
    #[cfg(feature = "embed-ipadic")]
    mod ipadic {
        use serde_json::{Value, json};

        use super::*;
        use crate::character_filter::{
            LinderaCharacterFilter, LinderaFilteredText, LinderaOffsetCorrections,
            lindera_character_filter_apply, lindera_character_filter_free,
            lindera_character_filter_new, lindera_filtered_text_correct_end_offset,
            lindera_filtered_text_correct_start_offset, lindera_filtered_text_corrections_utf16,
            lindera_filtered_text_free, lindera_filtered_text_text,
        };
        use crate::dictionary::{
            LinderaUserDictionary, lindera_dictionary_free, lindera_dictionary_load,
            lindera_user_dictionary_free, lindera_user_dictionary_load_for,
        };
        use crate::mode::{lindera_mode_free, lindera_mode_from_str};
        use crate::result::{lindera_bunsetsu_role_name, lindera_result_free};
        use crate::test_support::text;
        use crate::tokenizer::{
            LinderaTokenizer, LinderaTokenizerBuilder,
            lindera_tokenizer_builder_append_character_filter,
            lindera_tokenizer_builder_append_character_filter_instance,
            lindera_tokenizer_builder_append_token_filter,
            lindera_tokenizer_builder_append_token_filter_instance,
            lindera_tokenizer_builder_build, lindera_tokenizer_builder_free,
            lindera_tokenizer_builder_from_config, lindera_tokenizer_builder_new,
            lindera_tokenizer_builder_set_dictionary,
            lindera_tokenizer_builder_set_dictionary_instance, lindera_tokenizer_builder_set_mode,
            lindera_tokenizer_builder_set_user_dictionary_instance, lindera_tokenizer_free,
            lindera_tokenizer_tokenize,
        };

        /// The root of the repository, which the file of the cases writes as
        /// `$ROOT`.
        const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

        /// The file of the cases, with the paths of this checkout.
        fn shared() -> Value {
            let file = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../lindera-binding/tests/filter_cases.json"
            );
            // A path of Windows has backslashes, which JSON escapes.
            let root = ROOT.replace('\\', "/");
            serde_json::from_str(
                &std::fs::read_to_string(file)
                    .unwrap()
                    .replace("$ROOT", &root),
            )
            .unwrap()
        }

        /// Runs a call that must succeed and stores an object through a
        /// pointer.
        fn made<T>(
            call: impl FnOnce(*mut *mut T, *mut *mut LinderaError) -> LinderaStatus,
        ) -> *mut T {
            let mut out = std::ptr::null_mut();
            let (status, message) = outcome(|error| call(&mut out, error));
            assert_eq!(status, LINDERA_STATUS_OK, "{message}");
            assert!(!out.is_null());
            out
        }

        /// Runs a call that must succeed.
        fn done(call: impl FnOnce(*mut *mut LinderaError) -> LinderaStatus) {
            let (status, message) = outcome(call);
            assert_eq!(status, LINDERA_STATUS_OK, "{message}");
        }

        /// The embedded IPADIC, loaded.
        fn dictionary() -> *mut LinderaDictionary {
            let uri = lend("embedded://ipadic");
            // SAFETY: the text is alive during the call.
            made(|out, error| unsafe { lindera_dictionary_load(uri.ptr, uri.len, out, error) })
        }

        /// A builder with the default settings.
        fn builder() -> *mut LinderaTokenizerBuilder {
            // SAFETY: both pointers can be written.
            made(|out, error| unsafe { lindera_tokenizer_builder_new(out, error) })
        }

        /// Builds the tokenizer of a builder, which is freed.
        fn build(builder: *mut LinderaTokenizerBuilder) -> *mut LinderaTokenizer {
            // SAFETY: the builder is live, and freed once here.
            unsafe {
                let tokenizer =
                    made(|out, error| lindera_tokenizer_builder_build(builder, out, error));
                lindera_tokenizer_builder_free(builder);
                tokenizer
            }
        }

        /// The result of a call that must succeed, with its tokens.
        fn given(
            call: impl FnOnce(
                *mut *mut LinderaResult,
                *mut LinderaTokens,
                *mut *mut LinderaError,
            ) -> LinderaStatus,
        ) -> (*mut LinderaResult, LinderaTokens) {
            let mut tokens = LinderaTokens::EMPTY;
            let result = made(|out, error| call(out, &mut tokens, error));
            (result, tokens)
        }

        /// Tokenizes a text, which must succeed.
        fn tokenize(
            tokenizer: *const LinderaTokenizer,
            input: &str,
        ) -> (*mut LinderaResult, LinderaTokens) {
            // SAFETY: the tokenizer and the text are alive during the call.
            given(|result, tokens, error| unsafe {
                lindera_tokenizer_tokenize(
                    tokenizer,
                    input.as_ptr(),
                    input.len(),
                    result,
                    tokens,
                    error,
                )
            })
        }

        /// Applies a filter to tokens, which must succeed.
        fn apply(
            filter: *const LinderaTokenFilter,
            tokens: &[LinderaToken],
            dictionary: *const LinderaDictionary,
        ) -> (*mut LinderaResult, LinderaTokens) {
            // SAFETY: the filter, the tokens and the dictionary are alive
            // during the call.
            given(|result, out, error| unsafe {
                lindera_token_filter_apply(
                    filter,
                    tokens.as_ptr(),
                    tokens.len(),
                    dictionary,
                    result,
                    out,
                    error,
                )
            })
        }

        /// Applies a filter to tokens with their offsets in UTF-16, which
        /// must succeed.
        fn apply_utf16(
            filter: *const LinderaTokenFilter,
            tokens: &[LinderaToken],
            ranges: &[LinderaUtf16Range],
            dictionary: *const LinderaDictionary,
        ) -> (*mut LinderaResult, LinderaUtf16Tokens) {
            assert_eq!(tokens.len(), ranges.len());
            let mut out = LinderaUtf16Tokens::EMPTY;
            // SAFETY: the filter, the arrays and the dictionary are alive
            // during the call.
            let result = made(|result, error| unsafe {
                lindera_token_filter_apply_utf16(
                    filter,
                    tokens.as_ptr(),
                    ranges.as_ptr(),
                    tokens.len(),
                    dictionary,
                    result,
                    &mut out,
                    error,
                )
            });
            (result, out)
        }

        /// The offsets of the tokens of a list in UTF-16 as a slice.
        fn ranges<'a>(tokens: LinderaUtf16Tokens) -> &'a [LinderaUtf16Range] {
            // SAFETY: as in `slice`.
            unsafe { slice_arg("ranges", tokens.ranges, tokens.tokens.len) }.unwrap()
        }

        /// The offsets in UTF-16 of the tokens of a text.
        fn ranges_in(text: &str, tokens: LinderaTokens) -> Vec<LinderaUtf16Range> {
            let units = |byte: usize| text[..byte].encode_utf16().count();
            slice(tokens)
                .iter()
                .map(|token| LinderaUtf16Range {
                    start: units(token.byte_start),
                    end: units(token.byte_end),
                })
                .collect()
        }

        /// Corrects the offsets of a token in UTF-16 by the table of a
        /// filtered text.
        fn correct_utf16(
            range: LinderaUtf16Range,
            filtered: *const LinderaFilteredText,
            original: &str,
        ) -> LinderaUtf16Range {
            let mut table = LinderaOffsetCorrections {
                corrections: std::ptr::null(),
                len: 0,
            };
            // SAFETY: the filtered text and the text are alive during the
            // call.
            done(|error| unsafe {
                lindera_filtered_text_corrections_utf16(
                    filtered,
                    original.as_ptr(),
                    original.len(),
                    &mut table,
                    error,
                )
            });
            // SAFETY: the table is that of a filtered text that is alive.
            let entries = unsafe { slice_arg("table", table.corrections, table.len) }.unwrap();
            let entry = |offset| {
                entries
                    .iter()
                    .rfind(|entry| entry.offset <= offset)
                    .unwrap()
            };
            let (start, end) = (entry(range.start), entry(range.end));
            LinderaUtf16Range {
                start: start.start + (range.start - start.offset),
                end: end.end + (range.end - end.offset),
            }
        }

        /// The tokens of a list as a slice.
        fn slice<'a>(tokens: LinderaTokens) -> &'a [LinderaToken] {
            // SAFETY: the list is that of a result, which the test keeps
            // alive while it uses the slice.
            unsafe { slice_arg("tokens", tokens.tokens, tokens.len) }.unwrap()
        }

        /// Copies tokens out of a list, in the form of the cases, without the
        /// offsets in UTF-16, which the C API does not give. `correct` maps
        /// the start and the end of a token to those in the text before the
        /// filters.
        fn read(
            tokens: LinderaTokens,
            correct: impl Fn((usize, usize)) -> (usize, usize),
        ) -> Vec<Value> {
            slice(tokens)
                .iter()
                .map(|token| {
                    // SAFETY: the details and the dependency are those of a
                    // result that is alive.
                    let (details, dependency) = unsafe {
                        (
                            slice_arg("details", token.details, token.details_len).unwrap(),
                            token.dependency.as_ref(),
                        )
                    };
                    let (start, end) = correct((token.byte_start, token.byte_end));
                    json!({
                        "surface": text(token.surface),
                        "byte_start": start,
                        "byte_end": end,
                        "position": token.position,
                        "position_length": token.position_length,
                        "word_id": token.word_id,
                        "is_unknown": token.flags & LINDERA_TOKEN_FLAG_UNKNOWN != 0,
                        "details": details.iter().map(|detail| text(*detail)).collect::<Vec<_>>(),
                        "dependency": dependency.map(|dependency| {
                            // SAFETY: the name is static text with a NUL.
                            let role = unsafe {
                                std::ffi::CStr::from_ptr(lindera_bunsetsu_role_name(dependency.role))
                            };
                            json!({
                                "sentence": dependency.sentence,
                                "bunsetsu": dependency.bunsetsu,
                                "head": (dependency.head != LINDERA_NO_HEAD)
                                    .then_some(dependency.head),
                                "role": role.to_str().unwrap(),
                                "score": dependency.score,
                            })
                        }),
                    })
                })
                .collect()
        }

        /// The tokens of a case, without the offsets in UTF-16.
        fn expected(case: &Value) -> Vec<Value> {
            let mut tokens = case["tokens"].as_array().unwrap().clone();
            for token in &mut tokens {
                let token = token.as_object_mut().unwrap();
                assert!(token.remove("start").is_some() && token.remove("end").is_some());
            }
            tokens
        }

        /// The name and the JSON text of the arguments of each filter of a
        /// case.
        fn filters(case: &Value, key: &str) -> Vec<(String, String)> {
            case[key]
                .as_array()
                .unwrap()
                .iter()
                .map(|filter| {
                    let kind = filter["kind"].as_str().unwrap().to_string();
                    (kind, filter["args"].to_string())
                })
                .collect()
        }

        /// Makes a character filter, which must succeed.
        fn character_filter(kind: &str, args: &str) -> *mut LinderaCharacterFilter {
            let (kind, args) = (lend(kind), lend(args));
            // SAFETY: the texts are alive during the call.
            made(|out, error| unsafe {
                lindera_character_filter_new(kind.ptr, kind.len, args.ptr, args.len, out, error)
            })
        }

        /// A builder with the dictionaries and the mode of a case, from
        /// objects.
        fn builder_of(
            case: &Value,
            dictionary: *const LinderaDictionary,
            user_dictionary: *const LinderaUserDictionary,
        ) -> *mut LinderaTokenizerBuilder {
            let builder = builder();
            // SAFETY: the objects are alive during the calls, and the mode is
            // freed once.
            unsafe {
                done(|error| {
                    lindera_tokenizer_builder_set_dictionary_instance(builder, dictionary, error)
                });
                if !user_dictionary.is_null() {
                    done(|error| {
                        lindera_tokenizer_builder_set_user_dictionary_instance(
                            builder,
                            user_dictionary,
                            error,
                        )
                    });
                }
                let name = lend(case["mode"].as_str().unwrap());
                let mode = made(|out, error| lindera_mode_from_str(name.ptr, name.len, out, error));
                done(|error| lindera_tokenizer_builder_set_mode(builder, mode, error));
                lindera_mode_free(mode);
            }
            builder
        }

        /// The cases of the shared file for IPADIC: the filters one after the
        /// other, on what the C functions give, and the same filters appended
        /// to a builder as objects.
        #[test]
        #[cfg(feature = "dependency")]
        fn the_filters_alone_give_what_the_tokenizer_gives() {
            let dictionary = dictionary();
            let shared = shared();
            let mut run = 0;
            for case in shared["cases"].as_array().unwrap() {
                if case["dictionary"] != "embedded://ipadic" {
                    continue;
                }
                run += 1;
                let name = case["name"].as_str().unwrap();
                let original = case["text"].as_str().unwrap();
                let expected = expected(case);
                // SAFETY: every object is alive when it is passed, and freed
                // once; what is read from a result is read before it is
                // freed.
                unsafe {
                    let user_dictionary = match case["user_dictionary"].as_str() {
                        Some(uri) => made(|out, error| {
                            lindera_user_dictionary_load_for(
                                uri.as_ptr(),
                                uri.len(),
                                dictionary,
                                out,
                                error,
                            )
                        }),
                        None => std::ptr::null_mut(),
                    };
                    let character_filters: Vec<_> = filters(case, "character_filters")
                        .iter()
                        .map(|(kind, args)| character_filter(kind, args))
                        .collect();
                    let token_filters: Vec<_> = filters(case, "token_filters")
                        .iter()
                        .map(|(kind, args)| new_filter(kind, args))
                        .collect();

                    // The filters on their own, in the order of a tokenizer.
                    let mut filtered: Vec<*mut LinderaFilteredText> = Vec::new();
                    for filter in &character_filters {
                        let input = filtered
                            .last()
                            .map_or(original, |last| text(lindera_filtered_text_text(*last)));
                        filtered.push(made(|out, error| {
                            lindera_character_filter_apply(
                                *filter,
                                input.as_ptr(),
                                input.len(),
                                out,
                                error,
                            )
                        }));
                    }
                    let input = filtered
                        .last()
                        .map_or(original, |last| text(lindera_filtered_text_text(*last)));
                    assert_eq!(input, case["filtered_text"].as_str().unwrap(), "{name}");
                    let tokenizer = build(builder_of(case, dictionary, user_dictionary));
                    let (mut result, mut tokens) = tokenize(tokenizer, input);
                    in_utf16(case, input, tokens, &token_filters, &filtered, dictionary);
                    for filter in &token_filters {
                        let (next, next_tokens) = apply(*filter, slice(tokens), dictionary);
                        // The filtered tokens do not need the ones before.
                        lindera_result_free(result);
                        (result, tokens) = (next, next_tokens);
                    }
                    let correct = |range| {
                        filtered.iter().rev().fold(range, |(start, end), filtered| {
                            (
                                lindera_filtered_text_correct_start_offset(*filtered, start),
                                lindera_filtered_text_correct_end_offset(*filtered, end),
                            )
                        })
                    };
                    assert_eq!(read(tokens, correct), expected, "{name}: alone");
                    lindera_result_free(result);
                    lindera_tokenizer_free(tokenizer);
                    for filtered in filtered {
                        lindera_filtered_text_free(filtered);
                    }

                    // The same objects in a tokenizer, which needs none of
                    // them after it is built.
                    let builder = builder_of(case, dictionary, user_dictionary);
                    for filter in character_filters {
                        done(|error| {
                            lindera_tokenizer_builder_append_character_filter_instance(
                                builder, filter, error,
                            )
                        });
                        lindera_character_filter_free(filter);
                    }
                    for filter in token_filters {
                        done(|error| {
                            lindera_tokenizer_builder_append_token_filter_instance(
                                builder, filter, error,
                            )
                        });
                        lindera_token_filter_free(filter);
                    }
                    lindera_user_dictionary_free(user_dictionary);
                    let tokenizer = build(builder);
                    let (result, tokens) = tokenize(tokenizer, original);
                    assert_eq!(read(tokens, |range| range), expected, "{name}: appended");
                    lindera_result_free(result);
                    lindera_tokenizer_free(tokenizer);
                }
            }
            assert_eq!(run, 34);
            // SAFETY: the dictionary is freed once.
            unsafe { lindera_dictionary_free(dictionary) };
        }

        /// The settings and the filters of each case as one configuration.
        #[test]
        #[cfg(feature = "dependency")]
        fn a_configuration_gives_the_tokens_of_the_case() {
            let shared = shared();
            let mut run = 0;
            for case in shared["cases"].as_array().unwrap() {
                if case["dictionary"] != "embedded://ipadic" {
                    continue;
                }
                run += 1;
                let config = json!({
                    "segmenter": {
                        "dictionary": case["dictionary"],
                        "user_dictionary": case["user_dictionary"],
                        "mode": case["mode"],
                    },
                    "character_filters": case["character_filters"],
                    "token_filters": case["token_filters"],
                })
                .to_string();
                // SAFETY: the text is alive during the call, and each object
                // is freed once.
                unsafe {
                    let tokenizer = build(made(|out, error| {
                        lindera_tokenizer_builder_from_config(
                            config.as_ptr(),
                            config.len(),
                            out,
                            error,
                        )
                    }));
                    let (result, tokens) = tokenize(tokenizer, case["text"].as_str().unwrap());
                    assert_eq!(
                        read(tokens, |range| range),
                        expected(case),
                        "{}",
                        case["name"]
                    );
                    lindera_result_free(result);
                    lindera_tokenizer_free(tokenizer);
                }
            }
            assert_eq!(run, 34);
        }

        /// Applies the token filters of a case to the tokens with their
        /// offsets in UTF-16, and compares what they give with the case: the
        /// tokens as the tokenizer gave them, and as a program makes them,
        /// without their offsets in bytes.
        fn in_utf16(
            case: &Value,
            input: &str,
            tokens: LinderaTokens,
            filters: &[*mut LinderaTokenFilter],
            filtered: &[*mut LinderaFilteredText],
            dictionary: *const LinderaDictionary,
        ) {
            let mut made_by_a_program = slice(tokens).to_vec();
            for token in &mut made_by_a_program {
                (token.byte_start, token.byte_end) = (LINDERA_NO_OFFSET, LINDERA_NO_OFFSET);
            }
            // The text before each character filter.
            let original = case["text"].as_str().unwrap();
            // SAFETY: the filtered texts are alive.
            let texts = filtered
                .iter()
                .map(|filtered| unsafe { text(lindera_filtered_text_text(*filtered)) });
            let before: Vec<&str> = std::iter::once(original).chain(texts).collect();
            for (known, given) in [(true, slice(tokens)), (false, &made_by_a_program)] {
                let offsets = ranges_in(input, tokens);
                // A filter that changes nothing gives the first result.
                let copy = new_filter("japanese_stop_tags", r#"{"tags":["*"]}"#);
                let (mut result, mut tokens) = apply_utf16(copy, given, &offsets, dictionary);
                for filter in filters {
                    let (next, next_tokens) =
                        apply_utf16(*filter, slice(tokens.tokens), ranges(tokens), dictionary);
                    // The filtered tokens do not need the ones before.
                    // SAFETY: the result is freed once.
                    unsafe { lindera_result_free(result) };
                    (result, tokens) = (next, next_tokens);
                }
                let read = read(tokens.tokens, |(start, end)| {
                    let has = [start, end].map(|offset| offset != LINDERA_NO_OFFSET);
                    assert_eq!(has, [known; 2]);
                    (start, end)
                });
                let expected = case["tokens"].as_array().unwrap();
                assert_eq!(read.len(), expected.len());
                for ((token, range), expected) in read.iter().zip(ranges(tokens)).zip(expected) {
                    let range = filtered
                        .iter()
                        .zip(&before)
                        .rev()
                        .fold(*range, |range, (filtered, before)| {
                            correct_utf16(range, *filtered, before)
                        });
                    let name = &case["name"];
                    assert_eq!(expected["start"], range.start, "{name}");
                    assert_eq!(expected["end"], range.end, "{name}");
                    for (key, value) in token.as_object().unwrap() {
                        if !key.starts_with("byte_") {
                            assert_eq!(value, &expected[key], "{name}: {key}");
                        }
                    }
                }
                // SAFETY: each object is freed once.
                unsafe {
                    lindera_result_free(result);
                    lindera_token_filter_free(copy);
                }
            }
        }

        /// The names and the arguments that make no filter fail with the
        /// message every binding gives.
        #[test]
        fn what_makes_no_filter_is_refused_with_the_shared_message() {
            let shared = shared();
            let refused = shared["refused"].as_array().unwrap();
            assert!(!refused.is_empty());
            for case in refused {
                let (kind, args) = (case["kind"].as_str().unwrap(), case["args"].to_string());
                let (kind, args) = (lend(kind), lend(&args));
                // SAFETY: the texts are alive during the calls, and no filter
                // is made.
                let (status, message) = outcome(|error| unsafe {
                    if case["filter"] == "token_filter" {
                        let mut out = std::ptr::null_mut();
                        lindera_token_filter_new(
                            kind.ptr, kind.len, args.ptr, args.len, &mut out, error,
                        )
                    } else {
                        let mut out = std::ptr::null_mut();
                        lindera_character_filter_new(
                            kind.ptr, kind.len, args.ptr, args.len, &mut out, error,
                        )
                    }
                });
                assert_ne!(status, LINDERA_STATUS_OK);
                assert_eq!(message, case["message"].as_str().unwrap());
            }
        }

        /// A token that cannot be one fails the call, and leaves no result.
        #[test]
        fn a_token_that_cannot_be_one_is_refused() {
            let dictionary = dictionary();
            let filter = new_filter("lowercase", "");
            for (second, expected) in [
                (
                    LinderaToken {
                        byte_start: 4,
                        ..token("ABC")
                    },
                    r#"token 1 ("ABC") ends at 3, before its start at 4"#,
                ),
                (
                    LinderaToken {
                        position_length: 0,
                        ..token("ABC")
                    },
                    r#"token 1 ("ABC") has the position length 0"#,
                ),
                (
                    LinderaToken {
                        flags: 2,
                        ..token("ABC")
                    },
                    "tokens[1].flags has bits that are not flags: 0x2",
                ),
            ] {
                let input = [token("ABC"), second];
                let mut result = std::ptr::null_mut();
                let mut tokens = LinderaTokens::EMPTY;
                // SAFETY: the filter, the tokens and the dictionary are alive
                // during the call.
                let (status, message) = outcome(|error| unsafe {
                    lindera_token_filter_apply(
                        filter,
                        input.as_ptr(),
                        input.len(),
                        dictionary,
                        &mut result,
                        &mut tokens,
                        error,
                    )
                });
                assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
                assert_eq!(message, expected);
                assert!(result.is_null() && tokens.len == 0);
            }

            // The offsets in UTF-16 are checked as those in bytes, and there
            // are as many as tokens.
            let input = [token("ABC"), token("ABC")];
            let wrong = [
                LinderaUtf16Range { start: 0, end: 3 },
                LinderaUtf16Range { start: 6, end: 3 },
            ];
            for (ranges, expected) in [
                (
                    wrong.as_ptr(),
                    r#"token 1 ("ABC") ends at 3, before its start at 6"#,
                ),
                (std::ptr::null(), "ranges is null with a length of 2"),
            ] {
                let mut result = std::ptr::null_mut();
                let mut tokens = LinderaUtf16Tokens {
                    ranges: wrong.as_ptr(),
                    ..LinderaUtf16Tokens::EMPTY
                };
                // SAFETY: the filter, the arrays and the dictionary are alive
                // during the call.
                let (status, message) = outcome(|error| unsafe {
                    lindera_token_filter_apply_utf16(
                        filter,
                        input.as_ptr(),
                        ranges,
                        input.len(),
                        dictionary,
                        &mut result,
                        &mut tokens,
                        error,
                    )
                });
                assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
                assert_eq!(message, expected);
                assert!(result.is_null() && tokens.tokens.len == 0 && tokens.ranges.is_null());
            }

            // No token is a list like any other.
            let (result, tokens) = apply(filter, &[], dictionary);
            assert!(tokens.len == 0 && tokens.tokens.is_null());
            let (in_utf16, tokens) = apply_utf16(filter, &[], &[], dictionary);
            assert!(tokens.tokens.len == 0 && tokens.ranges.is_null());
            // SAFETY: each object is freed once.
            unsafe {
                lindera_result_free(result);
                lindera_result_free(in_utf16);
                lindera_token_filter_free(filter);
                lindera_dictionary_free(dictionary);
            }
        }

        /// The filters run in the order they were appended, by name or as
        /// objects, and one object can be appended to several builders.
        #[test]
        fn the_filters_run_in_the_order_they_were_appended() {
            let dictionary = dictionary();
            // Each filter alone would leave the text of the other.
            let to_b = character_filter("mapping", r#"{"mapping":{"a":"b"}}"#);
            let upper = new_filter("uppercase", "");
            let mapping = lend("mapping");
            let (from_b, stop_words) = (lend(r#"{"mapping":{"b":"c"}}"#), lend("stop_words"));
            let words = lend(r#"{"words":["C"]}"#);
            for (objects_first, expected) in [(true, vec![]), (false, vec!["B"])] {
                let builder = builder();
                // SAFETY: the objects and the texts are alive during the
                // calls.
                unsafe {
                    let named_character = || {
                        done(|error| {
                            lindera_tokenizer_builder_append_character_filter(
                                builder,
                                mapping.ptr,
                                mapping.len,
                                from_b.ptr,
                                from_b.len,
                                error,
                            )
                        })
                    };
                    let named_token = || {
                        done(|error| {
                            lindera_tokenizer_builder_append_token_filter(
                                builder,
                                stop_words.ptr,
                                stop_words.len,
                                words.ptr,
                                words.len,
                                error,
                            )
                        })
                    };
                    done(|error| {
                        lindera_tokenizer_builder_set_dictionary_instance(
                            builder, dictionary, error,
                        )
                    });
                    if !objects_first {
                        named_character();
                        named_token();
                    }
                    done(|error| {
                        lindera_tokenizer_builder_append_character_filter_instance(
                            builder, to_b, error,
                        )
                    });
                    done(|error| {
                        lindera_tokenizer_builder_append_token_filter_instance(
                            builder, upper, error,
                        )
                    });
                    if objects_first {
                        named_character();
                        named_token();
                    }
                    let tokenizer = build(builder);
                    let (result, tokens) = tokenize(tokenizer, "a");
                    let surfaces: Vec<&str> = slice(tokens)
                        .iter()
                        .map(|token| text(token.surface))
                        .collect();
                    assert_eq!(surfaces, expected, "objects first: {objects_first}");
                    lindera_result_free(result);
                    lindera_tokenizer_free(tokenizer);
                }
            }
            // SAFETY: each object is freed once.
            unsafe {
                lindera_character_filter_free(to_b);
                lindera_token_filter_free(upper);
                lindera_dictionary_free(dictionary);
            }
        }

        /// The dictionary set last counts, loaded or named.
        #[test]
        fn the_dictionary_set_last_counts() {
            let dictionary = dictionary();
            let missing = lend("/no/such/dictionary");
            for loaded_last in [true, false] {
                let builder = builder();
                // SAFETY: the objects and the text are alive during the
                // calls, and each object is freed once.
                unsafe {
                    let set_loaded = || {
                        done(|error| {
                            lindera_tokenizer_builder_set_dictionary_instance(
                                builder, dictionary, error,
                            )
                        })
                    };
                    if !loaded_last {
                        set_loaded();
                    }
                    done(|error| {
                        lindera_tokenizer_builder_set_dictionary(
                            builder,
                            missing.ptr,
                            missing.len,
                            error,
                        )
                    });
                    if loaded_last {
                        set_loaded();
                    }
                    let mut tokenizer = std::ptr::null_mut();
                    let (status, message) = outcome(|error| {
                        lindera_tokenizer_builder_build(builder, &mut tokenizer, error)
                    });
                    assert_eq!(status == LINDERA_STATUS_OK, loaded_last, "{message}");
                    lindera_tokenizer_free(tokenizer);
                    lindera_tokenizer_builder_free(builder);
                }
            }
            // SAFETY: the dictionary is freed once.
            unsafe { lindera_dictionary_free(dictionary) };
        }
    }
}
