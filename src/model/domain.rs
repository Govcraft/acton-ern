use alloc::borrow::Cow;
use alloc::string::String;
use core::fmt;

use crate::errors::ErnError;
use crate::validation::Component;

/// The namespace that groups related services in an ERN.
// The default borrows a constant, so a default `Ern` does not allocate for it.
#[derive(Eq, Debug, PartialEq, Clone, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Domain(pub(crate) Cow<'static, str>);

impl AsRef<str> for Domain {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl From<String> for Domain {
    fn from(value: String) -> Self {
        Self(Cow::Owned(value))
    }
}

impl From<Domain> for String {
    fn from(value: Domain) -> Self {
        value.0.into_owned()
    }
}

impl Domain {
    /// Borrows the domain as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns this owned domain without copying its contents.
    pub fn into_owned(self) -> Domain {
        self
    }

    /// Creates a new Domain with validation.
    ///
    /// # Arguments
    ///
    /// * `value` - The domain value to validate and create
    ///
    /// # Validation Rules
    ///
    /// * Domain cannot be empty
    /// * Domain must be between 1 and 63 UTF-8 bytes
    /// * Domain can only contain alphanumeric characters, hyphens, and dots
    /// * Domain cannot start or end with a hyphen
    ///
    /// # Returns
    ///
    /// * `Ok(Domain)` - If validation passes
    /// * `Err(ErnError)` - If validation fails
    pub fn new(value: impl Into<String>) -> Result<Self, ErnError> {
        let value = value.into();
        Component::Domain.validate_owned(&value)?;
        Ok(Self(Cow::Owned(value)))
    }
}

impl Default for Domain {
    fn default() -> Self {
        Domain(Cow::Borrowed("acton"))
    }
}

impl fmt::Display for Domain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl core::str::FromStr for Domain {
    type Err = ErnError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Domain::new(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::format;

    #[test]
    fn test_domain_creation() {
        let domain = Domain::new("test").unwrap();
        assert_eq!(domain.as_str(), "test");
    }

    #[test]
    fn test_domain_default() {
        let domain = Domain::default();
        assert_eq!(domain.as_str(), "acton");
    }

    #[test]
    fn test_domain_display() {
        let domain = Domain::new("example").unwrap();
        assert_eq!(format!("{}", domain), "example");
    }

    #[test]
    fn test_domain_from_str() {
        let domain: Domain = "test".parse().unwrap();
        assert_eq!(domain.as_str(), "test");
    }

    #[test]
    fn test_domain_equality() -> anyhow::Result<()> {
        let domain1 = Domain::new("test")?;
        let domain2 = Domain::new("test")?;
        let domain3 = Domain::new("other")?;
        assert_eq!(domain1, domain2);
        assert_ne!(domain1, domain3);
        Ok(())
    }

    #[test]
    fn test_domain_into_string() {
        let domain = Domain::new("test").unwrap();
        let string: String = domain.into();
        assert_eq!(string, "test");
    }

    #[test]
    fn test_domain_validation_empty() {
        let result = Domain::new("");
        assert!(result.is_err());
        match result {
            Err(ErnError::ParseFailure(component, msg)) => {
                assert_eq!(component, "Domain");
                assert!(msg.contains("empty"));
            }
            _ => panic!("Expected ParseFailure error for empty domain"),
        }
    }

    #[test]
    fn test_domain_validation_too_long() {
        let long_domain = "a".repeat(64);
        let result = Domain::new(long_domain);
        assert!(result.is_err());
        match result {
            Err(ErnError::ParseFailure(component, msg)) => {
                assert_eq!(component, "Domain");
                assert!(msg.contains("maximum of 63 bytes"));
            }
            _ => panic!("Expected ParseFailure error for too long domain"),
        }
    }

    #[test]
    fn test_domain_validation_invalid_chars() {
        let result = Domain::new("invalid_domain$");
        assert!(result.is_err());
        match result {
            Err(ErnError::ParseFailure(component, msg)) => {
                assert_eq!(component, "Domain");
                assert!(msg.contains("can only contain"));
            }
            _ => panic!("Expected ParseFailure error for invalid characters"),
        }
    }

    #[test]
    fn test_domain_validation_hyphen_start_end() {
        let result1 = Domain::new("-invalid");
        let result2 = Domain::new("invalid-");

        assert!(result1.is_err());
        assert!(result2.is_err());

        match result1 {
            Err(ErnError::ParseFailure(component, msg)) => {
                assert_eq!(component, "Domain");
                assert!(msg.contains("cannot start or end with a hyphen"));
            }
            _ => panic!("Expected ParseFailure error for domain starting with hyphen"),
        }
    }

    #[test]
    fn test_domain_validation_valid_complex() {
        let result = Domain::new("valid-domain.name123");
        assert!(result.is_ok());
        assert_eq!(result.unwrap().as_str(), "valid-domain.name123");
    }
}
