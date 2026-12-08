#![doc = include_str!("../README.md")]

mod parse;

use jsonschema::{Retrieve, Uri};
use serde_json::Value;

pub use parse::parse_object;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    /// RFC 6901 pointer; the root is an empty string.
    pub instance_pointer: String,
    pub schema_pointer: String,
}

pub struct OfflineValidator(jsonschema::Validator);

struct RejectExternal;

impl Retrieve for RejectExternal {
    fn retrieve(
        &self,
        _uri: &Uri<String>,
    ) -> Result<Value, Box<dyn std::error::Error + Send + Sync>> {
        Err(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "schema is not in the caller-supplied offline registry",
        )
        .into())
    }
}

impl OfflineValidator {
    pub fn compile(
        schema: &Value,
        resources: impl IntoIterator<Item = (String, Value)>,
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let registry = jsonschema::Registry::new()
            .extend(resources)?
            .retriever(RejectExternal)
            .prepare()?;
        let validator = jsonschema::draft202012::options()
            .with_registry(&registry)
            .with_retriever(RejectExternal)
            .should_validate_formats(true)
            .build(schema)?;
        Ok(Self(validator))
    }

    pub fn violations(&self, record: &Value) -> Vec<Violation> {
        let mut violations: Vec<_> = self
            .0
            .iter_errors(record)
            .map(|error| Violation {
                instance_pointer: error.instance_path().to_string(),
                schema_pointer: error.schema_path().to_string(),
            })
            .collect();
        violations.sort_by(|a, b| {
            (&a.instance_pointer, &a.schema_pointer).cmp(&(&b.instance_pointer, &b.schema_pointer))
        });
        violations
    }
}
