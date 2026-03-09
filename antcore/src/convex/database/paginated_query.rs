use std::{
    collections::{BTreeMap, HashMap, HashSet, VecDeque},
    hash::Hash,
    sync::Arc
};

use anyhow::{Result, bail};
use convex::Value;
use serde::Deserialize;

use crate::{
    convex::{database::raw_query, de_cache, utils::array_to_object},
    macros::convex_args
};

pub struct PaginatedQuery {
    args: BTreeMap<String, Value>,
    continue_cursor: Value,
    done: bool,
    function: String,
    page: VecDeque<Value>
}

impl PaginatedQuery {
    pub async fn collect<
        T: Send + Sync + 'static + for<'de> Deserialize<'de>
    >(
        self
    ) -> Result<Arc<Vec<T>>> {
        let cache_key = format!("{}:{:?}", self.function, self.args);
        let value = Value::Array(self.raw_collect().await?);

        de_cache()
            .read(&cache_key, &value)
            .map_or_else(|| de_cache().write(cache_key, &value), Ok)
    }

    pub async fn collect_map<
        K: Send + Sync + Eq + Hash + 'static + for<'de> Deserialize<'de>,
        V: Send + Sync + 'static + for<'de> Deserialize<'de>
    >(
        self,
        map_key: &str
    ) -> Result<Arc<HashMap<K, V>>> {
        let cache_key = format!("{}:{:?}", self.function, self.args);
        let value = array_to_object(self.raw_collect().await?, map_key);

        de_cache()
            .read(&cache_key, &value)
            .map_or_else(|| de_cache().write(cache_key, &value), Ok)
    }

    pub async fn collect_set<
        T: Send + Sync + Eq + Hash + 'static + for<'de> Deserialize<'de>
    >(
        self
    ) -> Result<Arc<HashSet<T>>> {
        let cache_key = format!("{}:{:?}", self.function, self.args);
        let value = Value::Array(self.raw_collect().await?);

        de_cache()
            .read(&cache_key, &value)
            .map_or_else(|| de_cache().write(cache_key, &value), Ok)
    }

    pub async fn next(&mut self) -> Result<Option<Value>> {
        if let Some(page) = self.page.pop_front() {
            return Ok(Some(page));
        }

        if self.done {
            return Ok(None);
        }

        self.args.insert(
            "paginationOpts".to_owned(),
            Value::Object(convex_args! {
                numItems: 100.0,
                cursor: self.continue_cursor.clone()
            })
        );

        let Value::Object(mut value) =
            raw_query(self.function.as_str(), self.args.clone()).await?
        else {
            bail!("Paginated query returned invalid data");
        };

        (self.continue_cursor, self.done, self.page) = (
            value.remove("continueCursor").unwrap_or(Value::Null),
            match value.remove("isDone") {
                Some(Value::Boolean(is_done)) => is_done,
                _ => bail!("Paginated query returned invalid data")
            },
            match value.remove("page") {
                Some(Value::Array(page)) => VecDeque::from(page),
                _ => bail!("Paginated query returned invalid data")
            }
        );

        Ok(self.page.pop_front())
    }

    pub async fn raw_collect(self) -> Result<Vec<Value>> {
        let mut results = self.page.into_iter().collect::<Vec<_>>();
        let mut continue_cursor = self.continue_cursor;
        let mut done = self.done;
        let mut page;

        let mut args = self.args;
        let function = self.function.as_str();

        while !done {
            args.insert(
                "paginationOpts".to_owned(),
                Value::Object(convex_args! {
                    numItems: 100.0,
                    cursor: continue_cursor
                })
            );

            let Value::Object(mut value) =
                raw_query(function, args.clone()).await?
            else {
                bail!("Paginated query returned invalid data");
            };

            (continue_cursor, done, page) = (
                value.remove("continueCursor").unwrap_or(Value::Null),
                match value.remove("isDone") {
                    Some(Value::Boolean(is_done)) => is_done,
                    _ => bail!("Paginated query returned invalid data")
                },
                match value.remove("page") {
                    Some(Value::Array(page)) => page,
                    _ => bail!("Paginated query returned invalid data")
                }
            );

            results.extend(page);
        }

        Ok(results)
    }
}

#[must_use]
pub fn paginated_query(
    function: &str,
    convex_args: BTreeMap<String, Value>
) -> PaginatedQuery {
    PaginatedQuery {
        args: convex_args,
        continue_cursor: Value::Null,
        done: false,
        function: function.to_owned(),
        page: VecDeque::new()
    }
}
