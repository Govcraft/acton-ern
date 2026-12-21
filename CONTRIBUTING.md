# Contributing to Acton ERN

Fork [Govcraft/acton-ern](https://github.com/Govcraft/acton-ern), clone your fork
and create a branch from `main`. Run the commands below from the repository root.

## Set up a development environment

Use the current stable Rust toolchain for development. The library supports
Rust 1.87. The locked version of `proptest` requires Rust 1.88 or later.

```bash
rustup component add clippy rustfmt
rustup target add thumbv6m-none-eabi thumbv7em-none-eabi wasm32-unknown-unknown
cargo install --locked cargo-nextest
cargo install --locked --version 27.1.0 cargo-mutants
cargo check --locked --all-features
```

Use `cargo add` and `cargo remove` to change dependencies. Keep `ErnRef` and
`ErnParseError` usable without a heap. Gate dependencies that require an
allocator behind `alloc` and platform services behind `std`. Enabling `serde`
alone must keep the library usable without an allocator.

## Test a change

[CI](.github/workflows/ci.yml) checks six builds. It tests `std`, `no_std` with
`alloc` and `no_std` without an allocator, each with and without `serde`.
Nextest runs unit, integration and property tests. Cargo runs doctests separately.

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
check_ern_features --no-default-features --features alloc
check_ern_features --no-default-features --features alloc,serde
```

Place unit tests alongside the code they exercise and integration tests in
`tests/`. Cover invalid inputs and boundary values. Aim for at least 80% test
coverage and benchmark performance-sensitive changes. Add properties to
[`tests/properties.rs`](tests/properties.rs) for invariants such as round trips,
deterministic IDs and parent-child relationships. When changing parsing or
ordering, check that `ErnRef` and `Ern` agree on complete identifiers. To
exercise more generated inputs locally, increase the case count.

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

To check owned APIs without `std`, keep the supplemental report separate.

```bash
cargo mutants --no-default-features --features alloc --jobs 2 --output target/alloc
```

Cargo Mutants generates mutations before Cargo evaluates feature flags.
The supplemental run excludes `Ern::with_domain`, `Ern::with_category` and
`Ern::with_account` from the compiled library. If those methods appear in
`target/alloc/mutants.out/missed.txt`, check them against
`target/mutants.out/caught.txt` from the all-features run.

### Check portability

Host tests use the standard library. The bare-metal checks cover targets
with and without pointer-width atomics. CI also links a program that uses
`ErnRef` without a global allocator, so a hidden heap dependency will fail
at link time. The WebAssembly check uses Node.js to run the same program
and verify that it imports nothing from the host.

```bash
for target in thumbv6m-none-eabi thumbv7em-none-eabi; do
    cargo check --locked --lib --target "$target" --no-default-features
    cargo check --locked --lib --target "$target" --no-default-features --features serde
    cargo check --locked --lib --target "$target" --no-default-features --features alloc
    cargo check --locked --lib --target "$target" --no-default-features --features alloc,serde
    cargo rustc --manifest-path tests/no-alloc/Cargo.toml --locked --release \
        --target "$target" -- -C link-arg=--entry=check_ern -C link-arg=--fatal-warnings
done

cargo build --manifest-path tests/no-alloc/Cargo.toml --locked --release --target wasm32-unknown-unknown
node tests/no-alloc/check.mjs

rustup toolchain install 1.87.0 --profile minimal
cargo +1.87.0 check --locked --lib --all-features
cargo +1.87.0 check --locked --lib --no-default-features
cargo +1.87.0 check --locked --lib --no-default-features --features serde
cargo +1.87.0 check --locked --lib --no-default-features --features alloc,serde
```

### Check documentation

Document public APIs with runnable examples and note any feature requirements.
Update the [README](README.md) and [changelog](CHANGELOG.md) for user-visible
changes. Explain how to migrate existing identifiers when behavior changes.

```bash
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --no-default-features --features serde
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --no-default-features --features alloc,serde
```

## Open a pull request

Sign each commit with `git commit -S` and use [Conventional Commits](https://www.conventionalcommits.org/).
Keep the pull request focused on one change and target `main`. Describe the
behavior, link related issues and list the checks you ran. Fix any Clippy
warnings and address review feedback before merging.

## Release process for maintainers

1. Update the package version and both lockfiles, including
   `tests/no-alloc/Cargo.lock`. Check that the fixture's dependency still
   accepts the new version. Date the changelog entry, check the README
   examples and commit the release changes.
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
