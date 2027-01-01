//! Global symbol table: collects all struct / enum / function definitions
//! and converts named types into `Schema`s

use std::collections::{BTreeMap, HashMap};

use smart_doc_core::model::{Field, Schema, TypeRef};
use smart_doc_parser::ast::{EnumDef, FnDef, StructDef};
use smart_doc_parser::comment::parse_tags;
use smart_doc_parser::serde_attr::{SerdeAttr, rename_all};

use crate::generic::GenericEnv;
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
        self.schema_with_args(name, &[])
    }

    /// Resolve the schema for a type reference including generic arguments:
    /// `Vec<T>` resolves to the item schema, `ApiResult<User>` substitutes `T` with `User`
    pub fn schema_of(&self, ty: &TypeRef) -> Option<Schema> {
        let ty = ty.strip_option();
        let target = if ty.is_vec() { ty.inner()? } else { ty };
        self.schema_with_args(&target.name, &target.generics)
    }

    fn schema_with_args(&self, name: &str, args: &[TypeRef]) -> Option<Schema> {
        if let Some(def) = self.structs.get(name) {
            let container = SerdeAttr::parse(&def.attrs);
            let mut env = GenericEnv::new();
            env.bind_all(&def.generics, args);
            let mut fields = Vec::with_capacity(def.fields.len());
            for field in &def.fields {
                let mut attr = SerdeAttr::parse(&field.attrs);
                if attr.is_skipped() {
                    continue;
                }
                if attr.rename.is_none() && attr.rename_all.is_none() {
                    attr.rename_all = container.rename_all.clone();
                }
                // Substitute generic parameters, e.g. `T` -> `Product` in `Page<Product>`
                let ty = env.substitute(&to_type_ref(&field.ty));
                // `#[serde(flatten)]`: inline the fields of the flattened struct
                // (the Rust equivalent of inheriting shared base fields)
                if attr.flatten {
                    let base_ty = ty.strip_option();
                    if let Some(base) = self.schema_with_args(&base_ty.name, &base_ty.generics) {
                        fields.extend(base.fields);
                        continue;
                    }
                }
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

    #[test]
    fn schema_of_substitutes_generic_arguments() {
        let file: syn::File = syn::parse_str(
            r#"
            /// Paginated result
            pub struct Page<T> {
                /// Total records
                pub total: i64,
                /// Records on this page
                pub list: Vec<T>,
            }

            /// Product
            pub struct Product {
                /// Product ID
                pub id: i64,
            }
            "#,
        )
        .unwrap();
        let mut table = SymbolTable::new();
        for def in smart_doc_parser::ast::extract_structs(&file, Path::new("src/page.rs")) {
            table.insert_struct(def);
        }

        let ty = TypeRef::generic("Page", vec![TypeRef::new("Product")]);
        let schema = table.schema_of(&ty).unwrap();
        assert_eq!(schema.name, "Page");
        let list = schema.fields.iter().find(|f| f.name == "list").unwrap();
        assert!(list.ty.is_vec());
        assert_eq!(list.ty.inner().unwrap().name, "Product");

        // Vec<T> resolves to the item schema
        let items = TypeRef::vec(TypeRef::new("Product"));
        assert_eq!(table.schema_of(&items).unwrap().name, "Product");
    }

    #[test]
    fn camel_case_request_dto_schema() {
        let file: syn::File = syn::parse_str(
            r#"
            /// Create user request
            #[derive(Deserialize)]
            #[serde(rename_all = "camelCase")]
            pub struct CreateUserReq {
                /// Username
                pub user_name: String,
                /// Email address
                pub email: String,
                /// Age (optional)
                pub age: Option<u32>,
            }
            "#,
        )
        .unwrap();
        let mut table = SymbolTable::new();
        for def in smart_doc_parser::ast::extract_structs(&file, Path::new("src/users.rs")) {
            table.insert_struct(def);
        }
        let schema = table.schema("CreateUserReq").unwrap();
        let names: Vec<&str> = schema.fields.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, vec!["userName", "email", "age"]);
        assert!(schema.fields[0].required);
        assert!(schema.fields[1].required);
        // `Option<u32>` marks the field as optional
        assert!(!schema.fields[2].required);
        assert_eq!(schema.fields[2].ty.name, "Option");
        assert_eq!(schema.fields[2].ty.inner().unwrap().name, "u32");
    }

    #[test]
    fn flattens_serde_flatten_fields() {
        let file: syn::File = syn::parse_str(
            r#"
            /// Base entity
            pub struct BaseEntity {
                /// Record ID
                pub id: i64,
                /// Creation time
                pub created_at: String,
            }

            /// Device
            #[serde(rename_all = "camelCase")]
            pub struct Device {
                #[serde(flatten)]
                pub base: BaseEntity,
                /// Display name
                pub name: String,
            }
            "#,
        )
        .unwrap();
        let mut table = SymbolTable::new();
        for def in smart_doc_parser::ast::extract_structs(&file, Path::new("src/device.rs")) {
            table.insert_struct(def);
        }
        let schema = table.schema("Device").unwrap();
        let names: Vec<&str> = schema.fields.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, vec!["id", "created_at", "name"]);
        // Flattened fields keep their own docs
        assert_eq!(schema.fields[0].description, "Record ID");
    }
}
