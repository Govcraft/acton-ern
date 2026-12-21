use alloc::format;
use alloc::string::{String, ToString};
use core::fmt;
use core::hash::Hash;

use derive_more::{AsRef, From, Into};
use mti::prelude::*;

use crate::errors::ErnError;

#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Represents the root component in an Entity Resource Name (ERN).
///
/// A complete TypeID is always preserved, including when parsing or deserializing
/// an ERN. With the default `std` feature, a bare name gets a fresh UUIDv7 suffix.
/// Without `std`, supply a complete ID or use [`EntityRoot::new_v7`] with your
/// own clock and entropy. For deterministic roots, use [`crate::SHA1Name`].
#[derive(AsRef, From, Into, Eq, Debug, PartialEq, Clone, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "std", derive(Default))]
pub struct EntityRoot {
    /// The unique identifier for this root entity, generated using the `mti` crate's
    /// `MagicTypeId` type.
    name: MagicTypeId,
}

impl EntityRoot {
    /// Builds a UUIDv7 root from a TypeID prefix, Unix milliseconds and ten bytes
    /// of entropy or sequence data. This works without `std`.
    ///
    /// The caller supplies fresh inputs and controls ordering within a millisecond.
    /// The UUID version and variant replace the high four bits of byte 0 and the
    /// high two bits of byte 2.
    ///
    /// # Errors
    ///
    /// Returns an error if the timestamp exceeds 48 bits or the prefix is invalid.
    /// A prefix must have 1 to 63 lowercase ASCII letters or internal underscores.
    ///
    /// # Example
    ///
    /// ```
    /// # use acton_ern::prelude::*;
    /// # fn main() -> Result<(), ErnError> {
    /// // Fixed inputs for this example only.
    /// let root = EntityRoot::new_v7("sensor", 1_645_557_742_000, &[0x42; 10])?;
    /// let ern = Ern::new(Domain::default(), Category::default(), Account::default(),
    ///                    root, Parts::default());
    /// assert_eq!(ern.name(), "sensor");
    /// # Ok(())
    /// # }
    /// ```
    pub fn new_v7(
        prefix: &str,
        unix_millis: u64,
        random_bytes: &[u8; 10],
    ) -> Result<Self, ErnError> {
        let suffix = TypeIdSuffix::try_new_v7(unix_millis, random_bytes)
            .map_err(|error| ErnError::IdGenerationFailure(error.to_string()))?;
        Ok(Self::from(
            prefix.try_create_type_id_with_suffix::<V7>(suffix)?,
        ))
    }

    /// Returns a reference to the underlying `MagicTypeId`.
    ///
    /// This is useful when you need to access the raw identifier for
    /// comparison or sorting operations.
    ///
    /// # Example
    ///
    /// ```
    /// # use acton_ern::prelude::*;
    /// # fn example() -> Result<(), ErnError> {
    /// let root1 = EntityRoot::new("resource1".to_string())?;
    /// let root2 = EntityRoot::new("resource2".to_string())?;
    ///
    /// // Compare roots by their MagicTypeId
    /// let comparison = root1.name().cmp(root2.name());
    /// # Ok(())
    /// # }
    /// ```
    pub fn name(&self) -> &MagicTypeId {
        &self.name
    }

    /// Returns the string representation of this root's identifier.
    ///
    /// # Example
    ///
    /// ```
    /// # use acton_ern::prelude::*;
    /// # fn example() -> Result<(), ErnError> {
    /// let root = EntityRoot::new("profile".to_string())?;
    /// let id_str = root.as_str();
    ///
    /// // The string will contain the original name followed by a timestamp-based suffix
    /// assert!(id_str.starts_with("profile_"));
    /// # Ok(())
    /// # }
    /// ```
    pub fn as_str(&self) -> &str {
        &self.name
    }

    /// Returns the human-readable name of this root, without the generated suffix.
    ///
    /// Where [`as_str`](Self::as_str) yields the full identifier (`worker_01h455vb4pex…`),
    /// this yields just the name it was created from (`worker`). That name is stable across
    /// roots minted from the same input, which makes it the right value to derive a
    /// deterministic child path from:
    ///
    /// ```
    /// # use acton_ern::prelude::*;
    /// # fn example() -> Result<(), ErnError> {
    /// let parent = Ern::with_root("pool")?;
    /// let requested = Ern::with_root("worker")?;
    ///
    /// // Same child every time, regardless of when `requested` was minted
    /// let child = parent.add_part(requested.name())?;
    /// assert_eq!(child, parent.add_part(requested.name())?);
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// Returns an empty string for a root that carries no prefix, such as one built from a
    /// bare suffix or the default root available with `std`.
    ///
    /// # Example
    ///
    /// ```
    /// # use acton_ern::prelude::*;
    /// # fn example() -> Result<(), ErnError> {
    /// let root = EntityRoot::new("profile".to_string())?;
    ///
    /// assert_eq!(root.name_str(), "profile");
    /// assert!(root.as_str().starts_with("profile_"));
    /// # Ok(())
    /// # }
    /// ```
    pub fn name_str(&self) -> &str {
        self.name.prefix().as_str()
    }

    /// Creates a new `EntityRoot` with the given value.
    ///
    /// A complete TypeID is preserved. A bare name requests automatic UUIDv7
    /// generation, which requires the `std` feature.
    ///
    /// # Errors
    ///
    /// Empty strings and values longer than 255 bytes are invalid. Without
    /// `std`, a bare name returns [`ErnError::IdGenerationFailure`].
    ///
    /// # Example
    ///
    /// ```
    /// # use acton_ern::prelude::*;
    /// # fn example() -> Result<(), ErnError> {
    /// let root = EntityRoot::new("profile".to_string())?;
    ///
    /// // The ID will contain the original name followed by a timestamp-based suffix
    /// assert!(root.to_string().starts_with("profile_"));
    ///
    /// // Re-creating from a formed identifier preserves it
    /// let same = EntityRoot::new(root.to_string())?;
    /// assert_eq!(root, same);
    /// # Ok(())
    /// # }
    /// ```
    pub fn new(value: String) -> Result<Self, ErnError> {
        value.parse()
    }
}

impl fmt::Display for EntityRoot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let id = &self.name;
        write!(f, "{id}")
    }
}

/// Implementation of `FromStr` for `EntityRoot` to create an entity root from a string.
impl core::str::FromStr for EntityRoot {
    type Err = ErnError;

    /// Accepts the same inputs as [`EntityRoot::new`].
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // Check if empty
        if s.is_empty() {
            return Err(ErnError::ParseFailure(
                "EntityRoot",
                "cannot be empty".to_string(),
            ));
        }

        // Check length
        if s.len() > 255 {
            return Err(ErnError::ParseFailure(
                "EntityRoot",
                format!("length exceeds maximum of 255 characters (got {})", s.len()),
            ));
        }

        if let Ok(name) = s.parse::<MagicTypeId>() {
            return Ok(Self::from(name));
        }

        #[cfg(feature = "std")]
        {
            Ok(Self::from(s.create_type_id::<V7>()))
        }
        #[cfg(not(feature = "std"))]
        {
            Err(ErnError::IdGenerationFailure(
                "automatic UUIDv7 generation requires std. Supply a complete TypeID or use EntityRoot::new_v7".into(),
            ))
        }
    }
}

#[cfg(feature = "serde")]
impl Serialize for EntityRoot {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        // Serialize the MagicTypeId as a string
        serializer.serialize_str(self.name.as_ref())
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for EntityRoot {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        // Deserialize as a string, then create a new EntityRoot
        let s = String::deserialize(deserializer)?;
        EntityRoot::new(s).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::str::FromStr;

    #[test]
    fn supplied_v7_inputs_determine_identity_and_order() -> Result<(), ErnError> {
        let first = EntityRoot::new_v7("sensor", 41, &[0xff; 10])?;
        let second = EntityRoot::new_v7("sensor", 42, &[0; 10])?;

        assert_eq!(first.name_str(), "sensor");
        assert_eq!(
            first.name().suffix().to_uuid().get_version(),
            Some(Version::SortRand)
        );
        assert_eq!(first, EntityRoot::new_v7("sensor", 41, &[0xff; 10])?);
        assert_ne!(first, EntityRoot::new_v7("sensor", 41, &[0; 10])?);
        assert!(first < second);
        assert_eq!(first, first.as_str().parse()?);
        Ok(())
    }

    #[test]
    fn supplied_v7_inputs_are_validated() {
        assert!(EntityRoot::new_v7("sensor", (1 << 48) - 1, &[0; 10]).is_ok());
        assert!(matches!(
            EntityRoot::new_v7("sensor", 1 << 48, &[0; 10]),
            Err(ErnError::IdGenerationFailure(_))
        ));
        assert!(matches!(
            EntityRoot::new_v7("bad prefix", 0, &[0; 10]),
            Err(ErnError::EntityRootError(_))
        ));
    }

    #[test]
    fn test_entity_root_creation() -> anyhow::Result<()> {
        let root = EntityRoot::new("test_01h455vb4pex5vsknk084sn02q".to_string())?;
        assert!(!root.to_string().is_empty());
        Ok(())
    }

    #[cfg(feature = "std")]
    #[test]
    fn test_entity_root_uniqueness() -> anyhow::Result<()> {
        // EntityRoot should generate different IDs for the same input (non-deterministic)
        let root1 = EntityRoot::new("same-content".to_string())?;
        let root2 = EntityRoot::new("same-content".to_string())?;

        // The string representations should be different
        assert_ne!(root1.to_string(), root2.to_string());
        Ok(())
    }

    #[test]
    fn test_entity_root_from_str() -> anyhow::Result<()> {
        let root = EntityRoot::from_str("01h455vb4pex5vsknk084sn02q")?;
        assert!(!root.to_string().is_empty());
        Ok(())
    }

    #[test]
    fn test_entity_root_validation_empty() {
        let result = EntityRoot::new("".to_string());
        assert!(result.is_err());
        match result {
            Err(ErnError::ParseFailure(component, msg)) => {
                assert_eq!(component, "EntityRoot");
                assert!(msg.contains("empty"));
            }
            _ => panic!("Expected ParseFailure error for empty EntityRoot"),
        }
    }

    #[test]
    fn test_entity_root_validation_too_long() {
        let long_value = "a".repeat(256);
        let result = EntityRoot::new(long_value);
        assert!(result.is_err());
        match result {
            Err(ErnError::ParseFailure(component, msg)) => {
                assert_eq!(component, "EntityRoot");
                assert!(msg.contains("length exceeds maximum"));
            }
            _ => panic!("Expected ParseFailure error for too long EntityRoot"),
        }
    }

    #[test]
    fn test_entity_root_preserves_formed_identifier() -> anyhow::Result<()> {
        // Re-reading a root's own string representation must reproduce it exactly,
        // rather than folding the suffix into the prefix and minting a new one.
        let root = EntityRoot::new_v7("pool", 42, &[0; 10])?;
        let reread = EntityRoot::from_str(root.as_str())?;

        assert_eq!(root, reread);
        assert_eq!(root.to_string(), reread.to_string());
        Ok(())
    }

    #[test]
    fn test_entity_root_parsing_is_idempotent() -> anyhow::Result<()> {
        // Repeated round trips must converge, not accumulate prefix garbage.
        let mut root = EntityRoot::new_v7("pool", 42, &[0; 10])?;
        let expected = root.to_string();

        for _ in 0..5 {
            root = EntityRoot::from_str(root.as_str())?;
            assert_eq!(root.to_string(), expected);
        }
        Ok(())
    }

    #[cfg(feature = "std")]
    #[test]
    fn test_entity_root_bare_name_still_mints() -> anyhow::Result<()> {
        // A name that merely contains an underscore is not a formed identifier.
        let root1 = EntityRoot::from_str("root_a")?;
        let root2 = EntityRoot::from_str("root_a")?;

        assert_ne!(root1, root2);
        assert!(root1.as_str().starts_with("root_a_"));
        Ok(())
    }

    #[test]
    fn test_entity_root_from_str_validation() {
        let result = EntityRoot::from_str("");
        assert!(result.is_err());
        match result {
            Err(ErnError::ParseFailure(component, msg)) => {
                assert_eq!(component, "EntityRoot");
                assert!(msg.contains("empty"));
            }
            _ => panic!("Expected ParseFailure error for empty EntityRoot from_str"),
        }
    }
}
