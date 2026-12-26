use lindera::token::{BunsetsuRole, Token, TokenDependency};

use crate::error::{CoreError, CoreResult};

/// The role of a token in its bunsetsu, from the name
/// [`DependencyView::role`] gives.
///
/// # Arguments
///
/// * `name` - `head`, `function`, `head_function` or `other`.
///
/// # Returns
///
/// The role, or an invalid-argument error for another name.
pub fn parse_role(name: &str) -> CoreResult<BunsetsuRole> {
    [
        BunsetsuRole::Head,
        BunsetsuRole::Function,
        BunsetsuRole::HeadAndFunction,
        BunsetsuRole::Other,
    ]
    .into_iter()
    .find(|role| role.as_str() == name)
    .ok_or_else(|| {
        CoreError::invalid_argument(format!(
            "role must be \"head\", \"function\", \"head_function\" or \"other\", got {name:?}"
        ))
    })
}

/// FFI-independent view of a [`lindera::token::TokenDependency`]: the
/// bunsetsu of a token and what that bunsetsu depends on, which the token
/// filter `japanese_dependency` writes.
#[derive(Debug, Clone, PartialEq)]
pub struct DependencyView {
    /// The number of the sentence in the text, from 0.
    pub sentence: u32,
    /// The number of the bunsetsu of the token in its sentence, from 0.
    pub bunsetsu: u32,
    /// The number of the bunsetsu that one depends on, or `None` for the
    /// last bunsetsu of a sentence.
    pub head: Option<u32>,
    /// What the token is in its bunsetsu.
    pub role: BunsetsuRole,
    /// The score of the decision that attached the bunsetsu to its head.
    pub score: f64,
}

impl DependencyView {
    /// Copies the dependency of a token.
    ///
    /// # Arguments
    ///
    /// * `dependency` - The dependency of a `lindera` token.
    ///
    /// # Returns
    ///
    /// The view.
    pub fn from_dependency(dependency: &TokenDependency) -> Self {
        Self {
            sentence: dependency.sentence,
            bunsetsu: dependency.bunsetsu,
            head: dependency.head,
            role: dependency.role,
            score: dependency.score,
        }
    }

    /// The name of the role, as every binding gives it.
    ///
    /// # Returns
    ///
    /// `head`, `function`, `head_function` or `other`.
    pub fn role(&self) -> &'static str {
        self.role.as_str()
    }
}

/// FFI-independent view of a [`lindera::token::Token`].
///
/// Holds the pure data each binding needs to expose, so the extraction logic
/// (loading details, reading the word id) lives in one place. Each binding
/// then maps these fields onto its own FFI token type.
///
/// The surface and the details are kept back to back in one string, with
/// the end of each, so that a view takes two allocations whatever the number
/// of its details (a `String` for each took about eleven with IPADIC, which
/// cost as much as the tokenizing in the bindings, #1582).
/// [`TokenView::surface`], [`TokenView::details`] and [`TokenView::detail`]
/// borrow them.
#[derive(Debug, Clone)]
pub struct TokenView {
    /// The surface, then each detail, back to back.
    strings: Box<str>,
    /// The end in `strings` of the surface, then of each detail: one more
    /// than the number of details.
    ends: Box<[usize]>,
    pub byte_start: usize,
    pub byte_end: usize,
    pub position: usize,
    /// The number of positions the token spans: 1, or more for a token a
    /// filter made of several (`japanese_number`, `korean_compound_word`),
    /// which a graph of tokens (Lucene's `PositionLengthAttribute`) needs.
    pub position_length: usize,
    pub word_id: u32,
    pub is_unknown: bool,
    /// The dependency of the token; `None` unless the token filter
    /// `japanese_dependency` wrote one.
    pub dependency: Option<DependencyView>,
}

impl TokenView {
    /// Extracts the binding-facing data from a `lindera` token.
    ///
    /// The details are read twice with `details_iter`, which reads them in
    /// one pass without the intermediate `Vec<&str>` that `details()`
    /// collects or the per-token cache it loads (#1399): once for their
    /// length, then into the string, which is so allocated once, at its
    /// size.
    ///
    /// # Arguments
    ///
    /// * `token` - The token.
    ///
    /// # Returns
    ///
    /// The view.
    pub fn from_token(mut token: Token) -> Self {
        let (count, length) = token
            .details_iter()
            .fold((0, 0), |(count, length), detail| {
                (count + 1, length + detail.len())
            });
        let mut strings = String::with_capacity(token.surface.len() + length);
        let mut ends = Vec::with_capacity(count + 1);
        strings.push_str(&token.surface);
        ends.push(strings.len());
        for detail in token.details_iter() {
            strings.push_str(detail);
            ends.push(strings.len());
        }
        let dependency = token.dependency().map(DependencyView::from_dependency);

        Self {
            strings: strings.into_boxed_str(),
            ends: ends.into_boxed_slice(),
            byte_start: token.byte_start,
            byte_end: token.byte_end,
            position: token.position,
            position_length: token.position_length,
            word_id: token.word_id.id(),
            is_unknown: token.word_id.is_unknown(),
            dependency,
        }
    }

    /// A view of a surface and details given as strings, for a token that a
    /// program makes (#1699). The other fields take their defaults, which
    /// the caller sets afterwards: the byte offsets `0` and the length of
    /// the surface, the position `0`, one position, the word ID `0`, a known
    /// word and no dependency.
    ///
    /// # Arguments
    ///
    /// * `surface` - The surface.
    /// * `details` - The details, in the order of the schema.
    ///
    /// # Returns
    ///
    /// The view.
    pub fn from_strings<'a>(surface: &str, details: impl IntoIterator<Item = &'a str>) -> Self {
        let mut strings = String::from(surface);
        let mut ends = vec![strings.len()];
        for detail in details {
            strings.push_str(detail);
            ends.push(strings.len());
        }
        Self {
            strings: strings.into_boxed_str(),
            ends: ends.into_boxed_slice(),
            byte_start: 0,
            byte_end: surface.len(),
            position: 0,
            position_length: 1,
            word_id: 0,
            is_unknown: false,
            dependency: None,
        }
    }

    /// The surface of the token.
    ///
    /// # Returns
    ///
    /// The surface, borrowed from the view.
    pub fn surface(&self) -> &str {
        &self.strings[..self.ends[0]]
    }

    /// The details of the token from the dictionary, in the order of its
    /// schema.
    ///
    /// # Returns
    ///
    /// An iterator over the details, borrowed from the view, which knows
    /// their number.
    pub fn details(&self) -> Details<'_> {
        Details {
            strings: &self.strings,
            start: self.ends[0],
            ends: self.ends[1..].iter(),
        }
    }

    /// One detail of the token.
    ///
    /// # Arguments
    ///
    /// * `index` - The index of the detail, from 0.
    ///
    /// # Returns
    ///
    /// The detail, borrowed from the view, or `None` when the token has no
    /// detail at `index`.
    pub fn detail(&self, index: usize) -> Option<&str> {
        let start = *self.ends.get(index)?;
        let end = *self.ends.get(index + 1)?;
        Some(&self.strings[start..end])
    }

    /// The number of the details of the token.
    ///
    /// # Returns
    ///
    /// The number, which [`TokenView::details`] yields.
    pub fn details_len(&self) -> usize {
        self.ends.len() - 1
    }
}

/// The details of a [`TokenView`], in the order of the schema, borrowed from
/// the view ([`TokenView::details`]).
#[derive(Debug, Clone)]
pub struct Details<'a> {
    /// The strings of the view.
    strings: &'a str,
    /// Where the next detail starts.
    start: usize,
    /// The end of each detail not yet yielded.
    ends: std::slice::Iter<'a, usize>,
}

impl<'a> Iterator for Details<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        let end = *self.ends.next()?;
        let detail = &self.strings[self.start..end];
        self.start = end;
        Some(detail)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.ends.size_hint()
    }
}

impl ExactSizeIterator for Details<'_> {}

impl std::iter::FusedIterator for Details<'_> {}

/// Surface-only view of a [`lindera::token::Token`], for callers that do
/// not need morphological details (wakati-style use).
///
/// Unlike [`TokenView::from_token`], constructing this never touches the
/// dictionary's word details, skipping their reading and copying entirely
/// (one allocation per token, for the surface, instead of two). Byte
/// offsets are carried here so bindings can expose them later without a
/// breaking change; the current language APIs return only the surfaces.
#[derive(Debug, Clone)]
pub struct SurfaceView {
    /// The token's surface form.
    pub surface: String,
    /// Starting byte position in the original (pre-filter) text.
    pub byte_start: usize,
    /// Ending byte position (exclusive) in the original (pre-filter) text.
    pub byte_end: usize,
}

impl SurfaceView {
    /// Extracts the surface data from a `lindera` token without loading
    /// details.
    ///
    /// # Arguments
    ///
    /// * `token` - The token to consume; a borrowed surface is copied
    ///   once, an owned surface is moved.
    ///
    /// # Returns
    ///
    /// The surface-only view.
    pub fn from_token(token: Token) -> Self {
        Self {
            surface: token.surface.into_owned(),
            byte_start: token.byte_start,
            byte_end: token.byte_end,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A view of a surface and its details.
    fn view(surface: &str, details: &[&str]) -> TokenView {
        TokenView::from_strings(surface, details.iter().copied())
    }

    #[test]
    fn a_view_from_strings_takes_the_defaults() {
        let view = view("東京", &["名詞"]);
        assert_eq!(
            (
                view.byte_start,
                view.byte_end,
                view.position,
                view.position_length
            ),
            (0, 6, 0, 1)
        );
        assert_eq!((view.word_id, view.is_unknown), (0, false));
        assert!(view.dependency.is_none());
    }

    #[test]
    fn a_role_is_read_from_the_name_it_gives() {
        for role in [
            BunsetsuRole::Head,
            BunsetsuRole::Function,
            BunsetsuRole::HeadAndFunction,
            BunsetsuRole::Other,
        ] {
            assert_eq!(parse_role(role.as_str()), Ok(role));
        }
        for name in ["", "Head", "tail"] {
            let error = match parse_role(name) {
                Ok(role) => panic!("{name:?} was read as {role:?}"),
                Err(error) => error,
            };
            assert_eq!(error.kind(), crate::ErrorKind::InvalidArgument);
            assert!(error.message().contains(&format!("got {name:?}")));
        }
    }

    #[test]
    fn a_view_gives_its_surface_and_each_of_its_details() {
        // An empty detail, and details next to one another that a wrong
        // boundary would join or cut.
        let view = view("東京", &["名詞", "固有名詞", "", "*", "トウキョウ"]);
        assert_eq!(view.surface(), "東京");
        assert_eq!(
            view.details().collect::<Vec<_>>(),
            ["名詞", "固有名詞", "", "*", "トウキョウ"]
        );
        assert_eq!(view.details_len(), 5);
        assert_eq!(view.detail(0), Some("名詞"));
        assert_eq!(view.detail(1), Some("固有名詞"));
        assert_eq!(view.detail(2), Some(""));
        assert_eq!(view.detail(4), Some("トウキョウ"));
        assert_eq!(view.detail(5), None);
        assert_eq!(view.detail(usize::MAX), None);
    }

    #[test]
    fn the_details_know_how_many_are_left() {
        let view = view("a", &["x", "yy", "zzz"]);
        let mut details = view.details();
        assert_eq!(details.len(), 3);
        assert_eq!(details.next(), Some("x"));
        assert_eq!(details.len(), 2);
        assert_eq!(details.by_ref().last(), Some("zzz"));
        assert_eq!(details.len(), 0);
        assert_eq!(details.next(), None);
        assert_eq!(details.next(), None);
    }

    #[test]
    fn a_view_without_details_or_surface() {
        let empty = view("", &[]);
        assert_eq!(empty.surface(), "");
        assert_eq!(empty.details().next(), None);
        assert_eq!(empty.details().len(), 0);
        assert_eq!(empty.details_len(), 0);
        assert_eq!(empty.detail(0), None);

        let no_surface = view("", &["名詞"]);
        assert_eq!(no_surface.surface(), "");
        assert_eq!(no_surface.details().collect::<Vec<_>>(), ["名詞"]);

        let clone = view("猫", &["名詞", "*"]).clone();
        assert_eq!(clone.surface(), "猫");
        assert_eq!(clone.details().collect::<Vec<_>>(), ["名詞", "*"]);
    }
}
