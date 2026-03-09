// ? this is the stupidest thing i've ever had to make

use std::{
    collections::{BTreeMap, btree_map::IntoIter as BTreeMapIntoIter},
    fmt::{Display, Formatter, Result as FmtResult},
    vec::IntoIter as VecIntoIter
};

use convex::Value;
use serde::{
    Deserialize,
    Deserializer,
    de::{
        DeserializeSeed,
        EnumAccess,
        Error as DeError,
        Expected,
        IntoDeserializer,
        MapAccess,
        SeqAccess,
        Unexpected,
        VariantAccess,
        Visitor
    }
};

#[derive(Debug)]
pub enum Error {
    DuplicateField(String),
    InvalidLength(usize),
    InvalidType(String),
    InvalidValue(String),
    Message(String),
    MissingField(String),
    UnknownField(String),
    UnknownVariant(String)
}

struct EnumDeserializer {
    value:   Value,
    variant: String
}

struct MapDeserializer {
    current_value: Option<Value>,
    iter:          BTreeMapIntoIter<String, Value>
}

struct SeqDeserializer {
    iter: VecIntoIter<Value>
}


impl Display for Error {
    fn fmt(&self, f: &mut Formatter) -> FmtResult {
        match self {
            Self::DuplicateField(field) => {
                write!(f, "duplicate field: {field}")
            }
            Self::InvalidLength(len) => write!(f, "invalid length: {len}"),
            Self::InvalidType(msg) => write!(f, "invalid type: {msg}"),
            Self::InvalidValue(msg) => write!(f, "invalid value: {msg}"),
            Self::Message(msg) => write!(f, "{msg}"),
            Self::MissingField(field) => write!(f, "missing field: {field}"),
            Self::UnknownField(field) => write!(f, "unknown field: {field}"),
            Self::UnknownVariant(variant) => {
                write!(f, "unknown variant: {variant}")
            }
        }
    }
}

impl std::error::Error for Error {}

impl DeError for Error {
    fn custom<T: Display>(msg: T) -> Self {
        Self::Message(msg.to_string())
    }

    fn duplicate_field(field: &'static str) -> Self {
        Self::DuplicateField(field.to_owned())
    }

    fn invalid_length(len: usize, _exp: &dyn Expected) -> Self {
        Self::InvalidLength(len)
    }

    fn invalid_type(unexp: Unexpected, exp: &dyn Expected) -> Self {
        Self::InvalidType(format!("expected {exp}, found {unexp}"))
    }

    fn invalid_value(unexp: Unexpected, exp: &dyn Expected) -> Self {
        Self::InvalidValue(format!("expected {exp}, found {unexp}"))
    }

    fn missing_field(field: &'static str) -> Self {
        Self::MissingField(field.to_owned())
    }

    fn unknown_field(field: &str, _expected: &'static [&'static str]) -> Self {
        Self::UnknownField(field.to_owned())
    }

    fn unknown_variant(
        variant: &str,
        _expected: &'static [&'static str]
    ) -> Self {
        Self::UnknownVariant(variant.to_owned())
    }
}

pub struct ValueDeserializer<'value> {
    value: &'value Value
}

impl<'value> ValueDeserializer<'value> {
    pub const fn new(value: &'value Value) -> Self {
        Self { value }
    }
}

impl<'de> Deserializer<'de> for ValueDeserializer<'_> {
    type Error = Error;

    fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where V: Visitor<'de> {
        match self.value {
            Value::Null => visitor.visit_unit(),
            Value::Boolean(bool) => visitor.visit_bool(*bool),
            Value::Int64(int) => visitor.visit_i64(*int),
            Value::Float64(float) => visitor.visit_f64(*float),
            Value::String(string) => visitor.visit_string(string.clone()),
            Value::Bytes(bytes) => visitor.visit_byte_buf(bytes.clone()),
            Value::Array(array) => {
                visitor.visit_seq(SeqDeserializer::new(array.clone()))
            }
            Value::Object(object) => {
                visitor.visit_map(MapDeserializer::new(object.clone()))
            }
        }
    }

    fn deserialize_bool<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where V: Visitor<'de> {
        match self.value {
            Value::Boolean(bool) => visitor.visit_bool(*bool),
            _ => Err(Error::invalid_type(
                Unexpected::Other("non-boolean"),
                &"boolean"
            ))
        }
    }

    fn deserialize_byte_buf<V>(
        self,
        visitor: V
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>
    {
        self.deserialize_bytes(visitor)
    }

    fn deserialize_bytes<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where V: Visitor<'de> {
        match self.value {
            Value::Bytes(bytes) => visitor.visit_byte_buf(bytes.clone()),
            _ => Err(Error::invalid_type(
                Unexpected::Other("non-bytes"),
                &"bytes"
            ))
        }
    }

    fn deserialize_char<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where V: Visitor<'de> {
        match self.value {
            Value::String(string) => {
                let mut chars = string.chars();
                match (chars.next(), chars.next()) {
                    (Some(char), None) => visitor.visit_char(char),
                    _ => Err(Error::invalid_value(
                        Unexpected::Str(string),
                        &"single character string"
                    ))
                }
            }
            _ => Err(Error::invalid_type(
                Unexpected::Other("non-string"),
                &"string"
            ))
        }
    }

    fn deserialize_enum<V>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>
    {
        match self.value {
            Value::String(string) => {
                visitor.visit_enum(string.clone().into_deserializer())
            }
            Value::Object(object) => {
                if let Some((key, value)) = object.iter().next() {
                    visitor.visit_enum(EnumDeserializer::new(
                        key.clone(),
                        value.clone()
                    ))
                } else {
                    Err(Error::invalid_value(
                        Unexpected::Map,
                        &"enum with single key-value pair"
                    ))
                }
            }
            _ => Err(Error::invalid_type(
                Unexpected::Other("non-enum"),
                &"string or object"
            ))
        }
    }

    fn deserialize_f32<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where V: Visitor<'de> {
        match self.value {
            Value::Float64(float) => visitor.visit_f32(*float as f32),
            Value::Int64(int) => visitor.visit_f32(*int as f32),
            _ => Err(Error::invalid_type(
                Unexpected::Other("non-number"),
                &"f32"
            ))
        }
    }

    fn deserialize_f64<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where V: Visitor<'de> {
        match self.value {
            Value::Float64(float) => visitor.visit_f64(*float),
            Value::Int64(int) => visitor.visit_f64(*int as f64),
            _ => Err(Error::invalid_type(
                Unexpected::Other("non-number"),
                &"f64"
            ))
        }
    }

    fn deserialize_i16<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where V: Visitor<'de> {
        match self.value {
            Value::Int64(int) => i16::try_from(*int).map_or_else(
                |_| Err(Error::invalid_value(Unexpected::Signed(*int), &"i16")),
                |i| visitor.visit_i16(i)
            ),
            _ => Err(Error::invalid_type(
                Unexpected::Other("non-integer"),
                &"i16"
            ))
        }
    }

    fn deserialize_i32<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where V: Visitor<'de> {
        match self.value {
            Value::Int64(int) => i32::try_from(*int).map_or_else(
                |_| Err(Error::invalid_value(Unexpected::Signed(*int), &"i32")),
                |i| visitor.visit_i32(i)
            ),
            _ => Err(Error::invalid_type(
                Unexpected::Other("non-integer"),
                &"i32"
            ))
        }
    }

    fn deserialize_i64<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where V: Visitor<'de> {
        match self.value {
            Value::Int64(int) => visitor.visit_i64(*int),
            _ => Err(Error::invalid_type(
                Unexpected::Other("non-integer"),
                &"i64"
            ))
        }
    }

    fn deserialize_i8<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where V: Visitor<'de> {
        match self.value {
            Value::Int64(int) => i8::try_from(*int).map_or_else(
                |_| Err(Error::invalid_value(Unexpected::Signed(*int), &"i8")),
                |i| visitor.visit_i8(i)
            ),
            _ => Err(Error::invalid_type(
                Unexpected::Other("non-integer"),
                &"i8"
            ))
        }
    }

    fn deserialize_identifier<V>(
        self,
        visitor: V
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>
    {
        self.deserialize_str(visitor)
    }

    fn deserialize_ignored_any<V>(
        self,
        visitor: V
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>
    {
        visitor.visit_unit()
    }

    fn deserialize_map<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where V: Visitor<'de> {
        match self.value {
            Value::Object(obj) => {
                visitor.visit_map(MapDeserializer::new(obj.clone()))
            }
            _ => Err(Error::invalid_type(
                Unexpected::Other("non-object"),
                &"object"
            ))
        }
    }

    fn deserialize_newtype_struct<V>(
        self,
        _name: &'static str,
        visitor: V
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>
    {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_option<V>(
        self,
        visitor: V
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>
    {
        match self.value {
            Value::Null => visitor.visit_none(),
            _ => visitor.visit_some(self)
        }
    }

    fn deserialize_seq<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where V: Visitor<'de> {
        match self.value {
            Value::Array(arr) => {
                visitor.visit_seq(SeqDeserializer::new(arr.clone()))
            }
            Value::Bytes(bytes) => {
                let array: Vec<Value> = bytes
                    .iter()
                    .map(|byte| Value::Int64(*byte as i64))
                    .collect();
                visitor.visit_seq(SeqDeserializer::new(array))
            }
            _ => Err(Error::invalid_type(
                Unexpected::Other("non-array"),
                &"array"
            ))
        }
    }

    fn deserialize_str<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where V: Visitor<'de> {
        match self.value {
            Value::String(string) => visitor.visit_string(string.clone()),
            _ => Err(Error::invalid_type(
                Unexpected::Other("non-string"),
                &"string"
            ))
        }
    }

    fn deserialize_string<V>(
        self,
        visitor: V
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>
    {
        self.deserialize_str(visitor)
    }

    fn deserialize_struct<V>(
        self,
        _name: &'static str,
        _fields: &'static [&'static str],
        visitor: V
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>
    {
        self.deserialize_map(visitor)
    }

    fn deserialize_tuple<V>(
        self,
        _len: usize,
        visitor: V
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>
    {
        self.deserialize_seq(visitor)
    }

    fn deserialize_tuple_struct<V>(
        self,
        _name: &'static str,
        _len: usize,
        visitor: V
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>
    {
        self.deserialize_seq(visitor)
    }

    fn deserialize_u16<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where V: Visitor<'de> {
        match self.value {
            Value::Int64(int) => u16::try_from(*int).map_or_else(
                |_| Err(Error::invalid_value(Unexpected::Signed(*int), &"u16")),
                |i| visitor.visit_u16(i)
            ),
            _ => Err(Error::invalid_type(
                Unexpected::Other("non-integer"),
                &"u16"
            ))
        }
    }

    fn deserialize_u32<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where V: Visitor<'de> {
        match self.value {
            Value::Int64(int) => u32::try_from(*int).map_or_else(
                |_| Err(Error::invalid_value(Unexpected::Signed(*int), &"u32")),
                |i| visitor.visit_u32(i)
            ),
            _ => Err(Error::invalid_type(
                Unexpected::Other("non-integer"),
                &"u32"
            ))
        }
    }

    fn deserialize_u64<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where V: Visitor<'de> {
        match self.value {
            Value::Int64(int) => {
                if *int >= 0 {
                    visitor.visit_u64(int.cast_unsigned())
                } else {
                    Err(Error::invalid_value(Unexpected::Signed(*int), &"u64"))
                }
            }
            _ => Err(Error::invalid_type(
                Unexpected::Other("non-integer"),
                &"u64"
            ))
        }
    }

    fn deserialize_u8<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where V: Visitor<'de> {
        match self.value {
            Value::Int64(int) => u8::try_from(*int).map_or_else(
                |_| Err(Error::invalid_value(Unexpected::Signed(*int), &"u8")),
                |i| visitor.visit_u8(i)
            ),
            _ => Err(Error::invalid_type(
                Unexpected::Other("non-integer"),
                &"u8"
            ))
        }
    }

    fn deserialize_unit<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where V: Visitor<'de> {
        match self.value {
            Value::Null => visitor.visit_unit(),
            _ => {
                Err(Error::invalid_type(Unexpected::Other("non-null"), &"null"))
            }
        }
    }

    fn deserialize_unit_struct<V>(
        self,
        _name: &'static str,
        visitor: V
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>
    {
        self.deserialize_unit(visitor)
    }
}

impl SeqDeserializer {
    fn new(arr: Vec<Value>) -> Self {
        Self {
            iter: arr.into_iter()
        }
    }
}

impl<'de> SeqAccess<'de> for SeqDeserializer {
    type Error = Error;

    fn next_element_seed<T>(
        &mut self,
        seed: T
    ) -> Result<Option<T::Value>, Self::Error>
    where
        T: DeserializeSeed<'de>
    {
        self.iter.next().map_or_else(
            || Ok(None),
            |value| seed.deserialize(ValueDeserializer::new(&value)).map(Some)
        )
    }
}

impl MapDeserializer {
    fn new(obj: BTreeMap<String, Value>) -> Self {
        Self {
            iter:          obj.into_iter(),
            current_value: None
        }
    }
}

impl<'de> MapAccess<'de> for MapDeserializer {
    type Error = Error;

    fn next_key_seed<K>(
        &mut self,
        seed: K
    ) -> Result<Option<K::Value>, Self::Error>
    where
        K: DeserializeSeed<'de>
    {
        match self.iter.next() {
            Some((key, value)) => {
                self.current_value = Some(value);
                seed.deserialize(ValueDeserializer::new(&Value::String(key)))
                    .map(Some)
            }
            None => Ok(None)
        }
    }

    fn next_value_seed<V>(&mut self, seed: V) -> Result<V::Value, Self::Error>
    where V: DeserializeSeed<'de> {
        self.current_value.take().map_or_else(
            || Err(Error::custom("value called before key")),
            |value| seed.deserialize(ValueDeserializer::new(&value))
        )
    }
}

impl EnumDeserializer {
    const fn new(variant: String, value: Value) -> Self {
        Self { value, variant }
    }
}

impl<'de> EnumAccess<'de> for EnumDeserializer {
    type Error = Error;
    type Variant = Self;

    fn variant_seed<V>(
        self,
        seed: V
    ) -> Result<(V::Value, Self::Variant), Self::Error>
    where
        V: DeserializeSeed<'de>
    {
        let variant = seed.deserialize(ValueDeserializer::new(
            &Value::String(self.variant.clone())
        ))?;
        Ok((variant, self))
    }
}

impl<'de> VariantAccess<'de> for EnumDeserializer {
    type Error = Error;

    fn newtype_variant_seed<T>(self, seed: T) -> Result<T::Value, Self::Error>
    where T: DeserializeSeed<'de> {
        seed.deserialize(ValueDeserializer::new(&self.value))
    }

    fn struct_variant<V>(
        self,
        _fields: &'static [&'static str],
        visitor: V
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>
    {
        match self.value {
            Value::Object(obj) => visitor.visit_map(MapDeserializer::new(obj)),
            _ => Err(Error::invalid_type(
                Unexpected::Other("non-object"),
                &"object for struct variant"
            ))
        }
    }

    fn tuple_variant<V>(
        self,
        _len: usize,
        visitor: V
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>
    {
        match self.value {
            Value::Array(arr) => visitor.visit_seq(SeqDeserializer::new(arr)),
            _ => Err(Error::invalid_type(
                Unexpected::Other("non-array"),
                &"array for tuple variant"
            ))
        }
    }

    fn unit_variant(self) -> Result<(), Self::Error> {
        match self.value {
            Value::Null => Ok(()),
            _ => Err(Error::invalid_type(
                Unexpected::Other("non-null"),
                &"null for unit variant"
            ))
        }
    }
}

pub fn from_value<T: for<'de> Deserialize<'de>>(
    value: &Value
) -> Result<T, Error> {
    let deserializer = ValueDeserializer::new(value);
    T::deserialize(deserializer)
}
