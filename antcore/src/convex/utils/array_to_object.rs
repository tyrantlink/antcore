use convex::Value;


#[must_use]
pub fn array_to_object(values: Vec<Value>, key: &str) -> Value {
    Value::Object(
        values
            .into_iter()
            .filter_map(|value| match value {
                Value::Object(object) => match object.get(key) {
                    Some(Value::String(key)) => Some(key.to_owned()),
                    Some(Value::Int64(key)) => Some(key.to_string()),
                    Some(Value::Float64(key)) => Some(key.to_string()),
                    _ => None
                }
                .map(|key| (key, Value::Object(object))),
                _ => None
            })
            .collect()
    )
}
