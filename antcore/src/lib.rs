#![feature(panic_update_hook)]

extern crate self as antcore;

pub mod macros;

#[cfg(feature = "convex")]
pub mod convex;
#[cfg(feature = "healthcheck")]
pub mod healthcheck;
#[cfg(feature = "into_bytes")]
pub mod into_bytes;
#[cfg(feature = "log")]
pub mod log;
#[cfg(feature = "otel")]
pub mod otel;

#[cfg(feature = "convex")]
pub use self::convex::{mutation, paginated_query, query};
#[cfg(feature = "healthcheck")]
pub use self::healthcheck::spawn_healthcheck;
#[cfg(feature = "into_bytes")]
pub use self::into_bytes::IntoBytes;
