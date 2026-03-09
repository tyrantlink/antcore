use std::borrow::Cow;

pub use opentelemetry::{
    Context,
    Key,
    KeyValue,
    Value,
    trace::{Status, TraceContextExt}
};

#[derive(Default)]
pub struct ContextHelper(Option<Context>);


impl ContextHelper {
    fn current(&self) -> Context {
        self.0.clone().unwrap_or_else(Context::current)
    }

    #[must_use]
    pub fn get_context(&self) -> Context {
        self.current()
    }

    #[must_use]
    pub fn get_span_id(&self) -> String {
        format!("{:x}", self.current().span().span_context().span_id())
    }

    #[must_use]
    pub fn get_traceparent(&self) -> String {
        let context = self.current();
        let span = context.span();
        let span_context = span.span_context();

        format!(
            "00-{:032x}-{:016x}-{:02x}",
            span_context.trace_id(),
            span_context.span_id(),
            span_context.trace_flags().to_u8()
        )
    }

    #[must_use]
    pub const fn new() -> Self {
        Self(None)
    }

    pub fn record_error(&self, error: &anyhow::Error) {
        let context = self.current();
        let span = context.span();

        if !span.is_recording() {
            return;
        }

        let attributes = vec![KeyValue::new(
            "exception.message",
            format!(
                "{error}\n\n{}",
                filter_backtrace_frames(error.backtrace().to_string().as_str())
            )
        )];
        span.add_event("exception", attributes);
    }

    // ? this *could* just be an option on record_error
    // ? but i'm only using it for http errors so given
    // ? it's rarity i'm splitting it out
    pub fn record_error_without_backtrace(&self, error: &anyhow::Error) {
        let context = self.current();
        let span = context.span();

        if !span.is_recording() {
            return;
        }

        let attributes =
            vec![KeyValue::new("exception.message", error.to_string())];
        span.add_event("exception", attributes);
    }

    pub fn set_attribute(&self, key: impl Into<Key>, value: impl Into<Value>) {
        self.current()
            .span()
            .set_attribute(KeyValue::new(key, value));
    }

    pub fn set_attributes(
        &self,
        attributes: impl IntoIterator<Item = KeyValue>
    ) {
        self.current().span().set_attributes(attributes);
    }

    pub fn set_status_error(&self, description: impl Into<Cow<'static, str>>) {
        self.current().span().set_status(Status::Error {
            description: description.into()
        });
    }

    pub fn set_status_ok(&self) {
        self.current().span().set_status(Status::Ok);
    }

    pub fn update_name(&self, name: impl Into<Cow<'static, str>>) {
        self.current().span().update_name(name);
    }

    #[must_use]
    pub const fn with_context(&self, context: Context) -> Self {
        Self(Some(context))
    }
}

impl Clone for ContextHelper {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

fn filter_backtrace_frames(backtrace: &str) -> String {
    let lines = backtrace.split('\n').collect::<Vec<_>>();
    let mut filtered_lines = Vec::new();

    let mut i = 0;
    #[expect(clippy::indexing_slicing, reason = "known valid index")]
    while i + 1 < lines.len() {
        let Some((index, function_line)) = lines[i].trim().split_once(": ")
        else {
            i += 1;
            continue
        };

        let location_line = lines[i + 1].trim();

        if !index
            .chars()
            .next()
            .is_some_and(|char| char.is_ascii_digit())
        {
            i += 1;
            continue
        }

        if !location_line.trim_start().starts_with("at ") {
            i += 1;
            continue
        }

        filtered_lines.push(function_line.to_owned());
        filtered_lines.push(format!("  {location_line}"));
        i += 2;
    }

    filtered_lines.join("\n")
}
