#![warn(clippy::all)]
#![warn(clippy::cargo)]
#![warn(clippy::undocumented_unsafe_blocks)]
#![allow(unknown_lints)]
#![warn(missing_copy_implementations)]
#![warn(missing_debug_implementations)]
#![warn(missing_docs)]
#![warn(rust_2018_idioms)]
#![warn(trivial_casts, trivial_numeric_casts)]
#![warn(unused_qualifications)]
#![warn(variant_size_differences)]

//! get the IANA time zone for the current system
//!
//! This small utility crate provides the
//! [`get_timezone()`](fn.get_timezone.html) function.
//!
//! ```rust
//! // Get the current time zone as a string.
//! let tz_str = iana_time_zone::get_timezone()?;
//! println!("The current time zone is: {}", tz_str);
//! # Ok::<(), iana_time_zone::GetTimezoneError>(())
//! ```
//!
//! The resulting string can be parsed to a
//! [`chrono-tz::Tz`](https://docs.rs/chrono-tz/latest/chrono_tz/enum.Tz.html)
//! variant like this:
//! ```rust
//! let tz_str = iana_time_zone::get_timezone()?;
//! let tz: chrono_tz::Tz = tz_str.parse()?;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

pub use iana_time_zone_native::GetTimezoneError;
#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
pub use iana_time_zone_native::get_timezone;

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
mod tz_wasm32_unknown;
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
pub use tz_wasm32_unknown::get_timezone;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_current() -> Result<(), GetTimezoneError> {
        println!("current: {}", get_timezone()?);
        Ok(())
    }

    #[test]
    fn preserve_io_error() -> Result<(), Box<dyn std::error::Error>> {
        use std::error::Error as _;
        use std::io;

        let original = io::Error::from(io::ErrorKind::PermissionDenied);
        let error: GetTimezoneError = original.into();
        let cause = error
            .source()
            .and_then(|source| source.downcast_ref::<io::Error>());
        if cause.map(io::Error::kind) != Some(io::ErrorKind::PermissionDenied) {
            return Err(error.into());
        }
        Ok(())
    }
}
