# Contributing to Acton ERN

Fork [Govcraft/acton-ern](https://github.com/Govcraft/acton-ern), clone your fork
and create a branch from `main`. Run the commands below from the repository root.

## Set up a development environment

Use the current stable Rust toolchain for development. The library supports
Rust 1.87. The locked version of `proptest` requires Rust 1.88 or later.

```bash
rustup component add clippy rustfmt
rustup target add thumbv6m-none-eabi thumbv7em-none-eabi
cargo install --locked cargo-nextest
cargo install --locked --version 27.1.0 cargo-mutants
cargo check --locked --all-features
```

Use `cargo add` and `cargo remove` to change dependencies. Keep library
dependencies compatible with `no_std` and `alloc`. Enable any dependency's
`std` support through this crate's `std` feature.

## Test a change

[CI](.github/workflows/ci.yml) checks all four combinations of `std` and
`serde`. Nextest runs unit, integration and property tests. Cargo runs doctests
separately.

```bash
cargo fmt --all -- --check

check_ern_features() {
    cargo clippy --locked --all-targets "$@" -- -D warnings &&
    cargo nextest run --locked "$@" &&
    cargo test --locked --doc "$@"
}

check_ern_features
check_ern_features --all-features
check_ern_features --no-default-features
check_ern_features --no-default-features --features serde
```

Place unit tests alongside the code they exercise and integration tests in
`tests/`. Cover invalid inputs and boundary values. Aim for at least 80% test
coverage and benchmark performance-sensitive changes. Add properties to
[`tests/properties.rs`](tests/properties.rs) for invariants such as round trips,
deterministic IDs and parent-child relationships. To exercise more generated
inputs locally, increase the case count.

```bash
PROPTEST_CASES=1024 cargo nextest run --locked --all-features --test properties
```

### Check mutation coverage

```bash
cargo mutants --all-features --jobs 2
```

[The mutation configuration](.cargo/mutants.toml) enables `serde`, uses
nextest and writes results to `target/mutants.out/`. For each mutation in
`missed.txt`, check what behavior changed and add a test that detects it.

Cargo Mutants generates mutations before Cargo evaluates feature flags.
A separate `--no-default-features` run can report misses in disabled methods
such as `Ern::with_domain`, `Ern::with_category` and `Ern::with_account`.
Check those entries against `caught.txt` from the all-features run.

### Check portability

Host tests use the standard library. Check the library on bare-metal targets
both with and without pointer-width atomics to catch accidental dependencies
on `std` or `Arc`.

```bash
for target in thumbv6m-none-eabi thumbv7em-none-eabi; do
    cargo check --locked --lib --target "$target" --no-default-features
    cargo check --locked --lib --target "$target" --no-default-features --features serde
done

rustup toolchain install 1.87.0 --profile minimal
cargo +1.87.0 check --locked --lib --all-features
cargo +1.87.0 check --locked --lib --no-default-features --features serde
```

### Check documentation

Document public APIs with runnable examples and note any feature requirements.
Update the [README](README.md) and [changelog](CHANGELOG.md) for user-visible
changes. Explain how to migrate existing identifiers when behavior changes.

```bash
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --no-default-features --features serde
```

## Open a pull request

Sign each commit with `git commit -S` and use [Conventional Commits](https://www.conventionalcommits.org/).
Keep the pull request focused on one change and target `main`. Describe the
behavior, link related issues and list the checks you ran. Fix any Clippy
warnings and address review feedback before merging.

## Release process for maintainers

1. Update the version in `Cargo.toml` and `Cargo.lock`, date the changelog entry
   and check the README examples. Commit the release changes.
2. From the clean release commit, verify the package with
   `cargo +stable publish --locked --registry crates-io --package acton-ern --dry-run`.
3. When ready to publish, tag the release commit with `v` followed by the exact
   package version, for example `v4.0.0`. Pushing that tag to
   `Govcraft/acton-ern` starts [publish.yml](.github/workflows/publish.yml).
4. Watch the workflow verify the tag, run the package dry run and complete CI.
   The publish job then obtains a short-lived crates.io token and uploads the
   package. Verify the published version on [crates.io](https://crates.io/crates/acton-ern).

The crates.io Trusted Publisher uses the workflow filename `publish.yml`.
Leave the environment name blank. Only the publish job requests
`id-token: write`. No long-lived registry token is required.

## License

By contributing, you agree to license your contributions under the project's
[MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE) terms.
