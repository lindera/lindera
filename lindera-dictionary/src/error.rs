use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
pub enum LinderaErrorKind {
    Args,
    Content,
    Decode,
    Deserialize,
    Io,
    Parse,
    Serialize,
    NotFound,
    Build,
    Dictionary,
    Mode,
    FeatureDisabled,
}

impl LinderaErrorKind {
    pub fn with_error<E>(self, source: E) -> LinderaError
    where
        anyhow::Error: From<E>,
    {
        LinderaError {
            kind: self,
            source: From::from(source),
        }
    }
}

#[derive(thiserror::Error, Debug)]
#[error("LinderaError(kind={kind:?}, source={source})")]
pub struct LinderaError {
    pub kind: LinderaErrorKind,
    #[source]
    source: anyhow::Error,
}

impl LinderaError {
    pub fn add_context<C>(self, ctx: C) -> Self
    where
        C: fmt::Display + Send + Sync + 'static,
    {
        LinderaError {
            kind: self.kind,
            source: self.source.context(ctx),
        }
    }

    pub fn kind(&self) -> LinderaErrorKind {
        self.kind
    }
}

/// Builds the error for a file of a built dictionary that does not hold what
/// it should, such as one that a download or a copy left cut.
///
/// # Arguments
///
/// * `name` - The name of the file, such as `dict.vals`. The message starts
///   with it.
/// * `detail` - What is wrong with the file, as a clause about "it".
///
/// # Returns
///
/// An error of the kind [`LinderaErrorKind::Deserialize`].
pub(crate) fn damaged_file(name: &str, detail: impl fmt::Display) -> LinderaError {
    LinderaErrorKind::Deserialize.with_error(anyhow::anyhow!("{name} is cut or damaged: {detail}"))
}
