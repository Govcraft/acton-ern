//! Entity Resource Names (ERNs) identify a resource and its position in a hierarchy.
//!
//! In `ern:domain:category:account:root/part/part`, the root is a TypeID and
//! the path is optional. [`ErnRef`] validates and borrows an existing name.
//! It needs no heap, clock or random number generator.
//!
//! ```
//! use acton_ern::prelude::*;
//! # fn main() -> Result<(), ErnParseError> {
//! let sensor = ErnRef::parse("ern:fleet:devices:team:sensor_01h455vb4pex5vsknk084sn02q")?;
//! let reading = ErnRef::parse("ern:fleet:devices:team:sensor_01h455vb4pex5vsknk084sn02q/temp")?;
//! assert_eq!(sensor.name(), "sensor");
//! assert_eq!(reading.parent(), Some(sensor));
//! assert!(reading.is_child_of(&sensor));
//! assert!(sensor < reading);
//! # Ok(())
//! # }
//! ```
//!
//! ## Feature selection
//!
//! For a `no_std` application without a global allocator, disable default features.
//!
//! ```toml
//! [dependencies]
//! acton-ern = { version = "4", default-features = false }
//! ```
//!
//! * With no features, use [`ErnRef::parse`] or [`ErnRef::try_from`] on a complete
//!   ERN. A bare root is rejected in every build. Comparison, hashing, path
//!   traversal and errors are allocation-free.
//! * Add `alloc` for the owned `Ern`, `ErnBuilder` and `ErnParser` APIs. The
//!   application supplies the allocator. Clones use `Arc` on targets with
//!   pointer-width atomics and `Rc` elsewhere. Use `Ern::try_from(view)` to
//!   keep a borrowed identifier after the original buffer is released.
//! * The default `std` feature includes `alloc` and automatic UUIDv7 generation.
//! * The optional `serde` feature works in every build. `ErnRef` serializes as
//!   a string and deserializes from a borrowed string. `Ern` uses a struct
//!   with validated components.
//!
//! ## Choosing an owned root
//!
//! * A complete TypeID, including a prefixless suffix, keeps its identity.
//! * `EntityRoot::new_v7` accepts Unix milliseconds and ten bytes of caller-supplied
//!   entropy or sequence data. The caller is responsible for fresh inputs.
//! * `SHA1Name` derives a deterministic UUIDv5. Since version 4, it hashes the
//!   full UTF-8 input in the DNS namespace. Pass the stored TypeID to keep an
//!   older assignment.
//! * With `std`, `Ern::with_root` and `EntityRoot::new` can generate a fresh
//!   UUIDv7 identifier from a bare name. Without `std`, a bare name returns
//!   `ErnError::IdGenerationFailure`. The `Default` implementations for `Ern`,
//!   `EntityRoot` and `SHA1Name` require `std`, as do `Ern::with_domain`,
//!   `Ern::with_category` and `Ern::with_account`.

#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]

#[cfg(feature = "alloc")]
extern crate alloc;

// Keep the published quick start in the same test matrix as the API examples.
#[cfg(all(doctest, feature = "alloc"))]
#[doc = include_str!("../README.md")]
mod readme {}

pub use borrowed::{ErnParseError, ErnRef};
#[cfg(feature = "alloc")]
pub use builder::*;
#[cfg(feature = "alloc")]
pub use model::*;
#[cfg(feature = "alloc")]
pub use parser::*;
#[cfg(feature = "alloc")]
pub use traits::*;

mod borrowed;
#[cfg(feature = "alloc")]
mod builder;
#[cfg(feature = "alloc")]
mod errors;
mod fields;
#[cfg(feature = "alloc")]
mod model;
#[cfg(feature = "alloc")]
mod parser;
#[cfg(feature = "alloc")]
mod traits;
mod validation;

/// Import the ERN types available in this build.
pub mod prelude {
    pub use super::{ErnParseError, ErnRef};

    #[cfg(feature = "alloc")]
    pub use super::{
        Account, Category, DEFAULT_MAX_PARTS, Domain, EntityRoot, Ern, ErnBuilder, ErnComponent,
        ErnParser, Part, Parts, SHA1Name, errors::ErnError,
    };
}
