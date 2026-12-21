use alloc::string::String;
use core::convert::Infallible;
use core::error::Error;
use core::fmt;
use mti::prelude::MagicTypeIdError;

/// Errors returned when building, parsing or modifying an ERN.
#[derive(Debug, PartialEq)]
pub enum ErnError {
    /// A component failed validation. The fields identify the component and the reason.
    ParseFailure(&'static str, String),

    /// A part starts with `:` or contains `/`.
    IllegalPartFormat,

    /// The builder received an invalid component prefix.
    InvalidPrefix(String),

    /// The builder received an unexpected part.
    UnexpectedPart(String),

    /// A path segment contains a reserved separator.
    InvalidPartFormat,

    /// The requested identifier could not be generated.
    IdGenerationFailure(String),

    /// A required component is missing.
    MissingPart(String),

    /// The input has an invalid scheme or lacks a required field.
    InvalidFormat,

    /// Reserved for conversions from [`Infallible`].
    InfallibleError,

    /// The underlying TypeID library rejected the root.
    EntityRootError(MagicTypeIdError),
}

impl fmt::Display for ErnError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ParseFailure(component, reason) => {
                write!(f, "Failed to parse {component}: {reason}")
            }
            Self::IllegalPartFormat => {
                f.write_str("Part has invalid format (starts with ':' or contains '/')")
            }
            Self::InvalidPrefix(prefix) => write!(f, "Builder Error - Invalid prefix: {prefix}"),
            Self::UnexpectedPart(part) => write!(f, "Builder Error - Unexpected part: {part}"),
            Self::InvalidPartFormat => f.write_str("Builder Error - Part has invalid format"),
            Self::IdGenerationFailure(reason) => {
                write!(f, "Root Error - Generating an Id failed: {reason}")
            }
            Self::MissingPart(part) => write!(f, "Builder Error - Missing required part: {part}"),
            Self::InvalidFormat => f.write_str("ERN has invalid format"),
            Self::InfallibleError => f.write_str("Infallible error"),
            Self::EntityRootError(error) => write!(f, "Entity Root Error: {error}"),
        }
    }
}

impl Error for ErnError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::EntityRootError(error) => Some(error),
            _ => None,
        }
    }
}

impl From<MagicTypeIdError> for ErnError {
    fn from(error: MagicTypeIdError) -> Self {
        Self::EntityRootError(error)
    }
}

impl From<Infallible> for ErnError {
    fn from(value: Infallible) -> Self {
        match value {}
    }
}
