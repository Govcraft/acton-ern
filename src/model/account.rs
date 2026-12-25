use alloc::borrow::Cow;
use alloc::string::String;
use core::fmt;

use crate::errors::ErnError;
use crate::validation::Component;

/// Represents an account identifier in the ERN (Entity Resource Name) system.
// The default borrows a constant, so a default `Ern` does not allocate for it.
#[derive(Eq, Debug, PartialEq, Clone, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Account(pub(crate) Cow<'static, str>);

impl AsRef<str> for Account {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl From<String> for Account {
    fn from(value: String) -> Self {
        Self(Cow::Owned(value))
    }
}

impl From<Account> for String {
    fn from(value: Account) -> Self {
        value.0.into_owned()
    }
}

impl Account {
    /// Borrows the account as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Creates a new Account with validation.
    ///
    /// # Arguments
    ///
    /// * `value` - The account value to validate and create
    ///
    /// # Validation Rules
    ///
    /// * Account cannot be empty
    /// * Account must be between 1 and 63 UTF-8 bytes
    /// * Account can only contain alphanumeric characters, hyphens, and underscores
    /// * Account cannot start or end with a hyphen or underscore
    ///
    /// # Returns
    ///
    /// * `Ok(Account)` - If validation passes
    /// * `Err(ErnError)` - If validation fails
    pub fn new(value: impl Into<String>) -> Result<Self, ErnError> {
        let value = value.into();
        Component::Account.validate_owned(&value)?;
        Ok(Self(Cow::Owned(value)))
    }

    /// Returns this owned account without copying its contents.
    pub fn into_owned(self) -> Account {
        self
    }
}

impl Default for Account {
    fn default() -> Self {
        Account(Cow::Borrowed("component"))
    }
}

impl fmt::Display for Account {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl core::str::FromStr for Account {
    type Err = ErnError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Account::new(s)
    }
}
//
// impl From<Account> for String {
//     fn from(domain: Account) -> Self {
//         domain.0
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::format;

    #[test]
    fn test_account_creation() -> anyhow::Result<()> {
        let account = Account::new("test123")?;
        assert_eq!(account.as_str(), "test123");
        Ok(())
    }

    #[test]
    fn test_account_default() {
        let account = Account::default();
        assert_eq!(account.as_str(), "component");
    }

    #[test]
    fn test_account_display() -> anyhow::Result<()> {
        let account = Account::new("example456")?;
        assert_eq!(format!("{}", account), "example456");
        Ok(())
    }

    #[test]
    fn test_account_from_str() {
        let account: Account = "test789".parse().unwrap();
        assert_eq!(account.as_str(), "test789");
    }

    #[test]
    fn test_account_equality() -> anyhow::Result<()> {
        let account1 = Account::new("test123")?;
        let account2 = Account::new("test123")?;
        let account3 = Account::new("other456")?;
        assert_eq!(account1, account2);
        assert_ne!(account1, account3);
        Ok(())
    }

    #[test]
    fn test_account_into_string() -> anyhow::Result<()> {
        let account = Account::new("test123")?;
        let string: String = account.into();
        assert_eq!(string, "test123");
        Ok(())
    }

    #[test]
    fn test_account_validation_empty() {
        let result = Account::new("");
        assert!(result.is_err());
        match result {
            Err(ErnError::ParseFailure(component, msg)) => {
                assert_eq!(component, "Account");
                assert!(msg.contains("empty"));
            }
            _ => panic!("Expected ParseFailure error for empty account"),
        }
    }

    #[test]
    fn test_account_validation_too_long() {
        let long_account = "a".repeat(64);
        let result = Account::new(long_account);
        assert!(result.is_err());
        match result {
            Err(ErnError::ParseFailure(component, msg)) => {
                assert_eq!(component, "Account");
                assert!(msg.contains("maximum of 63 bytes"));
            }
            _ => panic!("Expected ParseFailure error for too long account"),
        }
    }

    #[test]
    fn test_account_validation_invalid_chars() {
        let result = Account::new("invalid.account$");
        assert!(result.is_err());
        match result {
            Err(ErnError::ParseFailure(component, msg)) => {
                assert_eq!(component, "Account");
                assert!(msg.contains("can only contain"));
            }
            _ => panic!("Expected ParseFailure error for invalid characters"),
        }
    }

    #[test]
    fn test_account_validation_hyphen_underscore_start_end() {
        let result1 = Account::new("-invalid");
        let result2 = Account::new("invalid-");
        let result3 = Account::new("_invalid");
        let result4 = Account::new("invalid_");

        assert!(result1.is_err());
        assert!(result2.is_err());
        assert!(result3.is_err());
        assert!(result4.is_err());

        match result1 {
            Err(ErnError::ParseFailure(component, msg)) => {
                assert_eq!(component, "Account");
                assert!(msg.contains("cannot start or end with a hyphen or underscore"));
            }
            _ => panic!("Expected ParseFailure error for account starting with hyphen"),
        }
    }

    #[test]
    fn test_account_validation_valid_complex() -> anyhow::Result<()> {
        let result = Account::new("valid-account_123")?;
        assert_eq!(result.as_str(), "valid-account_123");
        Ok(())
    }
}
