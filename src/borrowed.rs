use core::cmp::Ordering;
use core::fmt;
use core::hash::{Hash, Hasher};

use mti::prelude::{TypeIdPrefix, TypeIdSuffix};

use crate::fields::Fields;
use crate::validation::Component;

/// An allocation-free diagnostic for an invalid [`ErnRef`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErnParseError {
    /// The input must start with `ern:` and contain all four fields.
    InvalidFormat,
    /// The domain is empty, too long or contains invalid characters.
    InvalidDomain,
    /// The category is empty, too long or contains invalid characters.
    InvalidCategory,
    /// The account is empty, too long or contains invalid characters.
    InvalidAccount,
    /// The root must be a complete TypeID, optionally without a prefix.
    InvalidRoot,
    /// A path segment failed validation. The index starts at zero.
    InvalidPart(usize),
}

impl fmt::Display for ErnParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFormat => f.write_str("invalid ERN format"),
            Self::InvalidDomain => f.write_str("invalid ERN domain"),
            Self::InvalidCategory => f.write_str("invalid ERN category"),
            Self::InvalidAccount => f.write_str("invalid ERN account"),
            Self::InvalidRoot => f.write_str("expected a complete TypeID as the ERN root"),
            Self::InvalidPart(index) => write!(f, "invalid ERN path segment at index {index}"),
        }
    }
}

impl core::error::Error for ErnParseError {}

// Parsing MagicTypeId or TypeIdPrefix allocates when any dependency enables
// mti/alloc. Check the prefix in place and use mti's fixed-size suffix decoder.
fn validate_root(root: &str) -> Result<(), ErnParseError> {
    let suffix = if let Some((prefix, suffix)) = root.rsplit_once('_') {
        if prefix.is_empty()
            || prefix.len() > TypeIdPrefix::MAX_LEN
            || prefix.starts_with('_')
            || prefix.ends_with('_')
            || !prefix.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
        {
            return Err(ErnParseError::InvalidRoot);
        }
        suffix
    } else {
        root
    };
    suffix
        .parse::<TypeIdSuffix>()
        .map_err(|_| ErnParseError::InvalidRoot)?;
    Ok(())
}

/// A validated ERN that borrows its entire input. Parsing, comparison, hashing
/// and path traversal require no heap, even when `std` is enabled.
///
/// The input must contain a complete TypeID. A bare name has no stable
/// identity until an ID has been assigned.
///
/// ```
/// use acton_ern::{ErnParseError, ErnRef};
/// # fn main() -> Result<(), ErnParseError> {
/// let text = "ern:fleet:devices:team:sensor_01h455vb4pex5vsknk084sn02q/zone/temp";
/// let reading = ErnRef::parse(text)?;
/// assert_eq!(reading.root(), "sensor_01h455vb4pex5vsknk084sn02q");
/// assert!(reading.parts().eq(["zone", "temp"]));
/// assert!(reading.parent().unwrap() < reading);
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct ErnRef<'a> {
    text: &'a str,
    fields: Fields<'a>,
}

impl<'a> ErnRef<'a> {
    /// Validates a complete ERN without copying the input or creating a new identifier.
    ///
    /// # Errors
    ///
    /// Returns [`ErnParseError`] for an invalid scheme, missing field, invalid
    /// component or malformed TypeID. There is no limit on the number of parts.
    pub fn parse(text: &'a str) -> Result<Self, ErnParseError> {
        let fields = Fields::split(text).ok_or(ErnParseError::InvalidFormat)?;
        Component::Domain
            .validate(fields.domain)
            .map_err(|_| ErnParseError::InvalidDomain)?;
        Component::Category
            .validate(fields.category)
            .map_err(|_| ErnParseError::InvalidCategory)?;
        Component::Account
            .validate(fields.account)
            .map_err(|_| ErnParseError::InvalidAccount)?;
        validate_root(fields.root)?;
        for (index, part) in fields.parts().enumerate() {
            Component::Part
                .validate(part)
                .map_err(|_| ErnParseError::InvalidPart(index))?;
        }
        Ok(Self { text, fields })
    }

    /// Returns the original ERN string.
    pub fn as_str(&self) -> &'a str {
        self.text
    }

    /// Returns the domain.
    pub fn domain(&self) -> &'a str {
        self.fields.domain
    }

    /// Returns the category.
    pub fn category(&self) -> &'a str {
        self.fields.category
    }

    /// Returns the account.
    pub fn account(&self) -> &'a str {
        self.fields.account
    }

    /// Returns the complete root TypeID.
    pub fn root(&self) -> &'a str {
        self.fields.root
    }

    /// Returns the TypeID prefix, or an empty string for a prefixless root.
    pub fn name(&self) -> &'a str {
        self.root()
            .rsplit_once('_')
            .map_or("", |(prefix, _)| prefix)
    }

    /// Returns the path without its leading slash, or an empty string at the root.
    pub fn path(&self) -> &'a str {
        self.fields.path.unwrap_or_default()
    }

    /// Iterates over borrowed path segments in either direction.
    pub fn parts(&self) -> impl DoubleEndedIterator<Item = &'a str> + Clone + use<'a> {
        self.fields.parts()
    }

    /// Returns the immediate parent, or `None` at the root.
    pub fn parent(&self) -> Option<Self> {
        let (text, _) = self.text.rsplit_once('/')?;
        let path = self.fields.path?.rsplit_once('/').map(|(rest, _)| rest);
        Some(Self {
            text,
            fields: Fields {
                path,
                ..self.fields
            },
        })
    }

    /// Returns whether this ERN is a strict descendant of `other`.
    pub fn is_child_of(&self, other: &Self) -> bool {
        self.text
            .strip_prefix(other.text)
            .is_some_and(|tail| tail.starts_with('/'))
    }

    // Match MagicTypeId's ordering, which puts the suffix before the prefix.
    fn key(&self) -> (&str, &str, &str, &str, &str) {
        let (prefix, suffix) = self.root().rsplit_once('_').unwrap_or(("", self.root()));
        (
            suffix,
            prefix,
            self.domain(),
            self.category(),
            self.account(),
        )
    }
}

impl<'a> TryFrom<&'a str> for ErnRef<'a> {
    type Error = ErnParseError;

    fn try_from(text: &'a str) -> Result<Self, Self::Error> {
        Self::parse(text)
    }
}

impl AsRef<str> for ErnRef<'_> {
    fn as_ref(&self) -> &str {
        self.text
    }
}

impl fmt::Display for ErnRef<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.text)
    }
}

impl PartialEq for ErnRef<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.text == other.text
    }
}

impl Eq for ErnRef<'_> {}

impl Hash for ErnRef<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.text.hash(state);
    }
}

/// Compares TypeID suffix, prefix, domain, category, account and then path
/// segments. Comparing segments individually keeps a parent before its descendants.
impl Ord for ErnRef<'_> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.key()
            .cmp(&other.key())
            .then_with(|| self.parts().cmp(other.parts()))
    }
}

impl PartialOrd for ErnRef<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for ErnRef<'_> {
    /// Serializes the complete ERN as a single string.
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.text)
    }
}

#[cfg(feature = "serde")]
impl<'de: 'a, 'a> serde::Deserialize<'de> for ErnRef<'a> {
    /// The deserializer must lend an unescaped string for the lifetime of the view.
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = <&str>::deserialize(deserializer)?;
        Self::parse(text).map_err(serde::de::Error::custom)
    }
}

#[cfg(feature = "alloc")]
mod owned {
    use super::ErnRef;
    use crate::{Ern, Part, errors::ErnError};
    use core::cmp::Ordering;

    impl TryFrom<ErnRef<'_>> for Ern {
        type Error = ErnError;

        /// Allocates an owned ERN while preserving the complete root.
        fn try_from(view: ErnRef<'_>) -> Result<Self, Self::Error> {
            view.as_str().parse()
        }
    }

    impl ErnRef<'_> {
        fn cmp_owned(&self, other: &Ern) -> Ordering {
            let key = (
                other.root().name().suffix().as_str(),
                other.name(),
                other.domain().as_str(),
                other.category().as_str(),
                other.account().as_str(),
            );
            self.key().cmp(&key).then_with(|| {
                self.parts()
                    .cmp(other.parts().into_iter().map(Part::as_str))
            })
        }
    }

    impl PartialEq<Ern> for ErnRef<'_> {
        fn eq(&self, other: &Ern) -> bool {
            self.cmp_owned(other).is_eq()
        }
    }

    impl PartialEq<ErnRef<'_>> for Ern {
        fn eq(&self, other: &ErnRef<'_>) -> bool {
            other == self
        }
    }

    impl PartialOrd<Ern> for ErnRef<'_> {
        fn partial_cmp(&self, other: &Ern) -> Option<Ordering> {
            Some(self.cmp_owned(other))
        }
    }

    impl PartialOrd<ErnRef<'_>> for Ern {
        fn partial_cmp(&self, other: &ErnRef<'_>) -> Option<Ordering> {
            Some(other.cmp_owned(self).reverse())
        }
    }
}
