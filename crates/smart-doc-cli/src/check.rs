//! API documentation completeness checks

use std::collections::BTreeSet;

use smart_doc_core::model::ApiDoc;

/// A documentation completeness issue
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    /// Issue location, e.g. `GET /users/{id}`, `User.email`
    pub target: String,
    pub message: String,
}

/// Check API documentation completeness:
/// - endpoint without documentation
/// - duplicate route definitions
/// - path parameter without a description (can be supplied with `@param`)
/// - data model (struct) without documentation
/// - field without documentation
pub fn check_doc(doc: &ApiDoc) -> Vec<Issue> {
    let mut issues = Vec::new();
    let mut seen_routes = BTreeSet::new();

    for api in &doc.apis {
        let target = format!("{} {}", api.method, api.path);
        if !seen_routes.insert((api.method.as_str(), api.path.as_str())) {
            issues.push(Issue {
                target: target.clone(),
                message: "duplicate route definition".to_string(),
            });
        }
        if api.description.trim().is_empty() {
            issues.push(Issue {
                target: target.clone(),
                message: "missing documentation for endpoint".to_string(),
            });
        }
        for var in &api.path_variables {
            if var.description.trim().is_empty() {
                issues.push(Issue {
                    target: format!("{target} ({})", var.name),
                    message: "missing description for path parameter (add @param to the doc comment)"
                        .to_string(),
                });
            }
        }
    }

    for (name, schema) in &doc.schemas {
        if schema.description.trim().is_empty() {
            issues.push(Issue {
                target: name.clone(),
                message: "missing documentation for data model".to_string(),
            });
        }
        for field in &schema.fields {
            if field.description.trim().is_empty() {
                issues.push(Issue {
                    target: format!("{name}.{}", field.name),
                    message: "missing documentation for field".to_string(),
                });
            }
        }
    }
    issues
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use smart_doc_core::model::{Api, Field, HttpMethod, Schema, TypeRef};

    use super::*;

    #[test]
    fn reports_missing_descriptions_and_duplicates() {
        let doc = ApiDoc {
            apis: vec![
                Api {
                    name: "a".to_string(),
                    method: HttpMethod::Get,
                    path: "/users".to_string(),
                    ..Default::default()
                },
                Api {
                    name: "b".to_string(),
                    method: HttpMethod::Get,
                    path: "/users".to_string(),
                    description: "Duplicate route".to_string(),
                    ..Default::default()
                },
            ],
            schemas: BTreeMap::from([(
                "User".to_string(),
                Schema {
                    name: "User".to_string(),
                    fields: vec![Field {
                        name: "id".to_string(),
                        ty: TypeRef::new("i64"),
                        required: true,
                        ..Default::default()
                    }],
                    ..Default::default()
                },
            )]),
            ..Default::default()
        };
        let issues = check_doc(&doc);
        assert!(
            issues.iter().any(|i| i.target == "GET /users"
                && i.message.contains("missing documentation for endpoint"))
        );
        assert!(issues.iter().any(|i| i.message.contains("duplicate route")));
        assert!(
            issues.iter().any(|i| i.target == "User"
                && i.message.contains("data model"))
        );
        assert!(
            issues.iter().any(|i| i.target == "User.id"
                && i.message.contains("field"))
        );
    }

    #[test]
    fn passes_complete_doc() {
        let doc = ApiDoc {
            apis: vec![Api {
                name: "a".to_string(),
                method: HttpMethod::Get,
                path: "/users".to_string(),
                description: "List users".to_string(),
                ..Default::default()
            }],
            schemas: BTreeMap::from([(
                "User".to_string(),
                Schema {
                    name: "User".to_string(),
                    description: "User information".to_string(),
                    fields: vec![Field {
                        name: "id".to_string(),
                        ty: TypeRef::new("i64"),
                        required: true,
                        description: "User ID".to_string(),
                        ..Default::default()
                    }],
                    ..Default::default()
                },
            )]),
            ..Default::default()
        };
        assert!(check_doc(&doc).is_empty());
    }
}
