//! `#[serde(...)]` attribute parsing: rename / rename_all / skip / default / flatten etc.

use std::mem;

use syn::punctuated::Punctuated;
use syn::{Attribute, Expr, Lit, Meta, Token};

use crate::attribute::attr_name;

/// Merged `#[serde(...)]` attribute info
#[derive(Debug, Clone, Default)]
pub struct SerdeAttr {
    /// `rename = "xxx"`
    pub rename: Option<String>,
    /// `rename_all = "camelCase"`
    pub rename_all: Option<String>,
    /// `skip`: excluded from both serialization and deserialization
    pub skip: bool,
    pub skip_serializing: bool,
    pub skip_deserializing: bool,
    pub skip_serializing_if: Option<String>,
    /// `default`: field may be omitted during deserialization
    pub default: bool,
    pub flatten: bool,
    pub with: Option<String>,
}

impl SerdeAttr {
    /// Parse and merge all `#[serde(...)]` attributes
    pub fn parse(attrs: &[Attribute]) -> Self {
        let mut out = SerdeAttr::default();
        for attr in attrs {
            if attr_name(attr) != "serde" {
                continue;
            }
            let Meta::List(list) = &attr.meta else {
                continue;
            };
            let Ok(items) = list.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)
            else {
                continue;
            };
            for item in items {
                match item {
                    Meta::Path(path) => match path.get_ident().map(ToString::to_string).as_deref() {
                        Some("skip") => out.skip = true,
                        Some("skip_serializing") => out.skip_serializing = true,
                        Some("skip_deserializing") => out.skip_deserializing = true,
                        Some("default") => out.default = true,
                        Some("flatten") => out.flatten = true,
                        _ => {}
                    },
                    Meta::NameValue(nv) => {
                        let key = nv
                            .path
                            .get_ident()
                            .map(ToString::to_string)
                            .unwrap_or_default();
                        let value = lit_string(&nv.value);
                        match key.as_str() {
                            "rename" => out.rename = value,
                            "rename_all" => out.rename_all = value,
                            "skip_serializing_if" => out.skip_serializing_if = value,
                            // `default = "path"` marks the field as defaultable, like bare `default`
                            "default" => out.default = true,
                            "with" | "serialize_with" | "deserialize_with" => out.with = value,
                            _ => {}
                        }
                    }
                    Meta::List(_) => {}
                }
            }
        }
        out
    }

    /// External name for a field / variant: `rename` takes priority,
    /// otherwise `rename_all` from the container is applied
    pub fn field_name(&self, rust_name: &str) -> String {
        if let Some(rename) = &self.rename {
            return rename.clone();
        }
        if let Some(rule) = &self.rename_all {
            return rename_all(rust_name, rule);
        }
        rust_name.to_string()
    }

    /// Whether this field is skipped for both serialization and deserialization
    pub fn is_skipped(&self) -> bool {
        self.skip || (self.skip_serializing && self.skip_deserializing)
    }
}

fn lit_string(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Lit(lit) => match &lit.lit {
            Lit::Str(s) => Some(s.value()),
            Lit::Bool(b) => Some(b.value.to_string()),
            _ => None,
        },
        _ => None,
    }
}

/// Apply a serde `rename_all` rule to a field name
///
/// Supported: lowercase, UPPERCASE, PascalCase, camelCase, snake_case,
/// SCREAMING_SNAKE_CASE, kebab-case, SCREAMING-KEBAB-CASE
pub fn rename_all(name: &str, rule: &str) -> String {
    let words = split_words(name);
    match rule {
        "lowercase" => words.concat().to_lowercase(),
        "UPPERCASE" => words.concat().to_uppercase(),
        "PascalCase" => words.iter().map(|w| capitalize(w)).collect(),
        "camelCase" => {
            let mut iter = words.iter();
            match iter.next() {
                Some(first) => {
                    let rest: String = iter.map(|w| capitalize(w)).collect();
                    format!("{}{rest}", first.to_lowercase())
                }
                None => String::new(),
            }
        }
        "snake_case" => words
            .iter()
            .map(|w| w.to_lowercase())
            .collect::<Vec<_>>()
            .join("_"),
        "SCREAMING_SNAKE_CASE" => words
            .iter()
            .map(|w| w.to_uppercase())
            .collect::<Vec<_>>()
            .join("_"),
        "kebab-case" => words
            .iter()
            .map(|w| w.to_lowercase())
            .collect::<Vec<_>>()
            .join("-"),
        "SCREAMING-KEBAB-CASE" => words
            .iter()
            .map(|w| w.to_uppercase())
            .collect::<Vec<_>>()
            .join("-"),
        _ => name.to_string(),
    }
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    let mut out: String = first.to_uppercase().collect();
    out.push_str(&chars.as_str().to_lowercase());
    out
}

/// Split an identifier into words: supports underscore separators and camelCase boundaries
fn split_words(name: &str) -> Vec<String> {
    let mut words = Vec::new();
    for part in name.split('_') {
        if part.is_empty() {
            continue;
        }
        let chars: Vec<char> = part.chars().collect();
        let mut cur = String::new();
        for (i, &c) in chars.iter().enumerate() {
            // Lowercase/digit followed by uppercase starts a new word
            if i > 0 && c.is_uppercase() && !chars[i - 1].is_uppercase() && !cur.is_empty() {
                words.push(mem::take(&mut cur));
            }
            cur.push(c);
        }
        if !cur.is_empty() {
            words.push(cur);
        }
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rename_all_converts() {
        assert_eq!(rename_all("user_name", "camelCase"), "userName");
        assert_eq!(rename_all("user_name", "PascalCase"), "UserName");
        assert_eq!(rename_all("userName", "snake_case"), "user_name");
        assert_eq!(rename_all("user_name", "kebab-case"), "user-name");
        assert_eq!(rename_all("user_name", "SCREAMING_SNAKE_CASE"), "USER_NAME");
        assert_eq!(rename_all("user_name", "lowercase"), "username");
    }

    #[test]
    fn parses_serde_container_attr() {
        let item: syn::ItemStruct = syn::parse_quote! {
            #[serde(rename_all = "camelCase", deny_unknown_fields)]
            struct User { id: i64 }
        };
        let attr = SerdeAttr::parse(&item.attrs);
        assert_eq!(attr.rename_all.as_deref(), Some("camelCase"));
        assert_eq!(attr.field_name("user_name"), "userName");
    }

    #[test]
    fn parses_serde_field_attr() {
        let fields: syn::FieldsNamed = syn::parse_quote!({
            #[serde(rename = "uid", default)]
            id: i64,
            #[serde(skip)]
            internal: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            email: Option<String>,
            #[serde(default = "default_role")]
            role: String,
        });
        let parsed: Vec<SerdeAttr> = fields
            .named
            .iter()
            .map(|f| SerdeAttr::parse(&f.attrs))
            .collect();
        assert_eq!(parsed[0].rename.as_deref(), Some("uid"));
        assert!(parsed[0].default);
        assert!(parsed[1].is_skipped());
        assert_eq!(
            parsed[2].skip_serializing_if.as_deref(),
            Some("Option::is_none")
        );
        // `default = "path"` marks the field as defaultable
        assert!(parsed[3].default);
    }
}
