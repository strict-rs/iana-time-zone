# Native IANA time zone lookup

Use `iana-time-zone-native` when the system provides the time zone. The package has no JavaScript binding dependencies.

```toml
[target.'cfg(unix)'.dependencies]
iana-time-zone-native = { version = "0.1.0", registry = "cargo-upgrade", features = ["fallback"] }
```

Call `iana_time_zone_native::get_timezone()` to obtain a `Result<String, GetTimezoneError>`. A failed read retains its original I/O error. Unsupported targets require `fallback` and return `GetTimezoneError::OsError`. For a JavaScript host, use `iana-time-zone` to read the zone through `Intl.DateTimeFormat`.

Licensed under either the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT License](LICENSE-MIT) at your option.
