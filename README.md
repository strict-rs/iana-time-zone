# iana-time-zone - get the IANA time zone for the current system

[![Crates.io](https://img.shields.io/crates/v/iana-time-zone.svg)](https://crates.io/crates/iana-time-zone)
[![Documentation](https://docs.rs/iana-time-zone/badge.svg)](https://docs.rs/iana-time-zone/)
[![Crate License](https://img.shields.io/crates/l/iana-time-zone.svg)](https://crates.io/crates/iana-time-zone)
[![build](https://github.com/strawlab/iana-time-zone/actions/workflows/rust.yml/badge.svg)](https://github.com/strawlab/iana-time-zone/actions?query=branch%3Amain)

This crate gets the IANA time zone for the current system. The IANA [tz database] is also known as tzdata, the zoneinfo database, and the Olson database.

[tz database]: https://en.wikipedia.org/wiki/Tz_database

## Use the upgrade package

Configure the `cargo-upgrade` registry and select the package in your manifest. On WebAssembly, use the same registry for `js-sys`, `wasm-bindgen`, and `wasm-bindgen-test` so the application resolves one binding provider.

```toml
[dependencies]
iana-time-zone = { version = "0.1.67", registry = "cargo-upgrade" }
```

`get_timezone` returns the system time zone name or a `GetTimezoneError`.

```rust
// Get the current time zone as a string.
let tz_str = iana_time_zone::get_timezone()?;
println!("The current time zone is: {}", tz_str);
```

Run the example to print the system time zone.

```
cargo run --example get_timezone
```

## Native lookup

Use [`iana-time-zone-native`](https://github.com/strict-rs/iana-time-zone/tree/upgrade/native) when a library needs system lookup only on native targets. It supplies the same `get_timezone` function and `GetTimezoneError` type used by this crate on those targets. Its dependency graph omits JavaScript bindings, so other dependencies can select their own binding provider. Use `iana-time-zone` for JavaScript hosts. It reads `Intl.DateTimeFormat` even when default features are disabled.

## Minimum supported Rust version

The upgrade packages use Rust 2024 and require Rust `1.100` or newer.

Updates to the MSRV are sometimes necessary due to the MSRV of dependencies.
MSRV updates will not be indicated as a breaking change to the semver version.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or
  <http://opensource.org/licenses/MIT>)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
