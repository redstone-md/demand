//! Errors of egg parsing.

use thiserror::Error;

/// Why an egg file could not be turned into an [`crate::Egg`].
#[derive(Debug, Error)]
pub enum EggError {
    /// The file is neither valid JSON nor valid YAML.
    #[error("not a JSON or YAML egg: {0}")]
    Syntax(String),
    /// `meta.version` names a format this crate does not read.
    #[error("unsupported egg format {0:?}")]
    UnsupportedFormat(String),
    /// A field is present but its content is unusable.
    #[error("invalid {field}: {reason}")]
    Invalid { field: &'static str, reason: String },
}

impl EggError {
    pub(crate) fn invalid(field: &'static str, reason: impl Into<String>) -> Self {
        Self::Invalid { field, reason: reason.into() }
    }
}
