# Acton ERN (Entity Resource Name)

[![Crates.io](https://img.shields.io/crates/v/acton-ern.svg)](https://crates.io/crates/acton-ern)
[![Documentation](https://docs.rs/acton-ern/badge.svg)](https://docs.rs/acton-ern)
[![License](https://img.shields.io/badge/license-MIT%2FApache--2.0-blue.svg)](#license)
[![Rust](https://img.shields.io/badge/rust-1.87%2B-orange.svg)](https://www.rust-lang.org/)

Acton ERN gives a resource a typed identifier that you can store, parse and extend
with a path. Each name includes a domain, category, account and root TypeID.
The optional path identifies a resource beneath that root.

```text
ern:my-app:users:tenant123:profile_01h455vb4pex5vsknk084sn02q/settings
```

Acton ERN 4 requires Rust 1.87 or later. Use `ErnRef` to inspect an identifier
while its input is available. Use `Ern` to build a new name, extend its path
or keep it after the input buffer goes out of scope.

## Parse and compare without a heap

`ErnRef<'a>` borrows the original `&'a str` in every build. Disable default
features to use the crate on a `no_std` target without an allocator.

```toml
[dependencies]
acton-ern = { version = "4", default-features = false }
```

```rust
use acton_ern::{ErnParseError, ErnRef};

fn main() -> Result<(), ErnParseError> {
    let base = "ern:my-app:users:tenant123:profile_01h455vb4pex5vsknk084sn02q";
    let profile = ErnRef::parse(base)?;
    let text = "ern:my-app:users:tenant123:profile_01h455vb4pex5vsknk084sn02q/settings";
    let settings = ErnRef::try_from(text)?;

    assert_eq!(settings.as_str(), text);
    assert_eq!(settings.account(), "tenant123");
    assert_eq!(settings.name(), "profile");
    assert_eq!(settings.path(), "settings");
    assert!(settings.parts().eq(["settings"]));
    assert!(settings.is_child_of(&profile));
    assert!(profile < settings);
    assert_eq!(settings.parent(), Some(profile));
    Ok(())
}
```

The root must be a complete TypeID, either a prefix and suffix or a suffix
alone. A bare name such as `profile` returns `ErnParseError::InvalidRoot`
even with `std`.
Parsing, errors, comparison, hashing and walking the path require no heap.
`domain()`, `category()`, `account()`, `root()`, `name()` and `path()` borrow
slices of the input. `parts()` yields one segment at a time. `Display` writes
the full ERN to a formatter.

Sorting compares the root suffix first, then the prefix, domain, category,
account and finally the path segment by segment. This keeps a parent before
its descendants and distinguishes resources that share a root.

## Build and parse an owned ERN

The default `std` feature includes `alloc` and supports automatic UUIDv7
generation.

```toml
[dependencies]
acton-ern = "4"
```

Start with an existing profile ID. Adding a path leaves the original ERN intact.

```rust
use acton_ern::prelude::*;

fn main() -> Result<(), ErnError> {
    let profile = ErnBuilder::new()
        .with::<Domain>("my-app")?
        .with::<Category>("users")?
        .with::<Account>("tenant123")?
        .with::<EntityRoot>("profile_01h455vb4pex5vsknk084sn02q")?
        .build()?;

    let settings = profile.add_part("settings")?;
    assert!(settings.is_child_of(&profile));
    assert_eq!(settings.parent(), Some(profile));

    let text = "ern:my-app:users:tenant123:profile_01h455vb4pex5vsknk084sn02q/settings";
    let parsed: Ern = text.parse()?;
    assert_eq!(parsed, settings);
    assert_eq!(parsed.account().as_str(), "tenant123");
    assert_eq!(parsed.name(), "profile");
    assert_eq!(parsed.to_string(), text);
    Ok(())
}
```

`add_part` allows up to ten path segments. Use `add_part_with_limit` to choose
a different maximum. Parsing accepts paths of any depth.

You can compare an `ErnRef` directly with an `Ern`. To keep the identifier
after releasing the input buffer, convert it with `Ern::try_from(view)?`.

## Choose a root

| Goal | What to pass to the builder | Requires `std` |
| --- | --- | --- |
| Keep an existing ID | `.with::<EntityRoot>(stored_id)?` with the complete TypeID | No |
| Generate a fresh, time-ordered UUIDv7 | `.with::<EntityRoot>("profile")?` | Yes |
| Use your own clock and entropy | `.with::<EntityRoot>(root.as_str())?` after `EntityRoot::new_v7` | No |
| Derive a repeatable UUIDv5 from a name | `.with::<SHA1Name>("report-1")?` | No |

Store `ern.root().as_str()` to keep the complete TypeID or `ern.to_string()` to
keep the full ERN. `ern.name()` returns only the prefix, which can be empty.
Both root types preserve a complete TypeID when given one.

## Own ERNs without the standard library

Enable `alloc` and supply an allocator to use `Ern`, the builder and owned
components on a `no_std` target.

```toml
[dependencies]
acton-ern = { version = "4", default-features = false, features = ["alloc"] }
```

A bare name passed to `EntityRoot` requests automatic UUIDv7 generation.
Without `std`, this returns `ErnError::IdGenerationFailure`. To create a fresh
root on a device, supply Unix time in milliseconds and ten bytes of fresh
entropy or sequence data. The caller controls ordering within a millisecond.

```rust
use acton_ern::prelude::*;

fn main() -> Result<(), ErnError> {
    // Fixed inputs for this example. Use fresh values on the device.
    let root = EntityRoot::new_v7("sensor", 1_645_557_742_000, &[0x42; 10])?;
    let sensor = Ern::new(
        Domain::new("factory")?,
        Category::new("telemetry")?,
        Account::new("plant-1")?,
        root,
        Parts::default(),
    );
    assert_eq!(sensor.name(), "sensor");
    Ok(())
}
```

Clones of `Ern` share data through `Arc` on targets with pointer-width atomics.
Other targets use `Rc`, so `Ern` is neither `Send` nor `Sync` there.

## Enable Serde

The optional `serde` feature works in every build. Pick the representation
that matches the data you exchange.

- `ErnRef` serializes as a single string. Its deserializer must lend the input
  string, such as an unescaped string in a JSON buffer. This works without
  `alloc` when the format also supports it.
- `Ern` serializes as a struct with `domain`, `category`, `account`, `root` and
  `parts` fields. Deserialization validates each component.

For borrowed names alone, use the configuration below. For owned names on
`no_std`, use `features = ["alloc", "serde"]`. With `std`, omit
`default-features = false`.

```toml
[dependencies]
acton-ern = { version = "4", default-features = false, features = ["serde"] }
```

## Upgrade from 3.x

**Keep stored IDs when migrating.** Version 3 hashed an empty name when
creating a UUIDv5. Version 4 hashes the full UTF-8 name in the DNS namespace.
Names such as `report-1` and `report-2` now have distinct IDs even though they
share a prefix. Recomputing an ID from a bare name changes it.

```rust
use acton_ern::prelude::*;

fn main() -> Result<(), ErnError> {
    let stored = "report_2eqm10h0s8bnmrrh7ca29sr2b7";
    assert_eq!(stored.parse::<SHA1Name>()?.as_str(), stored);

    let first: SHA1Name = "report-1".parse()?;
    let second: SHA1Name = "report-2".parse()?;
    assert_ne!(first, second);
    assert_ne!(first.as_str(), stored);
    Ok(())
}
```

If your manifest already disables default features, enable `alloc` to keep
using `Ern` and `ErnBuilder`, or restore the defaults for automatic UUIDv7
generation. If you use `mti` types directly with Acton ERN, update to `mti` 2.
The [4.0.0 changelog](CHANGELOG.md) covers the new default root, `std`-only
constructors, stricter deserialization and ordering changes.

See the [API documentation](https://docs.rs/acton-ern) for the full interface
and the [contributing guide](CONTRIBUTING.md) to run the test suite.

## License

Choose either the [Apache License, Version 2.0](LICENSE-APACHE) or the
[MIT license](LICENSE-MIT).

## Acknowledgments

Thank you to the Acton Framework team and everyone who has contributed to this project.

## Sponsor

Govcraft is a one-person shop. I build these tools without corporate backing or
investors. If this project helps you, [sponsoring](https://github.com/sponsors/Govcraft)
keeps the work going.

[![Sponsor on GitHub](https://img.shields.io/badge/Sponsor-%E2%9D%A4-%23db61a2?logo=GitHub)](https://github.com/sponsors/Govcraft)
