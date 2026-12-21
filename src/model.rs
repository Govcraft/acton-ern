pub use account::Account;
pub use category::Category;
pub use domain::Domain;
pub use ern::Ern;
pub use part::Part;
pub use parts::{DEFAULT_MAX_PARTS, Parts};
pub use root::EntityRoot;
pub use sha1_name::SHA1Name;

mod account;
mod category;
mod domain;
mod ern;
mod part;
mod parts;
mod root;
mod sha1_name;

// Deserializing the string field directly would bypass validation, including
// the check that each path part represents exactly one segment.
#[cfg(feature = "serde")]
mod deserialize {
    use super::{Account, Category, Domain, EntityRoot, Part, SHA1Name};
    use alloc::string::String;
    use serde::{Deserialize, Deserializer};

    macro_rules! validated_component {
        ($component:ty) => {
            impl<'de> Deserialize<'de> for $component {
                fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                    Self::new(String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
                }
            }
        };
    }

    validated_component!(Domain);
    validated_component!(Category);
    validated_component!(Account);
    validated_component!(Part);
    validated_component!(EntityRoot);
    validated_component!(SHA1Name);
}
