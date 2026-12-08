use serde::de::{self, MapAccess, Visitor};
use serde_json::{Map, Value, value::RawValue};
use std::fmt;

fn invalid(message: &'static str) -> serde_json::Error {
    de::Error::custom(message)
}

pub fn parse_object(input: &[u8], maximum_bytes: usize) -> Result<Value, serde_json::Error> {
    if input.len() > maximum_bytes {
        return Err(invalid("JSON input exceeds the byte budget"));
    }
    let raw: &RawValue = serde_json::from_slice(input)?;
    if !raw.get().starts_with('{') {
        return Err(invalid("JSON input must be an object"));
    }
    parse_value(raw, 0)
}

fn parse_value(raw: &RawValue, depth: u8) -> Result<Value, serde_json::Error> {
    if depth > 64 {
        return Err(invalid("JSON nesting exceeds the depth limit"));
    }
    let input = raw.get();
    match input.as_bytes()[0] {
        b'{' => serde::Deserializer::deserialize_map(
            &mut serde_json::Deserializer::from_str(input),
            ObjectVisitor(depth),
        ),
        b'[' => {
            let raw_items: Vec<&RawValue> = serde_json::from_str(input)?;
            raw_items
                .into_iter()
                .map(|item| parse_value(item, depth + 1))
                .collect::<Result<Vec<_>, _>>()
                .map(Value::Array)
        }
        _ => serde_json::from_str(input),
    }
}

struct ObjectVisitor(u8);

impl<'de> Visitor<'de> for ObjectVisitor {
    type Value = Value;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON object with unique keys")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut entries: A) -> Result<Value, A::Error> {
        let mut object = Map::new();
        while let Some((name, raw)) = entries.next_entry::<String, &RawValue>()? {
            if object.contains_key(&name) {
                return Err(de::Error::custom("duplicate JSON key"));
            }
            let value = parse_value(raw, self.0 + 1).map_err(de::Error::custom)?;
            object.insert(name, value);
        }
        Ok(Value::Object(object))
    }
}
