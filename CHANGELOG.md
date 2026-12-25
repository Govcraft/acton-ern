# Changelog

All notable changes to the Acton ERN project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Breaking changes

- `Domain`, `Category` and `Account` implement `AsRef<str>` in place of
  `AsRef<String>`. Call `as_str()` or `as_ref()` for a string slice. Converting
  to and from `String` is unchanged.

### Changed

- `Domain::default()`, `Category::default()` and `Account::default()` no longer
  allocate, and neither does cloning them. An `Ern` built with the three
  defaults makes three fewer allocations.

## [4.0.0] - 2026-12-20

### Breaking changes

- `SHA1Name` now derives UUIDv5 from the full UTF-8 input in the DNS namespace.
  Earlier versions hashed an empty name, so `report-1` and `report-2` produced
  the same identifier. To keep existing identities, load the complete stored
  TypeID or parse the stored ERN. Recomputing a root from a bare name changes
  the ID. Update any stored references together if you choose to regenerate IDs.
- The library requires Rust 1.87 and uses `mti` 2. Update direct dependencies
  on `mti` if you use its `MagicTypeId` or `MagicTypeIdError` types with Acton ERN.
  The default root is now a valid UUIDv7 TypeID without a prefix. Its name is
  empty, and its full identifier survives parsing and composition.
- Disabling default features now selects `no_std` without an allocator.
  Enable `alloc` to keep using `Ern`, `ErnBuilder` and owned components.
  The default `std` feature includes `alloc`.
- Automatic UUIDv7 generation from a bare name requires `std`. So do `Default`
  for `Ern`, `EntityRoot` and `SHA1Name`, and the `Ern::with_domain`,
  `Ern::with_category` and `Ern::with_account` constructors.

### Added

- `ErnRef` parses, compares, hashes and navigates names directly in a borrowed
  string without heap allocation. `ErnRef::parse` and `TryFrom<&str>` require
  a complete TypeID and return `ErnParseError` for invalid input.
- The optional `serde` feature supports borrowed names as strings without
  `alloc` when the deserializer can lend the input. Owned ERNs retain their
  structured representation.
- With `alloc` or `std`, compare borrowed and owned ERNs directly or convert
  a view to an owned value with `Ern::try_from(view)`. Clones of `Ern` share
  data through `Arc` on targets with pointer-width atomics and `Rc` elsewhere.
  On `Rc` targets, `Ern` is neither `Send` nor `Sync`.
- `EntityRoot::new_v7` accepts a TypeID prefix, Unix milliseconds and ten bytes
  of caller-supplied entropy or sequence data with either `alloc` or `std`.
- `Ern` implements `FromStr`. Use `text.parse::<Ern>()` to create an owned ERN.
- Property and mutation tests cover root generation, hierarchy, parsing and
  validation. Allocation tests check that borrowed operations use no heap.
  CI checks the minimum Rust version and links a program without an allocator
  on two bare-metal targets.

### Fixed

- Ordered collections keep distinct ERNs that share a root. Ordering now uses
  domain, category, account and path to break ties, consistent with equality.
- Serde deserialization applies constructor validation. Invalid data that
  previously bypassed validation, such as an empty domain or a path segment
  containing `/`, now returns an error.
- Formats that preserve Serde type names can read back the `Ern` structure
  and named components written by the serializer.
- Length errors now report the UTF-8 byte limits the constructors enforce.

### Changed

- Parsing, building and formatting ERNs allocate fewer temporary strings.
- The crate uses `core::error::Error` and a direct `Parts` constructor, removing
  the `thiserror` and `derive-new` dependencies.
- Matching version tags now publish through crates.io Trusted Publishing
  after the package dry run and CI pass.

## [1.0.0]

### Added
- Serialization/deserialization support via optional `serde` feature

### Changed
- Improved error handling with more specific error types
- Enhanced validation rules for ERN components
- Refactored internal structure for better maintainability
- Updated documentation with more examples and use cases

### Fixed
- Resolved issues with parsing complex ERNs
- Fixed edge cases in validation logic
- Addressed performance bottlenecks in builder pattern

## [0.9.0] - 2025-05-07

### Added
- Initial pre-release version
- Core ERN component models (Domain, Category, Account, Root, Part)
- Basic validation rules
- Error handling framework
- ERN builder implementation
- ERN parser implementation
- Support for different ID types (SHA1Name, Timestamp, UnixTime)
- Methods for adding parts, changing roots
- Parent-child relationship checking
- ERN combination operations
- Feature flags for optional components
- Comprehensive test suite
- Documentation and examples

### Changed
- Migrated from alpha version (2.1.1-alpha) to pre-release versioning (0.9.0)
- Restructured codebase for better organization
- Updated dependencies to latest versions
- Improved API ergonomics

## [2.1.1-alpha] - Previous Version

Initial alpha release with basic functionality.
