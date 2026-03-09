mod convex_id;
mod database;
mod de_cache;
mod serde_convex;
pub mod utils;
mod value;

use std::collections::BTreeMap;

pub use convex::Value;

pub use self::{
    convex_id::validate_convex_id,
    database::{
        ConvexConfig,
        init_convex,
        mutation,
        paginated_query,
        query,
        raw_mutation,
        raw_query
    },
    de_cache::de_cache,
    serde_convex::from_value,
    value::BetterConvexValue
};

pub type ConvexArgs = BTreeMap<String, Value>;
