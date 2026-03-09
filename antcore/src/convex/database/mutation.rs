use std::collections::BTreeMap;

use anyhow::{Error, Result, bail};
use convex::{FunctionResult, Value};
use serde::Deserialize;

use crate::convex::{
    database::{CONVEX_SEMAPHORE, convex},
    from_value
};

pub async fn mutation<T: Send + Sync + 'static + for<'de> Deserialize<'de>>(
    function: &str,
    convex_args: BTreeMap<String, Value>
) -> Result<T> {
    from_value::<T>(&raw_mutation(function, convex_args).await?)
        .map_err(Error::from)
}

pub async fn raw_mutation(
    function: &str,
    args: BTreeMap<String, Value>
) -> Result<Value> {
    let _permit = CONVEX_SEMAPHORE.acquire().await?;

    match convex().mutation(function, args).await? {
        FunctionResult::Value(value) => Ok(value),
        FunctionResult::ErrorMessage(message) => bail!("{message}"),
        FunctionResult::ConvexError(error) => bail!("{}", error.message)
    }
}
