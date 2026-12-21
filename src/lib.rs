//! Entity Resource Names (ERNs) identify a resource and its position in a hierarchy.
//!
//! An [`Ern`] has the form `ern:domain:category:account:root/part/part`.
//! The root is a TypeID. The path is optional. Parse an existing identifier
//! with [`str::parse`] or build one component at a time with [`ErnBuilder`].
//!
//! ```
//! use acton_ern::prelude::*;
//! # fn main() -> Result<(), ErnError> {
//! let text = "ern:fleet:devices:team:sensor_01h455vb4pex5vsknk084sn02q";
//! let sensor: Ern = text.parse()?;
//! let reading = sensor.add_part("temperature")?;
//! assert_eq!(sensor.name(), "sensor");
//! assert_eq!(reading.parent(), Some(sensor));
//! assert_eq!(reading.to_string(), format!("{text}/temperature"));
//! # Ok(())
//! # }
//! ```
//!
//! ## Choosing a root
//!
//! * A complete TypeID, including a prefixless suffix, keeps its identity.
//! * With the default `std` feature, [`Ern::with_root`] and [`EntityRoot::new`]
//!   can also generate a fresh UUIDv7 identifier from a bare name.
//! * [`EntityRoot::new_v7`] accepts Unix milliseconds and ten bytes of caller-supplied
//!   entropy or sequence data. The caller is responsible for fresh inputs.
//! * [`SHA1Name`] derives a deterministic UUIDv5 from a name. Since version 4,
//!   it hashes the full input in the DNS namespace. To keep an older assignment,
//!   pass its stored TypeID instead of recomputing it from the original name.
//!
//! ```
//! use acton_ern::prelude::*;
//! # fn main() -> Result<(), ErnError> {
//! let report = ErnBuilder::new()
//!     .with::<Domain>("my-app")?
//!     .with::<Category>("reports")?
//!     .with::<Account>("tenant123")?
//!     .with::<SHA1Name>("report-1")?
//!     .build()?;
//! assert_eq!(report.root().as_str(), "report-1".parse::<SHA1Name>()?.as_str());
//! # Ok(())
//! # }
//! ```
//!
//! ## Using `no_std`
//!
//! Disable default features and provide a global allocator. The crate uses
//! `alloc` for owned strings, paths and shared storage. Clones use `Arc` on
//! targets with pointer-width atomics and `Rc` elsewhere.
//!
//! ```toml
//! [dependencies]
//! acton-ern = { version = "4", default-features = false }
//! ```
//!
//! Both examples above work without `std`. Requesting automatic UUIDv7
//! generation from a bare name then returns [`prelude::ErnError::IdGenerationFailure`].
//! The `Default` implementations for `Ern`, `EntityRoot` and `SHA1Name` require
//! `std`, as do `Ern::with_domain`, `Ern::with_category` and `Ern::with_account`.
//!
//! Enable the optional `serde` feature in either mode to serialize and
//! deserialize ERNs. Each component is validated during deserialization.

#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]

extern crate alloc;

// Keep the published quick start in the same test matrix as the API examples.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}

pub use borrowed::{ErnParseError, ErnRef};
pub use builder::*;
pub use model::*;
pub use parser::*;
pub use traits::*;

mod borrowed;
mod builder;
mod errors;
mod fields;
mod model;
mod parser;
mod traits;
mod validation;

pub mod prelude {
    //! The prelude module for `acton-ern`.
    //!
    //! This module re-exports essential traits and structures for easy use in your application.
    //! Import this module with `use acton_ern::prelude::*;` to get access to all the commonly used
    //! types and traits without having to import them individually.

    pub use super::borrowed::{ErnParseError, ErnRef};
    pub use super::builder::ErnBuilder;
    pub use super::errors::ErnError;
    pub use super::model::{
        Account, Category, DEFAULT_MAX_PARTS, Domain, EntityRoot, Ern, Part, Parts, SHA1Name,
    };
    pub use super::parser::ErnParser;
    pub use super::traits::*;
}
