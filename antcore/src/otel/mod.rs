mod context_helper;
mod macros;

use std::{backtrace::Backtrace, sync::OnceLock, thread, time::Duration};

use anyhow::{Result, anyhow};
pub use opentelemetry::{
    Context,
    KeyValue,
    global,
    trace::{
        FutureExt,
        Span as SpanTrait,
        SpanKind,
        SpanRef,
        TraceContextExt,
        Tracer
    }
};
pub use opentelemetry_http::HeaderExtractor;
use opentelemetry_otlp::WithExportConfig;
use opentelemetry_sdk::{
    Resource,
    metrics::{PeriodicReader, SdkMeterProvider, Temporality},
    propagation::TraceContextPropagator,
    trace::SdkTracerProvider
};

pub use self::{context_helper::ContextHelper, macros::trace_impl as _trace};
use crate::log;

static GLOBAL_TRACER_PROVIDER: OnceLock<SdkTracerProvider> = OnceLock::new();
static GLOBAL_METER_PROVIDER: OnceLock<SdkMeterProvider> = OnceLock::new();
static CONTEXT_HELPER: OnceLock<ContextHelper> = OnceLock::new();


pub fn init_otel(name: &str, version: &str) -> Result<()> {
    global::set_text_map_propagator(TraceContextPropagator::new());

    let resource = Resource::builder()
        .with_attributes(vec![
            KeyValue::new("service.name", name.to_owned()),
            KeyValue::new("service.version", version.to_owned()),
            KeyValue::new(
                "deployment.environment.name",
                // if cfg!(debug_assertions) { "dev" } else { "prod" }
                "test"
            ),
        ])
        .build();

    let tracer_provider = SdkTracerProvider::builder()
        .with_resource(resource.clone())
        .with_batch_exporter(
            opentelemetry_otlp::SpanExporter::builder()
                .with_http()
                .with_protocol(opentelemetry_otlp::Protocol::HttpBinary)
                .build()?
        )
        .build();

    let meter_provider = SdkMeterProvider::builder()
        .with_resource(resource)
        .with_reader(
            PeriodicReader::builder(
                opentelemetry_otlp::MetricExporter::builder()
                    .with_http()
                    .with_protocol(opentelemetry_otlp::Protocol::HttpBinary)
                    .with_temporality(Temporality::Delta)
                    .build()?
            )
            .with_interval(Duration::from_mins(1))
            .build()
        )
        .build();

    GLOBAL_TRACER_PROVIDER
        .set(tracer_provider.clone())
        .map_err(|_| anyhow!("Failed to set global tracer provider"))?;
    GLOBAL_METER_PROVIDER
        .set(meter_provider.clone())
        .map_err(|_| anyhow!("Failed to set global meter provider"))?;

    global::set_tracer_provider(tracer_provider);
    global::set_meter_provider(meter_provider);

    log::info!("otel initialized");

    init_panic_hook();

    Ok(())
}

pub fn shutdown_otel() -> Result<()> {
    if let Some(provider) = GLOBAL_TRACER_PROVIDER.get() {
        provider.force_flush()?;
        provider.shutdown()?;
    }
    if let Some(provider) = GLOBAL_METER_PROVIDER.get() {
        provider.force_flush()?;
        provider.shutdown()?;
    }

    Ok(())
}

pub fn cx() -> &'static ContextHelper {
    CONTEXT_HELPER.get_or_init(ContextHelper::new)
}

fn init_panic_hook() {
    std::panic::update_hook(move |prev, info| {
        let name = info.payload_as_str().unwrap_or("Unknown");

        let thread_name =
            thread::current().name().unwrap_or("<unnamed>").to_owned();

        let tracer = global::tracer("");
        let mut span = tracer.start(format!("panic! {name}"));

        span.set_status(context_helper::Status::Error {
            description: "panic".into()
        });

        span.add_event("exception", vec![KeyValue::new(
            "exception.message",
            info.location().map_or_else(
                || format!(
                    "thread '{thread_name}' panicked.\n{name}\nstack backtrace:\n{}",
                    Backtrace::force_capture()),
                |location| format!(
                    "thread '{thread_name}' panicked at {}:{}:{}:\n{name}\nstack backtrace:\n{}",
                    location.file(),
                    location.line(),
                    location.column(),
                    Backtrace::force_capture()
                )
            )
        )]);

        prev(info);
    });
}
