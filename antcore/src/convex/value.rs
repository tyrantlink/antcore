use std::collections::BTreeMap;

use convex::Value;

use crate::convex::ConvexArgs;


#[derive(Clone, Debug)]
pub enum BetterConvexValue {
    Array(Vec<Self>),
    Boolean(bool),
    Bytes(Vec<u8>),
    Float64(f64),
    Int64(i64),
    Null,
    Object(BTreeMap<String, Self>),
    String(String)
}

impl From<Value> for BetterConvexValue {
    fn from(value: Value) -> Self {
        match value {
            Value::Array(value) => {
                Self::Array(value.into_iter().map(Into::into).collect())
            }
            Value::Boolean(value) => Self::Boolean(value),
            Value::Bytes(value) => Self::Bytes(value),
            Value::Float64(value) => Self::Float64(value),
            Value::Int64(value) => Self::Int64(value),
            Value::Null => Self::Null,
            Value::Object(value) => Self::Object(
                value
                    .into_iter()
                    .map(|(key, value)| (key, value.into()))
                    .collect()
            ),
            Value::String(value) => Self::String(value)
        }
    }
}

impl From<BetterConvexValue> for Value {
    fn from(value: BetterConvexValue) -> Self {
        match value {
            BetterConvexValue::Array(value) => {
                Self::Array(value.into_iter().map(Into::into).collect())
            }
            BetterConvexValue::Boolean(value) => Self::Boolean(value),
            BetterConvexValue::Bytes(value) => Self::Bytes(value),
            BetterConvexValue::Float64(value) => Self::Float64(value),
            BetterConvexValue::Int64(value) => Self::Int64(value),
            BetterConvexValue::Null => Self::Null,
            BetterConvexValue::Object(value) => Self::Object(
                value
                    .into_iter()
                    .map(|(key, value)| (key, value.into()))
                    .collect()
            ),
            BetterConvexValue::String(value) => Self::String(value)
        }
    }
}

impl<T: Into<Self>> From<Option<T>> for BetterConvexValue {
    fn from(value: Option<T>) -> Self {
        value.map_or(Self::Null, Into::into)
    }
}

impl From<Vec<Self>> for BetterConvexValue {
    fn from(value: Vec<Self>) -> Self {
        Self::Array(value)
    }
}

impl From<bool> for BetterConvexValue {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}

impl From<Vec<u8>> for BetterConvexValue {
    fn from(value: Vec<u8>) -> Self {
        Self::Bytes(value)
    }
}

impl From<f64> for BetterConvexValue {
    fn from(value: f64) -> Self {
        Self::Float64(value)
    }
}

impl From<f32> for BetterConvexValue {
    fn from(value: f32) -> Self {
        Self::Float64(value as f64)
    }
}

impl From<u32> for BetterConvexValue {
    fn from(value: u32) -> Self {
        Self::Float64(value as f64)
    }
}

impl From<i32> for BetterConvexValue {
    fn from(value: i32) -> Self {
        Self::Float64(value as f64)
    }
}

impl From<u16> for BetterConvexValue {
    fn from(value: u16) -> Self {
        Self::Float64(value as f64)
    }
}

impl From<i16> for BetterConvexValue {
    fn from(value: i16) -> Self {
        Self::Float64(value as f64)
    }
}

impl From<u8> for BetterConvexValue {
    fn from(value: u8) -> Self {
        Self::Float64(value as f64)
    }
}

impl From<i8> for BetterConvexValue {
    fn from(value: i8) -> Self {
        Self::Float64(value as f64)
    }
}

impl From<u64> for BetterConvexValue {
    fn from(value: u64) -> Self {
        Self::Int64(value as i64)
    }
}

impl From<i64> for BetterConvexValue {
    fn from(value: i64) -> Self {
        Self::Int64(value)
    }
}

impl From<ConvexArgs> for BetterConvexValue {
    fn from(value: ConvexArgs) -> Self {
        Self::Object(
            value
                .into_iter()
                .map(|(key, value)| (key, value.into()))
                .collect()
        )
    }
}

impl From<&str> for BetterConvexValue {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

impl From<String> for BetterConvexValue {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}
