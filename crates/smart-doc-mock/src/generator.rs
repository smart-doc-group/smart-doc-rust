//! Generate sample JSON from the data model

use std::collections::BTreeMap;

use serde_json::{Map, Value, json};
use smart_doc_core::config::MockConfig;
use smart_doc_core::model::{Field, Schema, TypeRef};

/// Mock data generator
pub struct MockGenerator {
    use_example_tag: bool,
    max_depth: usize,
}

impl MockGenerator {
    pub fn new(config: &MockConfig) -> Self {
        Self {
            use_example_tag: config.use_example_tag,
            max_depth: config.max_depth,
        }
    }

    /// Generate a sample object from a Schema
    pub fn mock_schema(&self, schema: &Schema, schemas: &BTreeMap<String, Schema>) -> Value {
        self.mock_schema_at(schema, schemas, 0)
    }

    fn mock_schema_at(
        &self,
        schema: &Schema,
        schemas: &BTreeMap<String, Schema>,
        depth: usize,
    ) -> Value {
        if schema.is_enum() {
            return schema
                .enum_values
                .first()
                .map(|v| Value::String(v.clone()))
                .unwrap_or(Value::Null);
        }
        let mut map = Map::new();
        for field in &schema.fields {
            map.insert(field.name.clone(), self.mock_field(field, schemas, depth));
        }
        Value::Object(map)
    }

    fn mock_field(
        &self,
        field: &Field,
        schemas: &BTreeMap<String, Schema>,
        depth: usize,
    ) -> Value {
        // Prefer the example value from an `@example` doc tag
        if self.use_example_tag {
            if let Some(example) = &field.example {
                return serde_json::from_str(example)
                    .unwrap_or_else(|_| Value::String(example.clone()));
            }
        }
        self.mock_type(&field.ty, schemas, depth)
    }

    /// Generate a sample value for a type reference
    pub fn mock_type(&self, ty: &TypeRef, schemas: &BTreeMap<String, Schema>, depth: usize) -> Value {
        let ty = ty.strip_option();
        if ty.is_vec() {
            let item = ty
                .inner()
                .map(|inner| self.mock_type(inner, schemas, depth + 1))
                .unwrap_or(Value::Null);
            return Value::Array(vec![item]);
        }
        if ty.is_map() {
            let mut map = Map::new();
            if let Some(value_ty) = ty.map_value() {
                map.insert("key".to_string(), self.mock_type(value_ty, schemas, depth + 1));
            }
            return Value::Object(map);
        }
        match ty.name.as_str() {
            // smart-doc uses an empty string as the default value for string types
            "String" | "char" => Value::String(String::new()),
            "bool" => Value::Bool(false),
            "f32" | "f64" => json!(0.0),
            "i8" | "i16" | "i32" | "i64" | "i128" | "isize" | "u8" | "u16" | "u32" | "u64"
            | "u128" | "usize" => json!(0),
            "Uuid" => Value::String("00000000-0000-0000-0000-000000000000".to_string()),
            _ => {
                if depth >= self.max_depth {
                    return Value::Object(Map::new());
                }
                if let Some(schema) = schemas.get(&ty.name) {
                    return self.mock_schema_at(schema, schemas, depth + 1);
                }
                if ty.generics.is_empty() {
                    Value::String(ty.name.clone())
                } else {
                    Value::Object(Map::new())
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use smart_doc_core::model::ApiDoc;

    use super::*;

    #[test]
    fn mocks_nested_schema() {
        let doc = ApiDoc {
            schemas: BTreeMap::from([
                (
                    "Address".to_string(),
                    Schema {
                        name: "Address".to_string(),
                        fields: vec![Field {
                            name: "city".to_string(),
                            ty: TypeRef::new("String"),
                            required: true,
                            ..Default::default()
                        }],
                        ..Default::default()
                    },
                ),
                (
                    "User".to_string(),
                    Schema {
                        name: "User".to_string(),
                        fields: vec![
                            Field {
                                name: "id".to_string(),
                                ty: TypeRef::new("i64"),
                                required: true,
                                ..Default::default()
                            },
                            Field {
                                name: "tags".to_string(),
                                ty: TypeRef::vec(TypeRef::new("String")),
                                ..Default::default()
                            },
                            Field {
                                name: "address".to_string(),
                                ty: TypeRef::option(TypeRef::new("Address")),
                                ..Default::default()
                            },
                        ],
                        ..Default::default()
                    },
                ),
            ]),
            ..Default::default()
        };
        let generator = MockGenerator::new(&MockConfig::default());
        let user = generator.mock_schema(doc.schemas.get("User").unwrap(), &doc.schemas);
        assert_eq!(
            user,
            json!({
                "id": 0,
                "tags": [""],
                "address": { "city": "" }
            })
        );
    }
}
