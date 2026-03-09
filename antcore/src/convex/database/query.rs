use std::sync::Arc;

use anyhow::{Result, bail};
use convex::{FunctionResult, Value};
use futures::StreamExt;
use serde::Deserialize;

use crate::convex::{
    ConvexArgs,
    database::{
        CONVEX_SEMAPHORE,
        ConvexError,
        convex,
        keep_subscription_alive
    },
    de_cache,
    from_value
};

pub trait QueryResult<T: Send + Sync + 'static + for<'de> Deserialize<'de>>:
    Sized {
    fn from_query(
        name: &str,
        args: ConvexArgs
    ) -> impl Future<Output = Result<Self>>;
}

impl<T: Send + Sync + 'static + for<'de> Deserialize<'de>> QueryResult<T>
    for Arc<T>
{
    async fn from_query(name: &str, args: ConvexArgs) -> Result<Self> {
        let subscription_key = format!("{name}:{args:?}");

        let value = raw_query(name, args).await?;

        de_cache().read(&subscription_key, &value).map_or_else(
            || de_cache().write(subscription_key.clone(), &value),
            Ok
        )
    }
}

impl<T: Send + Sync + 'static + for<'de> Deserialize<'de>> QueryResult<T>
    for Option<Arc<T>>
{
    async fn from_query(name: &str, args: ConvexArgs) -> Result<Self> {
        let subscription_key = format!("{name}:{args:?}");

        let value = match raw_query(name, args).await? {
            Value::Null => return Ok(None),
            value => value
        };

        de_cache()
            .read(&subscription_key, &value)
            .map_or_else(
                || de_cache().write(subscription_key.clone(), &value),
                Ok
            )
            .map(Some)
    }
}

impl<T: Copy + Send + Sync + 'static + for<'de> Deserialize<'de>> QueryResult<T>
    for T
{
    async fn from_query(name: &str, args: ConvexArgs) -> Result<Self> {
        let value = raw_query(name, args).await?;
        Ok(from_value(&value)?)
    }
}

impl<T: Copy + Send + Sync + 'static + for<'de> Deserialize<'de>> QueryResult<T>
    for Option<T>
{
    async fn from_query(name: &str, args: ConvexArgs) -> Result<Self> {
        let value = raw_query(name, args).await?;

        if matches!(value, Value::Null) {
            return Ok(None);
        }

        Ok(Some(from_value(&value)?))
    }
}

#[expect(
    invalid_type_param_default,
    reason = "it's will *probably* be fine based on this
    https://github.com/rust-lang/rust/issues/36887#issuecomment-2844880672
    so imma just allow it anyway"
)]
pub async fn query<
    T: Send + Sync + 'static + for<'de> Deserialize<'de>,
    R: QueryResult<T> = T
>(
    function: &str,
    // ? using full name so the name hint indicator
    // ? is merged with the macro call
    convex_args: ConvexArgs
) -> Result<R> {
    R::from_query(function, convex_args).await
}

pub async fn raw_query(function: &str, args: ConvexArgs) -> Result<Value> {
    let _permit = CONVEX_SEMAPHORE.acquire().await?;

    let mut subscription = convex().subscribe(function, args).await?;

    let Some(result) = subscription.next().await else {
        bail!("Failed to subscribe to query");
    };

    keep_subscription_alive(subscription);

    let value = match result {
        FunctionResult::Value(value) => value,
        FunctionResult::ErrorMessage(message) => {
            bail!("{message}");
        }
        FunctionResult::ConvexError(error) => {
            bail!(
                "{}",
                from_value::<ConvexError>(&error.data)
                    .map(|error| error.message)
                    .unwrap_or(error.message)
            );
        }
    };

    Ok(value)
}
