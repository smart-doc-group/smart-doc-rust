//! Global symbol table: collects all struct / enum / function definitions
//! and converts named types into `Schema`s

use std::collections::{BTreeMap, HashMap};

use smart_doc_core::model::{Field, Schema};
use smart_doc_parser::ast::{EnumDef, FnDef, StructDef};
use smart_doc_parser::comment::parse_tags;
use smart_doc_parser::serde_attr::{SerdeAttr, rename_all};

use crate::types::to_type_ref;

/// Global symbol table
#[derive(Debug, Default)]
pub struct SymbolTable {
    structs: HashMap<String, StructDef>,
    enums: HashMap<String, EnumDef>,
    fns: HashMap<String, FnDef>,
}

impl SymbolTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert_struct(&mut self, def: StructDef) {
        self.structs.insert(def.name.clone(), def);
    }

    pub fn insert_enum(&mut self, def: EnumDef) {
        self.enums.insert(def.name.clone(), def);
    }

    pub fn insert_fn(&mut self, def: FnDef) {
        self.fns.insert(def.name.clone(), def);
    }

    pub fn get_struct(&self, name: &str) -> Option<&StructDef> {
        self.structs.get(name)
    }

    pub fn get_enum(&self, name: &str) -> Option<&EnumDef> {
        self.enums.get(name)
    }

    pub fn get_fn(&self, name: &str) -> Option<&FnDef> {
        self.fns.get(name)
    }

    /// Convert a named type (struct or enum) into a `Schema`; returns `None` if not found
    pub fn schema(&self, name: &str) -> Option<Schema> {
        if let Some(def) = self.structs.get(name) {
            let container = SerdeAttr::parse(&def.attrs);
            let mut fields = Vec::with_capacity(def.fields.len());
            for field in &def.fields {
                let mut attr = SerdeAttr::parse(&field.attrs);
                if attr.is_skipped() {
                    continue;
                }
                if attr.rename.is_none() && attr.rename_all.is_none() {
                    attr.rename_all = container.rename_all.clone();
                }
                let ty = to_type_ref(&field.ty);
                let tags = parse_tags(&field.attrs);
                let required = !ty.is_option() && !attr.default;
                fields.push(Field {
                    name: attr.field_name(&field.name),
                    required,
                    ty,
                    // Plain description before tags only, so `@example` etc. do not leak into it
                    description: tags.description,
                    example: tags.example,
                    default_value: None,
                });
            }
            return Some(Schema {
                name: def.name.clone(),
                description: def.doc.clone(),
                fields,
                enum_values: Vec::new(),
            });
        }

        if let Some(def) = self.enums.get(name) {
            let container = SerdeAttr::parse(&def.attrs);
            let mut enum_values = Vec::new();
            for variant in &def.variants {
                let attr = SerdeAttr::parse(&variant.attrs);
                if attr.skip {
                    continue;
                }
                let value = match (&attr.rename, &container.rename_all) {
                    (Some(rename), _) => rename.clone(),
                    (None, Some(rule)) => rename_all(&variant.name, rule),
                    (None, None) => variant.name.clone(),
                };
                enum_values.push(value);
            }
            return Some(Schema {
                name: def.name.clone(),
                description: def.doc.clone(),
                fields: Vec::new(),
                enum_values,
            });
        }

        None
    }

    /// Convert all structs / enums into a `Schema` map (sorted by name)
    pub fn all_schemas(&self) -> BTreeMap<String, Schema> {
        let mut names: Vec<&str> = self
            .structs
            .keys()
            .chain(self.enums.keys())
            .map(String::as_str)
            .collect();
        names.sort_unstable();
        let mut out = BTreeMap::new();
        for name in names {
            if let Some(schema) = self.schema(name) {
                out.insert(name.to_string(), schema);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn builds_struct_schema_with_serde_rules() {
        let file: syn::File = syn::parse_str(
            r#"
            /// User information
            #[derive(Serialize)]
            #[serde(rename_all = "camelCase")]
            pub struct User {
                /// User ID
                pub id: i64,
                /// Username
                pub user_name: String,
                /// Email address
                pub email: Option<String>,
                #[serde(skip)]
                pub internal: String,
                #[serde(rename = "created_at")]
                /// Creation time
                /// @example "2024-01-01T00:00:00Z"
                pub created: String,
            }
            "#,
        )
        .unwrap();
        let mut table = SymbolTable::new();
        for def in smart_doc_parser::ast::extract_structs(&file, Path::new("src/user.rs")) {
            table.insert_struct(def);
        }
        let schema = table.schema("User").unwrap();
        assert_eq!(schema.description, "User information");
        let names: Vec<&str> = schema.fields.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, vec!["id", "userName", "email", "created_at"]);

        let email = &schema.fields[2];
        assert!(!email.required);
        assert_eq!(email.ty, smart_doc_core::model::TypeRef::option(smart_doc_core::model::TypeRef::new("String")));

        let created = &schema.fields[3];
        assert_eq!(created.example.as_deref(), Some("\"2024-01-01T00:00:00Z\""));
    }

    #[test]
    fn builds_enum_schema() {
        let file: syn::File = syn::parse_str(
            r#"
            /// Order status
            #[serde(rename_all = "snake_case")]
            pub enum Status {
                InProgress,
                #[serde(rename = "finished")]
                Done,
                #[serde(skip)]
                Legacy,
            }
            "#,
        )
        .unwrap();
        let mut table = SymbolTable::new();
        for def in smart_doc_parser::ast::extract_enums(&file, Path::new("src/status.rs")) {
            table.insert_enum(def);
        }
        let schema = table.schema("Status").unwrap();
        assert!(schema.is_enum());
        assert_eq!(schema.enum_values, vec!["in_progress", "finished"]);
    }
}
