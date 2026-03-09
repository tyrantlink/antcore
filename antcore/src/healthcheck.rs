use std::{net::SocketAddr, ops::RangeInclusive};

use http_body_util::Empty;
use hyper::{
    Request,
    Response,
    StatusCode,
    body::{Bytes, Incoming},
    server::conn::http1,
    service::service_fn
};
use hyper_util::rt::TokioIo;
use tokio::net::TcpListener;

use crate::log;


#[derive(Clone, Debug)]
pub enum Port {
    Range(RangeInclusive<u16>),
    Single(u16)
}

impl From<u16> for Port {
    fn from(port: u16) -> Self {
        Self::Single(port)
    }
}

impl From<RangeInclusive<u16>> for Port {
    fn from(range: RangeInclusive<u16>) -> Self {
        Self::Range(range)
    }
}

impl Iterator for Port {
    type Item = u16;

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Range(range) => range.next(),
            Self::Single(port) => Some(*port)
        }
    }
}

async fn handle_request(
    _request: Request<Incoming>
) -> Result<Response<Empty<Bytes>>, hyper::Error> {
    Ok(Response::builder()
        .status(StatusCode::NO_CONTENT)
        .body(Empty::new())
        .expect("Known valid response body"))
}

// ? me when i decide to comment something for once
/// Spawns a background healthcheck server on the given port or port range.
///
/// Accepts a single port or an inclusive range (`start..=end`). For a range,
/// tries each port in order until one binds successfully. Responds to all
/// requests with 204 No Content.
///
/// # Panics
///
/// Panics if the healthcheck server fails to bind to any port in the range.
///
/// # Examples
///
/// ```no_run
/// use antcore::spawn_healthcheck;
///
/// spawn_healthcheck(8080);
/// spawn_healthcheck(8080..=8090);
/// ```
#[expect(clippy::panic, reason = "should panic when no port is found")]
pub fn spawn_healthcheck(port: impl Into<Port> + Send + Sync + 'static) {
    tokio::spawn(async move {
        let mut listener = None;

        for port in port.into() {
            let Ok(listener_attempt) =
                TcpListener::bind(SocketAddr::from(([0, 0, 0, 0], port))).await
            else {
                log::warn!("Healthcheck server failed to bind to port {port}");
                continue;
            };

            log::info!("Healthcheck server listening on port {port}");
            listener = Some(listener_attempt);
            break;
        }

        let Some(listener) = listener else {
            panic!("No free port found");
        };

        loop {
            let (stream, _) = match listener.accept().await {
                Ok(stream) => stream,
                Err(error) => {
                    log::error!(
                        "Healthcheck server failed to accept connection: {error}"
                    );
                    continue;
                }
            };

            let io = TokioIo::new(stream);

            tokio::spawn(async move {
                if let Err(error) = http1::Builder::new()
                    .serve_connection(io, service_fn(handle_request))
                    .await
                {
                    log::error!(
                        "Healthcheck server error serving connection: {error:?}"
                    );
                }
            });
        }
    });
}
