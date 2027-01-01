//! High-level AST summaries: extract struct, enum and function definitions from a syn syntax tree

use std::path::{Path, PathBuf};

use proc_macro2::Span;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::{Attribute, Item, Meta, Token};

use crate::comment::{doc_text, parse_tags};

/// Struct summary
#[derive(Debug, Clone)]
pub struct StructDef {
    pub name: String,
    pub doc: String,
    pub attrs: Vec<Attribute>,
    /// Derive list, e.g. `["Serialize", "Deserialize", "Debug"]`
    pub derives: Vec<String>,
    /// Type parameter names, e.g. `["T"]`
    pub generics: Vec<String>,
    pub fields: Vec<FieldDef>,
    pub file: PathBuf,
    pub line: usize,
}

/// Struct field summary
#[derive(Debug, Clone)]
pub struct FieldDef {
    pub name: String,
    pub ty: syn::Type,
    pub doc: String,
    pub attrs: Vec<Attribute>,
    pub line: usize,
}

/// Enum summary
#[derive(Debug, Clone)]
pub struct EnumDef {
    pub name: String,
    pub doc: String,
    pub attrs: Vec<Attribute>,
    pub derives: Vec<String>,
    pub variants: Vec<VariantDef>,
    pub file: PathBuf,
    pub line: usize,
}

/// Enum variant summary
#[derive(Debug, Clone)]
pub struct VariantDef {
    pub name: String,
    pub doc: String,
    pub attrs: Vec<Attribute>,
}

/// Function summary
#[derive(Debug, Clone)]
pub struct FnDef {
    pub name: String,
    pub doc: String,
    pub attrs: Vec<Attribute>,
    pub sig: syn::Signature,
    pub file: PathBuf,
    pub line: usize,
}

/// Extract all structs in the file (including those in inline modules, skipping `#[cfg(test)]` modules)
pub fn extract_structs(file: &syn::File, path: &Path) -> Vec<StructDef> {
    let mut out = Vec::new();
    walk_items(&file.items, &mut |item| {
        if let Item::Struct(item) = item {
            out.push(struct_def(item, path));
        }
    });
    out
}

/// Extract all enums in the file
pub fn extract_enums(file: &syn::File, path: &Path) -> Vec<EnumDef> {
    let mut out = Vec::new();
    walk_items(&file.items, &mut |item| {
        if let Item::Enum(item) = item {
            out.push(enum_def(item, path));
        }
    });
    out
}

/// Extract all functions in the file
pub fn extract_fns(file: &syn::File, path: &Path) -> Vec<FnDef> {
    let mut out = Vec::new();
    walk_items(&file.items, &mut |item| {
        if let Item::Fn(item) = item {
            if has_cfg_test(&item.attrs) {
                return;
            }
            out.push(FnDef {
                name: item.sig.ident.to_string(),
                // Plain description before tags only; `@param` / `@since` etc. are parsed separately
                doc: parse_tags(&item.attrs).description,
                attrs: item.attrs.clone(),
                sig: item.sig.clone(),
                file: path.to_path_buf(),
                line: line_of(item.sig.ident.span()),
            });
        }
    });
    out
}

/// Walk items recursively, descending into inline modules (`mod foo { ... }`)
/// and skipping `#[cfg(test)]` modules
fn walk_items<'a>(items: &'a [Item], f: &mut impl FnMut(&'a Item)) {
    for item in items {
        f(item);
        if let Item::Mod(item_mod) = item {
            if has_cfg_test(&item_mod.attrs) {
                continue;
            }
            if let Some((_, inner)) = &item_mod.content {
                walk_items(inner, f);
            }
        }
    }
}

fn struct_def(item: &syn::ItemStruct, path: &Path) -> StructDef {
    let fields = item
        .fields
        .iter()
        .enumerate()
        .map(|(i, field)| {
            let name = field
                .ident
                .as_ref()
                .map(|ident| ident.to_string())
                .unwrap_or_else(|| i.to_string());
            FieldDef {
                name,
                ty: field.ty.clone(),
                doc: doc_text(&field.attrs),
                attrs: field.attrs.clone(),
                line: line_of(field.span()),
            }
        })
        .collect();
    let derives = derives_of(&item.attrs);
    StructDef {
        name: item.ident.to_string(),
        doc: doc_text(&item.attrs),
        attrs: item.attrs.clone(),
        derives,
        generics: item
            .generics
            .type_params()
            .map(|p| p.ident.to_string())
            .collect(),
        fields,
        file: path.to_path_buf(),
        line: line_of(item.ident.span()),
    }
}

fn enum_def(item: &syn::ItemEnum, path: &Path) -> EnumDef {
    let variants = item
        .variants
        .iter()
        .map(|v| VariantDef {
            name: v.ident.to_string(),
            doc: doc_text(&v.attrs),
            attrs: v.attrs.clone(),
        })
        .collect();
    let derives = derives_of(&item.attrs);
    EnumDef {
        name: item.ident.to_string(),
        doc: doc_text(&item.attrs),
        attrs: item.attrs.clone(),
        derives,
        variants,
        file: path.to_path_buf(),
        line: line_of(item.ident.span()),
    }
}

/// Extract trait names from `#[derive(...)]` (last path segment only)
fn derives_of(attrs: &[Attribute]) -> Vec<String> {
    let mut out = Vec::new();
    for attr in attrs {
        if !attr.path().is_ident("derive") {
            continue;
        }
        if let Meta::List(list) = &attr.meta {
            if let Ok(paths) = list.parse_args_with(Punctuated::<syn::Path, Token![,]>::parse_terminated)
            {
                out.extend(
                    paths
                        .iter()
                        .filter_map(|p| p.segments.last().map(|s| s.ident.to_string())),
                );
            }
        }
    }
    out
}

/// Whether the item carries `#[cfg(test)]`
fn has_cfg_test(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("cfg")
            && matches!(&attr.meta, Meta::List(list) if list.tokens.to_string().contains("test"))
    })
}

/// Line number of a syntax element
pub fn line_of(span: Span) -> usize {
    span.start().line
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(src: &str) -> syn::File {
        syn::parse_str(src).unwrap()
    }

    #[test]
    fn extracts_struct_and_fields() {
        let file = parse(
            r#"
            /// User information
            #[derive(Debug, Serialize, Deserialize)]
            pub struct User {
                /// User ID
                pub id: i64,
                pub name: String,
            }
            "#,
        );
        let structs = extract_structs(&file, Path::new("src/user.rs"));
        assert_eq!(structs.len(), 1);
        let user = &structs[0];
        assert_eq!(user.name, "User");
        assert_eq!(user.doc, "User information");
        assert_eq!(user.derives, vec!["Debug", "Serialize", "Deserialize"]);
        assert_eq!(user.fields.len(), 2);
        assert_eq!(user.fields[0].name, "id");
        assert_eq!(user.fields[0].doc, "User ID");
    }

    #[test]
    fn skips_cfg_test_module() {
        let file = parse(
            r#"
            pub fn real_handler() {}

            #[cfg(test)]
            mod tests {
                fn helper() {}
                struct TestDto { x: i32 }
            }
            "#,
        );
        assert_eq!(extract_fns(&file, Path::new("src/lib.rs")).len(), 1);
        assert!(extract_structs(&file, Path::new("src/lib.rs")).is_empty());
    }

    #[test]
    fn extracts_enum_variants() {
        let file = parse(
            r#"
            /// Status
            #[derive(Serialize)]
            #[serde(rename_all = "snake_case")]
            pub enum Status {
                /// In progress
                InProgress,
                Done,
            }
            "#,
        );
        let enums = extract_enums(&file, Path::new("src/status.rs"));
        assert_eq!(enums.len(), 1);
        assert_eq!(enums[0].variants.len(), 2);
        assert_eq!(enums[0].variants[0].doc, "In progress");
        assert_eq!(enums[0].derives, vec!["Serialize"]);
    }
}
