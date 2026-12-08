# zixcel-schema-validation

Compile trusted Draft 2020-12 JSON Schemas and validate records offline.
The caller owns schema identifiers, record semantics, digest conventions, and
authorization. The library never retrieves schemas from the network or filesystem.
Supply cross-schema references explicitly as in-memory JSON resources.

```rust
use serde_json::json;
use zixcel_schema_validation::{OfflineValidator, parse_object};

let schema = json!({"type": "object", "required": ["name"]});
let validator = OfflineValidator::compile(&schema, [])?;
let record = parse_object(br#"{"name":"example"}"#, 4096)?;
assert!(validator.violations(&record).is_empty());
# Ok::<(), Box<dyn std::error::Error + Send + Sync>>(())
```

`parse_object` enforces a caller-selected byte budget and rejects duplicate object
keys at any depth. Validation errors report JSON Pointers and schema keywords,
not the rejected values. Schemas must come from trusted code or configuration;
the parser's byte budget is not a validation runtime budget.
