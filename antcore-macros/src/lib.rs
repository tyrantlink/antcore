#[cfg(feature = "convex")]
mod convex;
#[cfg(feature = "into_bytes")]
mod into_bytes;
#[cfg(feature = "log")]
mod log;
#[cfg(feature = "otel")]
mod otel;

#[cfg(any(
    feature = "convex",
    feature = "into_bytes",
    feature = "log",
    feature = "otel"
))]
mod utils;

#[cfg(any(
    feature = "convex",
    feature = "into_bytes",
    feature = "log",
    feature = "otel"
))]
use proc_macro::TokenStream;

#[cfg(feature = "convex")]
#[proc_macro]
pub fn convex_args(input: TokenStream) -> TokenStream {
    convex::convex_args(input)
}

#[cfg(feature = "convex")]
#[proc_macro]
pub fn convex_id(input: TokenStream) -> TokenStream {
    convex::convex_id(input)
}

#[cfg(feature = "into_bytes")]
#[proc_macro_attribute]
pub fn into_bytes(args: TokenStream, input: TokenStream) -> TokenStream {
    into_bytes::into_bytes(args, input)
}

#[cfg(feature = "log")]
#[proc_macro]
pub fn log_debug(input: TokenStream) -> TokenStream {
    log::log(log::LogLevel::Debug, input)
}

#[cfg(feature = "log")]
#[proc_macro]
pub fn log_error(input: TokenStream) -> TokenStream {
    log::log(log::LogLevel::Error, input)
}

#[cfg(feature = "log")]
#[proc_macro]
pub fn log_info(input: TokenStream) -> TokenStream {
    log::log(log::LogLevel::Info, input)
}

#[cfg(feature = "log")]
#[proc_macro]
/// NOTE: this is **NOT** the same as `trace!`
///
/// This is only for very verbose logging, not for creating opentelemetry spans.
pub fn log_trace(input: TokenStream) -> TokenStream {
    log::log(log::LogLevel::Trace, input)
}

#[cfg(feature = "log")]
#[proc_macro]
pub fn log_warn(input: TokenStream) -> TokenStream {
    log::log(log::LogLevel::Warn, input)
}

#[cfg(feature = "otel")]
#[proc_macro]
pub fn otel_trace(input: TokenStream) -> TokenStream {
    otel::trace(input)
}
