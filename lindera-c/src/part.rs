//! The tokens of a text, packed for a result on the thread that tokenized
//! them (Issue 1559).
//!
//! A batch tokenizes its texts on several threads. Each thread packs the
//! tokens of its texts into a part: the bytes of their strings, one after
//! the other, and the lengths, positions and flags of the tokens. The thread
//! that called the library then joins the parts into the one block and the
//! arrays of a result ([`crate::result::LinderaResult::from_token_parts`]
//! and the like). So each string is copied once, by the thread that has it
//! in its cache, and no token is turned into owned strings first.
//!
//! A part holds no pointer: the strings are found again by their lengths, as
//! they come one after the other. So a part can be sent from the thread that
//! made it to the one that joins it.

use lindera::token::{Token, TokenDependency};

use crate::result::{LINDERA_NO_HEAD, LINDERA_TOKEN_FLAG_UNKNOWN, LinderaTokenDependency, role_of};

/// The fields of a token in a part, but its strings, which are in the bytes
/// of the part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PartToken {
    /// The number of bytes of the surface, which comes first.
    pub(crate) surface_len: usize,
    /// Where the token starts in its text, in bytes.
    pub(crate) byte_start: usize,
    /// Where the token ends in its text (exclusive), in bytes.
    pub(crate) byte_end: usize,
    /// The position of the token among the tokens.
    pub(crate) position: usize,
    /// The number of positions the token spans.
    pub(crate) position_length: usize,
    /// The number of details, which follow the surface.
    pub(crate) details_len: usize,
    /// The ID of the word in the dictionary.
    pub(crate) word_id: u32,
    /// The `LINDERA_TOKEN_FLAG_*` bits.
    pub(crate) flags: u32,
    /// Whether the token has a dependency, the next one of the part.
    pub(crate) has_dependency: bool,
}

/// A token to add to a part: its fields, without its strings.
#[derive(Clone, Copy, Debug)]
pub(crate) struct NewToken {
    /// Where the token starts in its text, in bytes.
    pub(crate) byte_start: usize,
    /// Where the token ends in its text (exclusive), in bytes.
    pub(crate) byte_end: usize,
    /// The position of the token among the tokens.
    pub(crate) position: usize,
    /// The number of positions the token spans.
    pub(crate) position_length: usize,
    /// The ID of the word in the dictionary.
    pub(crate) word_id: u32,
    /// Whether the word is unknown to the dictionary.
    pub(crate) unknown: bool,
    /// The dependency of the token, if the filter wrote one.
    pub(crate) dependency: Option<LinderaTokenDependency>,
}

/// The tokens of one text, or of all the N-best tokenizations of one text:
/// one list of tokens each.
#[derive(Debug, Default)]
pub(crate) struct TokensPart {
    /// The surface and then the details of each token, token after token,
    /// list after list.
    pub(crate) bytes: Vec<u8>,
    /// The tokens, list after list.
    pub(crate) tokens: Vec<PartToken>,
    /// The number of bytes of each detail, in the order of the tokens.
    pub(crate) detail_lens: Vec<usize>,
    /// The dependencies of the tokens that have one, in their order.
    pub(crate) dependencies: Vec<LinderaTokenDependency>,
    /// The number of tokens of each list.
    pub(crate) list_lens: Vec<usize>,
    /// The number of tokens before the list that is being added.
    list_start: usize,
}

impl TokensPart {
    /// Adds a token to the list that is being added.
    ///
    /// # Arguments
    ///
    /// * `surface` - The surface of the token.
    /// * `token` - Its other fields.
    /// * `details` - Its details, in order.
    ///
    /// The tests build parts with it, without a dictionary; the tokens of
    /// lindera go through [`Self::from_tokens`], which takes the same steps.
    #[cfg(test)]
    pub(crate) fn push_token<'d>(
        &mut self,
        surface: &str,
        token: NewToken,
        details: impl IntoIterator<Item = &'d str>,
    ) {
        let first_detail = self.push_surface(surface);
        for detail in details {
            self.push_detail(detail);
        }
        self.end_token(token, surface.len(), first_detail);
    }

    /// Starts a token: writes its surface.
    ///
    /// # Arguments
    ///
    /// * `surface` - The surface.
    ///
    /// # Returns
    ///
    /// The number of details before those of the token, for
    /// [`Self::end_token`].
    fn push_surface(&mut self, surface: &str) -> usize {
        self.bytes.extend_from_slice(surface.as_bytes());
        self.detail_lens.len()
    }

    /// Writes a detail of the token that is being added.
    ///
    /// # Arguments
    ///
    /// * `detail` - The detail.
    fn push_detail(&mut self, detail: &str) {
        self.bytes.extend_from_slice(detail.as_bytes());
        self.detail_lens.push(detail.len());
    }

    /// Ends the token that is being added, whose surface and details are
    /// written.
    ///
    /// # Arguments
    ///
    /// * `token` - The fields of the token.
    /// * `surface_len` - The number of bytes of its surface.
    /// * `first_detail` - What [`Self::push_surface`] returned.
    fn end_token(&mut self, token: NewToken, surface_len: usize, first_detail: usize) {
        let has_dependency = match token.dependency {
            Some(dependency) => {
                self.dependencies.push(dependency);
                true
            }
            None => false,
        };
        self.tokens.push(PartToken {
            surface_len,
            byte_start: token.byte_start,
            byte_end: token.byte_end,
            position: token.position,
            position_length: token.position_length,
            details_len: self.detail_lens.len() - first_detail,
            word_id: token.word_id,
            flags: if token.unknown {
                LINDERA_TOKEN_FLAG_UNKNOWN
            } else {
                0
            },
            has_dependency,
        });
    }

    /// Ends the list that is being added: the tokens added since the last
    /// call are a list of the part.
    pub(crate) fn end_list(&mut self) {
        self.list_lens.push(self.tokens.len() - self.list_start);
        self.list_start = self.tokens.len();
    }

    /// Adds the tokens of a tokenization as one list.
    ///
    /// # Arguments
    ///
    /// * `tokens` - The tokens, as lindera gives them.
    fn push_list(&mut self, tokens: Vec<Token<'_>>) {
        // Room for what a token of IPADIC takes (a surface and nine details,
        // about 48 bytes), so that the part is not moved again and again as
        // it grows. Only the speed depends on the guess.
        self.tokens.reserve(tokens.len());
        self.bytes.reserve(tokens.len() * 48);
        self.detail_lens.reserve(tokens.len() * 9);
        for mut token in tokens {
            let fields = NewToken {
                byte_start: token.byte_start,
                byte_end: token.byte_end,
                position: token.position,
                position_length: token.position_length,
                word_id: token.word_id.id(),
                unknown: token.word_id.is_unknown(),
                dependency: token.dependency().map(dependency_of),
            };
            // The surface is written before the details are read: reading
            // them borrows the token mutably.
            let surface_len = token.surface.len();
            let first_detail = self.push_surface(&token.surface);
            for detail in token.details_iter() {
                self.push_detail(detail);
            }
            self.end_token(fields, surface_len, first_detail);
        }
        self.end_list();
    }

    /// Packs the tokens of one text: a part with one list.
    ///
    /// It is a plain function, which the batches and the call for one text
    /// share, so that the loop over the details is compiled once.
    ///
    /// # Arguments
    ///
    /// * `tokens` - The tokens of the text.
    ///
    /// # Returns
    ///
    /// The part.
    #[inline(never)]
    pub(crate) fn from_tokens(tokens: Vec<Token<'_>>) -> Self {
        let mut part = Self::default();
        part.push_list(tokens);
        part
    }
}

/// The N-best tokenizations of one text: a list of tokens and a cost each.
#[derive(Debug, Default)]
pub(crate) struct NbestPart {
    /// The tokens, one list for each tokenization.
    pub(crate) tokens: TokensPart,
    /// The cost of each tokenization, in the order of the lists.
    pub(crate) costs: Vec<i64>,
}

impl NbestPart {
    /// Adds a tokenization: its tokens, already added with
    /// [`TokensPart::push_token`], end a list, with this cost.
    ///
    /// # Arguments
    ///
    /// * `cost` - The cost of the tokenization.
    #[cfg(test)]
    pub(crate) fn end_result(&mut self, cost: i64) {
        self.tokens.end_list();
        self.costs.push(cost);
    }

    /// Packs the N-best tokenizations of one text.
    ///
    /// # Arguments
    ///
    /// * `results` - The tokens and the cost of each tokenization, best
    ///   first.
    ///
    /// # Returns
    ///
    /// The part.
    #[inline(never)]
    pub(crate) fn from_results(results: Vec<(Vec<Token<'_>>, i64)>) -> Self {
        let mut part = Self::default();
        for (tokens, cost) in results {
            part.tokens.push_list(tokens);
            part.costs.push(cost);
        }
        part
    }
}

/// A surface in a part: its length, the bytes being in the part, and where
/// it is in its text.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PartSurface {
    /// The number of bytes of the surface.
    pub(crate) len: usize,
    /// Where the token starts in its text, in bytes.
    pub(crate) byte_start: usize,
    /// Where the token ends in its text (exclusive), in bytes.
    pub(crate) byte_end: usize,
}

/// The surfaces of the tokens of one text.
#[derive(Debug, Default)]
pub(crate) struct SurfacesPart {
    /// The surfaces, one after the other.
    pub(crate) bytes: Vec<u8>,
    /// The surfaces, in order.
    pub(crate) surfaces: Vec<PartSurface>,
}

impl SurfacesPart {
    /// Adds a surface.
    ///
    /// # Arguments
    ///
    /// * `surface` - The surface.
    /// * `byte_start` - Where it starts in its text, in bytes.
    /// * `byte_end` - Where it ends in its text (exclusive), in bytes.
    pub(crate) fn push_surface(&mut self, surface: &str, byte_start: usize, byte_end: usize) {
        self.bytes.extend_from_slice(surface.as_bytes());
        self.surfaces.push(PartSurface {
            len: surface.len(),
            byte_start,
            byte_end,
        });
    }

    /// Packs the surfaces of the tokens of one text.
    ///
    /// # Arguments
    ///
    /// * `tokens` - The tokens of the text.
    ///
    /// # Returns
    ///
    /// The part.
    #[inline(never)]
    pub(crate) fn from_tokens(tokens: Vec<Token<'_>>) -> Self {
        let mut part = Self::default();
        for token in &tokens {
            part.push_surface(&token.surface, token.byte_start, token.byte_end);
        }
        part
    }
}

/// The dependency of a token, as the header gives it.
///
/// # Arguments
///
/// * `dependency` - The dependency the filter wrote.
///
/// # Returns
///
/// The dependency, with `LINDERA_NO_HEAD` for no head.
pub(crate) fn dependency_of(dependency: &TokenDependency) -> LinderaTokenDependency {
    LinderaTokenDependency {
        score: dependency.score,
        sentence: dependency.sentence,
        bunsetsu: dependency.bunsetsu,
        head: dependency.head.unwrap_or(LINDERA_NO_HEAD),
        role: role_of(dependency.role),
    }
}

#[cfg(test)]
mod tests {
    use lindera::token::BunsetsuRole;

    use super::*;
    use crate::result::{LINDERA_BUNSETSU_ROLE_FUNCTION, LINDERA_BUNSETSU_ROLE_OTHER};

    #[test]
    fn parts_hold_no_pointer() {
        // A part goes from the thread that packed it to the one that joins
        // it: a pointer in it would make it neither `Send` nor this test
        // compile.
        fn assert_send<T: Send>() {}
        assert_send::<TokensPart>();
        assert_send::<NbestPart>();
        assert_send::<SurfacesPart>();
    }

    #[test]
    fn a_dependency_has_the_values_of_the_header() {
        let dependency = dependency_of(&TokenDependency {
            sentence: 3,
            bunsetsu: 4,
            head: None,
            role: BunsetsuRole::Other,
            score: -0.5,
        });
        assert_eq!(
            dependency,
            LinderaTokenDependency {
                score: -0.5,
                sentence: 3,
                bunsetsu: 4,
                head: LINDERA_NO_HEAD,
                role: LINDERA_BUNSETSU_ROLE_OTHER,
            }
        );
        let dependency = dependency_of(&TokenDependency {
            sentence: 0,
            bunsetsu: 1,
            head: Some(2),
            role: BunsetsuRole::Function,
            score: 1.0,
        });
        assert_eq!(dependency.head, 2);
        assert_eq!(dependency.role, LINDERA_BUNSETSU_ROLE_FUNCTION);
    }

    #[test]
    fn a_part_has_its_strings_one_after_the_other() {
        let token = NewToken {
            byte_start: 0,
            byte_end: 6,
            position: 0,
            position_length: 1,
            word_id: 7,
            unknown: true,
            dependency: None,
        };
        let mut part = TokensPart::default();
        part.push_token("東京", token, ["名詞", "固有名詞"]);
        part.end_list();
        part.push_token(
            "都",
            NewToken {
                unknown: false,
                ..token
            },
            [],
        );
        part.end_list();
        assert_eq!(part.bytes, "東京名詞固有名詞都".as_bytes());
        assert_eq!(part.detail_lens, [6, 12]);
        assert_eq!(part.list_lens, [1, 1]);
        assert_eq!(part.tokens[0].surface_len, 6);
        assert_eq!(part.tokens[0].details_len, 2);
        assert_eq!(part.tokens[0].flags, LINDERA_TOKEN_FLAG_UNKNOWN);
        assert_eq!(part.tokens[1].details_len, 0);
        assert_eq!(part.tokens[1].flags, 0);
    }
}
