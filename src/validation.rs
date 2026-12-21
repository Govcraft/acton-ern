//! Shared validation for both borrowed and owned components. Only the owned
//! API needs to allocate a detailed error message.

#[derive(Clone, Copy)]
pub(crate) enum Component {
    Domain,
    Category,
    Account,
    Part,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Invalid {
    Empty,
    TooLong,
    Characters,
    Edge,
    Separator,
}

impl Component {
    pub(crate) fn validate(self, text: &str) -> Result<(), Invalid> {
        if matches!(self, Self::Part) && text.contains([':', '/']) {
            return Err(Invalid::Separator);
        }
        if text.is_empty() {
            return Err(Invalid::Empty);
        }
        if text.len() > 63 {
            return Err(Invalid::TooLong);
        }

        let (punctuation, forbidden_edges): (_, &[char]) = match self {
            Self::Domain => ("-.", &['-']),
            Self::Category => ("-", &['-']),
            Self::Account => ("-_", &['-', '_']),
            Self::Part => ("-_.", &[]),
        };
        if !text
            .chars()
            .all(|c| c.is_alphanumeric() || punctuation.contains(c))
        {
            return Err(Invalid::Characters);
        }
        if text.starts_with(forbidden_edges) || text.ends_with(forbidden_edges) {
            return Err(Invalid::Edge);
        }
        Ok(())
    }

    #[cfg(feature = "alloc")]
    pub(crate) fn validate_owned(self, text: &str) -> Result<(), crate::errors::ErnError> {
        use crate::errors::ErnError;
        use alloc::format;

        self.validate(text).map_err(|problem| {
            let name = match self {
                Self::Domain => "Domain",
                Self::Category => "Category",
                Self::Account => "Account",
                Self::Part => "Part",
            };
            let reason = match problem {
                Invalid::Separator => return ErnError::InvalidPartFormat,
                Invalid::Empty => "cannot be empty".into(),
                Invalid::TooLong => {
                    format!("length exceeds maximum of 63 bytes (got {})", text.len())
                }
                Invalid::Characters => match self {
                    Self::Domain => "can only contain alphanumeric characters, hyphens, and dots",
                    Self::Category => "can only contain alphanumeric characters and hyphens",
                    Self::Account => {
                        "can only contain alphanumeric characters, hyphens, and underscores"
                    }
                    Self::Part => {
                        "can only contain alphanumeric characters, hyphens, underscores, and dots"
                    }
                }
                .into(),
                Invalid::Edge => match self {
                    Self::Account => "cannot start or end with a hyphen or underscore",
                    _ => "cannot start or end with a hyphen",
                }
                .into(),
            };
            ErnError::ParseFailure(name, reason)
        })
    }
}
