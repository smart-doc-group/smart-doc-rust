//! Attribute macro helpers: lookup attributes and parse `#[attr(a, b = "x")]` style arguments

use syn::punctuated::Punctuated;
use syn::{Attribute, Expr, Lit, Meta, Token};

/// Last path segment of an attribute, e.g. `actix_web::get` -> `get`
pub fn attr_name(attr: &Attribute) -> String {
    attr.path()
        .segments
        .last()
        .map(|s| s.ident.to_string())
        .unwrap_or_default()
}

/// Find the first attribute matching the name (last path segment)
pub fn find<'a>(attrs: &'a [Attribute], name: &str) -> Option<&'a Attribute> {
    attrs.iter().find(|a| attr_name(a) == name)
}

/// Find all attributes matching the name
pub fn find_all<'a>(attrs: &'a [Attribute], name: &str) -> Vec<&'a Attribute> {
    attrs.iter().filter(|a| attr_name(a) == name).collect()
}

/// Whether an attribute with the given name exists
pub fn has(attrs: &[Attribute], name: &str) -> bool {
    find(attrs, name).is_some()
}

/// Attribute arguments: positional arguments + named arguments
/// (in source order, repeated named arguments preserved)
#[derive(Debug, Clone, Default)]
pub struct AttrArgs {
    pub positionals: Vec<String>,
    pub named: Vec<(String, String)>,
}

impl AttrArgs {
    /// Parse arguments of the form `#[attr("/users", method = "GET", tag = "user")]`
    pub fn parse(attr: &Attribute) -> Self {
        let mut args = AttrArgs::default();
        let Meta::List(list) = &attr.meta else {
            return args;
        };
        let Ok(exprs) =
            list.parse_args_with(Punctuated::<Expr, Token![,]>::parse_terminated)
        else {
            return args;
        };
        for expr in exprs {
            match expr {
                Expr::Assign(assign) => {
                    let Expr::Path(left) = *assign.left else {
                        continue;
                    };
                    args.named
                        .push((path_to_string(&left.path), expr_to_string(&assign.right)));
                }
                other => args.positionals.push(expr_to_string(&other)),
            }
        }
        args
    }

    /// Value of the first named argument
    pub fn get(&self, key: &str) -> Option<&str> {
        self.named
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    /// Repeated named arguments, e.g. `method = "GET", method = "POST"`
    pub fn get_all(&self, key: &str) -> Vec<&str> {
        self.named
            .iter()
            .filter(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
            .collect()
    }

    /// First positional argument
    pub fn first_positional(&self) -> Option<&str> {
        self.positionals.first().map(String::as_str)
    }
}

fn path_to_string(path: &syn::Path) -> String {
    path.segments
        .iter()
        .map(|s| s.ident.to_string())
        .collect::<Vec<_>>()
        .join("::")
}

fn expr_to_string(expr: &Expr) -> String {
    match expr {
        Expr::Lit(lit) => match &lit.lit {
            Lit::Str(s) => s.value(),
            Lit::Int(i) => i.base10_digits().to_string(),
            Lit::Float(f) => f.base10_digits().to_string(),
            Lit::Bool(b) => b.value.to_string(),
            Lit::Char(c) => c.value().to_string(),
            _ => String::new(),
        },
        Expr::Path(p) => path_to_string(&p.path),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_route_like_args() {
        let attr: Attribute =
            syn::parse_quote!(#[route("/users/{id}", method = "GET", method = "POST")]);
        let args = AttrArgs::parse(&attr);
        assert_eq!(args.first_positional(), Some("/users/{id}"));
        assert_eq!(args.get_all("method"), vec!["GET", "POST"]);
        assert_eq!(args.get("method"), Some("GET"));
    }

    #[test]
    fn parses_smart_doc_like_args() {
        let attr: Attribute = syn::parse_quote!(
            #[smart_doc(method = "DELETE", path = "/users/{id}", tag = "user")]
        );
        let args = AttrArgs::parse(&attr);
        assert_eq!(args.get("method"), Some("DELETE"));
        assert_eq!(args.get("path"), Some("/users/{id}"));
        assert_eq!(args.get("tag"), Some("user"));
    }

    #[test]
    fn attr_name_uses_last_segment() {
        let attr: Attribute = syn::parse_quote!(#[actix_web::get("/hello")]);
        assert_eq!(attr_name(&attr), "get");
        assert!(has(&[attr.clone()], "get"));
        assert!(!has(&[attr], "route"));
    }
}
