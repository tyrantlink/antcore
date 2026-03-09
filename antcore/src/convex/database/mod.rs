mod mutation;
mod paginated_query;
mod query;

use std::{
    collections::{BTreeMap, HashMap},
    sync::{LazyLock, OnceLock}
};

use anyhow::{Result, anyhow, bail};
use convex::{ConvexClient, FunctionResult, QuerySubscription, Value};
use futures::StreamExt;
use serde::Deserialize;
use tokio::{
    sync::{
        Semaphore,
        mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel}
    },
    time::Duration
};
use tokio_util::time::DelayQueue;

pub use self::{
    mutation::{mutation, raw_mutation},
    paginated_query::paginated_query,
    query::{query, raw_query}
};
use crate::macros::otel_trace;

// ? the rust convex client seems to deadlock with too many
// ? concurrent requests so this is just a temporary workaround i hope
static CONVEX_SEMAPHORE: LazyLock<Semaphore> =
    LazyLock::new(|| Semaphore::new(100));

static CONVEX: OnceLock<ConvexClient> = OnceLock::new();
static SUBSCRIPTION_TIMEOUT: OnceLock<Duration> = OnceLock::new();
static SUBSCRIPTION_TX: OnceLock<UnboundedSender<QuerySubscription>> =
    OnceLock::new();


pub struct ConvexConfig {
    pub auth: Option<String>,
    pub ping_query: Option<String>,
    pub subscription_timeout: Option<Duration>,
    pub url: String
}

#[derive(Debug, Clone, Deserialize)]
pub struct ConvexError {
    pub message: String
}

pub fn convex() -> ConvexClient {
    CONVEX.get().expect("Convex client not initialized").clone()
}

pub async fn init_convex(config: ConvexConfig) -> Result<()> {
    let convex = otel_trace!("initializing convex", {
        let mut convex = ConvexClient::new(&config.url).await?;
        convex.set_auth(config.auth.clone()).await;

        let Some(ping_query) = config.ping_query else {
            return Ok(convex);
        };

        match convex.query(&ping_query, BTreeMap::new()).await? {
            FunctionResult::Value(Value::String(ping)) => {
                if ping != "pong" {
                    bail!("failed to connect to convex");
                }
            }
            FunctionResult::ErrorMessage(message) => {
                bail!("failed to connect to convex: {message}");
            }
            FunctionResult::ConvexError(error) => {
                bail!("failed to connect to convex: {}", error.message);
            }
            FunctionResult::Value(_) => bail!("failed to connect to convex")
        }

        Ok(convex)
    })
    .await?;

    CONVEX
        .set(convex)
        .map_err(|_| anyhow!("failed to set convex client"))?;

    SUBSCRIPTION_TIMEOUT
        .set(
            config
                .subscription_timeout
                .unwrap_or(Duration::from_mins(1))
        )
        .map_err(|_| anyhow!("failed to set subscription timeout"))?;

    let (tx, rx) = unbounded_channel();
    SUBSCRIPTION_TX
        .set(tx)
        .map_err(|_| anyhow!("failed to set subscription tx"))?;
    tokio::spawn(subscription_manager(rx));

    Ok(())
}

fn keep_subscription_alive(subscription: QuerySubscription) {
    let tx = SUBSCRIPTION_TX
        .get()
        .expect("subscription tx should be set");
    tx.send(subscription)
        .expect("subscription channel should be open");
}

async fn subscription_manager(mut rx: UnboundedReceiver<QuerySubscription>) {
    let mut delay_queue = DelayQueue::new();
    let mut key_map = HashMap::new();

    loop {
        tokio::select! {
            Some(subscription) = rx.recv() => {
                let id = *subscription.id();

                if let Some(existing_key) = key_map.get(&id) {
                    let _ = delay_queue.try_remove(existing_key);
                }

                key_map.insert(
                    id,
                    delay_queue.insert(
                        subscription,
                        *SUBSCRIPTION_TIMEOUT
                            .get()
                            .expect("Subscription timeout is known to be set")
                    )
                );
            }
            Some(expired) = delay_queue.next() => {
                key_map.remove(expired.into_inner().id());
            }
        }
    }
}
