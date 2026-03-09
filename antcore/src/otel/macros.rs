use std::borrow::Cow;

pub use opentelemetry::{
    Context,
    global,
    trace::{TraceContextExt, Tracer}
};

use crate::log;

pub fn trace_impl<Future, ReturnType>(
    name: impl Into<Cow<'static, str>> + std::fmt::Display,
    function: impl FnOnce(Context) -> Future,
    context: Option<Context>
) -> Future
where
    Future: std::future::Future<Output = ReturnType>
{
    let tracer = global::tracer("");

    // ? only print root spans
    if !Context::current().has_active_span() {
        log::info!("{name}");
    }

    let span = if let Some(context) = context {
        tracer.start_with_context(name, &context)
    } else {
        tracer.start(name)
    };

    let cx = Context::current_with_span(span);
    let _guard = cx.clone().attach();

    function(cx)
}
