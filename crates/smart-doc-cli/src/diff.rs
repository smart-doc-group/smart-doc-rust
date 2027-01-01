//! API compatibility diff: decide whether changes relative to the baseline break compatibility

use std::collections::BTreeMap;

use smart_doc_core::model::{Api, ApiDoc, Field, TypeRef};

/// Change severity
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    /// Breaking change (may affect existing callers)
    Breaking,
    /// Compatible change
    Compatible,
}

/// A single change
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub kind: ChangeKind,
    /// Change location, e.g. `DELETE /users/{id}`, `User.email`
    pub target: String,
    pub message: String,
}

impl Change {
    fn breaking(target: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            kind: ChangeKind::Breaking,
            target: target.into(),
            message: message.into(),
        }
    }

    fn compatible(target: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            kind: ChangeKind::Compatible,
            target: target.into(),
            message: message.into(),
        }
    }
}

type ApiKey = (String, String);

fn api_key(api: &Api) -> ApiKey {
    (api.method.as_str().to_string(), api.path.clone())
}

/// Compare the baseline document against the current document;
/// returns all changes (breaking changes first)
pub fn diff_docs(baseline: &ApiDoc, current: &ApiDoc) -> Vec<Change> {
    let mut changes = Vec::new();
    diff_apis(baseline, current, &mut changes);
    diff_schemas(baseline, current, &mut changes);
    changes.sort_by(|a, b| {
        let rank = |c: &Change| if c.kind == ChangeKind::Breaking { 0u8 } else { 1 };
        (rank(a), &a.target, &a.message).cmp(&(rank(b), &b.target, &b.message))
    });
    changes
}

fn diff_apis(baseline: &ApiDoc, current: &ApiDoc, out: &mut Vec<Change>) {
    let old_apis: BTreeMap<ApiKey, &Api> =
        baseline.apis.iter().map(|a| (api_key(a), a)).collect();
    let new_apis: BTreeMap<ApiKey, &Api> = current.apis.iter().map(|a| (api_key(a), a)).collect();

    for (key, old) in &old_apis {
        let target = format!("{} {}", key.0, key.1);
        match new_apis.get(key) {
            None => out.push(Change::breaking(target, "endpoint removed")),
            Some(new) => {
                let old_vars: Vec<&str> = old
                    .path_variables
                    .iter()
                    .map(|f| f.name.as_str())
                    .collect();
                let new_vars: Vec<&str> = new
                    .path_variables
                    .iter()
                    .map(|f| f.name.as_str())
                    .collect();
                for var in &old_vars {
                    if !new_vars.contains(var) {
                        out.push(Change::breaking(
                            target.clone(),
                            format!("path parameter `{var}` removed"),
                        ));
                    }
                }
                for var in &new_vars {
                    if !old_vars.contains(var) {
                        out.push(Change::breaking(
                            target.clone(),
                            format!("path parameter `{var}` added"),
                        ));
                    }
                }
                // TODO: once framework adapters parse request bodies / responses, compare them here too
            }
        }
    }
    for key in new_apis.keys() {
        if !old_apis.contains_key(key) {
            out.push(Change::compatible(
                format!("{} {}", key.0, key.1),
                "new endpoint",
            ));
        }
    }
}

fn diff_schemas(baseline: &ApiDoc, current: &ApiDoc, out: &mut Vec<Change>) {
    for (name, old) in &baseline.schemas {
        let Some(new) = current.schemas.get(name) else {
            out.push(Change::breaking(name.clone(), "data model removed"));
            continue;
        };
        match (old.is_enum(), new.is_enum()) {
            (true, true) => {
                for value in &old.enum_values {
                    if !new.enum_values.contains(value) {
                        out.push(Change::breaking(
                            name.clone(),
                            format!("enum value `{value}` removed"),
                        ));
                    }
                }
                for value in &new.enum_values {
                    if !old.enum_values.contains(value) {
                        out.push(Change::compatible(
                            name.clone(),
                            format!("enum value `{value}` added"),
                        ));
                    }
                }
            }
            (false, false) => diff_fields(name, &old.fields, &new.fields, out),
            (true, false) => out.push(Change::breaking(name.clone(), "type changed from enum to struct")),
            (false, true) => out.push(Change::breaking(name.clone(), "type changed from struct to enum")),
        }
    }
    for name in current.schemas.keys() {
        if !baseline.schemas.contains_key(name) {
            out.push(Change::compatible(name.clone(), "new data model"));
        }
    }
}

fn diff_fields(schema: &str, old_fields: &[Field], new_fields: &[Field], out: &mut Vec<Change>) {
    let old_map: BTreeMap<&str, &Field> =
        old_fields.iter().map(|f| (f.name.as_str(), f)).collect();
    let new_map: BTreeMap<&str, &Field> =
        new_fields.iter().map(|f| (f.name.as_str(), f)).collect();

    for (name, old) in &old_map {
        let target = format!("{schema}.{name}");
        match new_map.get(name) {
            None => out.push(Change::breaking(target, "field removed")),
            Some(new) => {
                let old_ty = type_display(&old.ty);
                let new_ty = type_display(&new.ty);
                if old_ty != new_ty {
                    out.push(Change::breaking(
                        target.clone(),
                        format!("field type changed from {old_ty} to {new_ty}"),
                    ));
                }
                if !old.required && new.required {
                    out.push(Change::breaking(
                        target.clone(),
                        "field changed from optional to required",
                    ));
                }
                if old.required && !new.required {
                    out.push(Change::compatible(
                        target.clone(),
                        "field changed from required to optional",
                    ));
                }
            }
        }
    }
    for (name, new) in &new_map {
        if old_map.contains_key(name) {
            continue;
        }
        let target = format!("{schema}.{name}");
        if new.required {
            out.push(Change::breaking(target, "required field added"));
        } else {
            out.push(Change::compatible(target, "optional field added"));
        }
    }
}

fn type_display(ty: &TypeRef) -> String {
    if ty.generics.is_empty() {
        ty.name.clone()
    } else {
        let generics = ty
            .generics
            .iter()
            .map(type_display)
            .collect::<Vec<_>>()
            .join(", ");
        format!("{}<{}>", ty.name, generics)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use smart_doc_core::model::{Api, ApiDoc, Field, HttpMethod, Schema, TypeRef};

    use super::*;

    fn api(method: HttpMethod, path: &str) -> Api {
        Api {
            name: "handler".to_string(),
            method,
            path: path.to_string(),
            ..Default::default()
        }
    }

    fn field(name: &str, ty: TypeRef, required: bool) -> Field {
        Field {
            name: name.to_string(),
            ty,
            required,
            ..Default::default()
        }
    }

    fn user_schema(fields: Vec<Field>) -> Schema {
        Schema {
            name: "User".to_string(),
            fields,
            ..Default::default()
        }
    }

    #[test]
    fn detects_removed_api_as_breaking() {
        let old = ApiDoc {
            apis: vec![
                api(HttpMethod::Get, "/users"),
                api(HttpMethod::Delete, "/users/{id}"),
            ],
            ..Default::default()
        };
        let new = ApiDoc {
            apis: vec![
                api(HttpMethod::Get, "/users"),
                api(HttpMethod::Post, "/orders"),
            ],
            ..Default::default()
        };
        let changes = diff_docs(&old, &new);
        assert!(changes.iter().any(|c| c.kind == ChangeKind::Breaking
            && c.target == "DELETE /users/{id}"
            && c.message == "endpoint removed"));
        assert!(changes.iter().any(|c| c.kind == ChangeKind::Compatible
            && c.target == "POST /orders"
            && c.message == "new endpoint"));
        // Breaking changes come first
        assert_eq!(changes[0].kind, ChangeKind::Breaking);
    }

    #[test]
    fn detects_field_changes() {
        let old = ApiDoc {
            schemas: BTreeMap::from([(
                "User".to_string(),
                user_schema(vec![
                    field("id", TypeRef::new("i64"), true),
                    field("email", TypeRef::new("String"), false),
                    field("name", TypeRef::new("String"), true),
                ]),
            )]),
            ..Default::default()
        };
        let new = ApiDoc {
            schemas: BTreeMap::from([(
                "User".to_string(),
                user_schema(vec![
                    field("id", TypeRef::new("String"), true),        // type changed
                    field("email", TypeRef::new("String"), true),     // optional -> required
                    field("age", TypeRef::new("i32"), true),          // required field added
                    field("nickname", TypeRef::new("String"), false), // optional field added
                ]),
            )]),
            ..Default::default()
        };
        let changes = diff_docs(&old, &new);
        assert!(changes.iter().any(|c| c.target == "User.id"
            && c.kind == ChangeKind::Breaking
            && c.message.contains("i64") && c.message.contains("String")));
        assert!(changes
            .iter()
            .any(|c| c.target == "User.name" && c.message == "field removed"));
        assert!(changes.iter().any(|c| c.target == "User.email"
            && c.message == "field changed from optional to required"));
        assert!(changes
            .iter()
            .any(|c| c.target == "User.age" && c.kind == ChangeKind::Breaking));
        assert!(changes
            .iter()
            .any(|c| c.target == "User.nickname" && c.kind == ChangeKind::Compatible));
    }

    #[test]
    fn detects_enum_changes() {
        let old = ApiDoc {
            schemas: BTreeMap::from([(
                "Status".to_string(),
                Schema {
                    name: "Status".to_string(),
                    enum_values: vec!["active".to_string(), "disabled".to_string()],
                    ..Default::default()
                },
            )]),
            ..Default::default()
        };
        let new = ApiDoc {
            schemas: BTreeMap::from([(
                "Status".to_string(),
                Schema {
                    name: "Status".to_string(),
                    enum_values: vec!["active".to_string(), "locked".to_string()],
                    ..Default::default()
                },
            )]),
            ..Default::default()
        };
        let changes = diff_docs(&old, &new);
        assert!(changes
            .iter()
            .any(|c| c.kind == ChangeKind::Breaking && c.message.contains("disabled")));
        assert!(changes
            .iter()
            .any(|c| c.kind == ChangeKind::Compatible && c.message.contains("locked")));
    }

    #[test]
    fn identical_docs_have_no_changes() {
        let doc = ApiDoc {
            apis: vec![api(HttpMethod::Get, "/users")],
            ..Default::default()
        };
        assert!(diff_docs(&doc, &doc).is_empty());
    }
}
