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

#[cfg(feature = "serde")]
mod deserialize {
    use alloc::string::String;
    use serde::{Deserialize, Deserializer};

    // Preserve newtype names for formats that retain them, then validate
    // each decoded string through the same constructor used by the builder.
    macro_rules! validated_component {
        ($component:ident $(, $attr:meta)?) => {
            #[derive(Deserialize)]
            $(#[$attr])?
            struct $component(String);

            impl<'de> Deserialize<'de> for super::$component {
                fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                    let $component(value) = $component::deserialize(deserializer)?;
                    Self::new(value).map_err(serde::de::Error::custom)
                }
            }
        };
    }

    validated_component!(Domain);
    validated_component!(Category);
    validated_component!(Account);
    validated_component!(Part);
    validated_component!(EntityRoot, serde(transparent));
    validated_component!(SHA1Name, serde(transparent));
}
