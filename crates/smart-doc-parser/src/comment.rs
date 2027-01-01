//! Doc comment extraction and smart-doc style tag parsing

use syn::Attribute;

/// Extract `///` / `/** ... */` doc comments (one entry per `///` line, trimmed)
pub fn doc_lines(attrs: &[Attribute]) -> Vec<String> {
    let mut lines = Vec::new();
    for attr in attrs {
        if !attr.path().is_ident("doc") {
            continue;
        }
        if let syn::Meta::NameValue(nv) = &attr.meta {
            if let syn::Expr::Lit(lit) = &nv.value {
                if let syn::Lit::Str(s) = &lit.lit {
                    lines.push(s.value().trim().to_string());
                }
            }
        }
    }
    lines
}

/// Doc comment as plain text (newlines preserved)
pub fn doc_text(attrs: &[Attribute]) -> String {
    doc_lines(attrs).join("\n").trim().to_string()
}

/// smart-doc style tags in doc comments
///
/// Supported: `@param name description`, `@return description`, `@since version`,
/// `@deprecated note`, `@example value`, `@ignore` (skip this field/endpoint).
#[derive(Debug, Clone, Default)]
pub struct DocTags {
    /// Plain description before the first tag
    pub description: String,
    /// `@param name description`
    pub params: Vec<(String, String)>,
    pub return_desc: Option<String>,
    pub since: Option<String>,
    pub deprecated: Option<String>,
    pub ignore: bool,
    pub example: Option<String>,
}

/// Parse doc comments: description + `@tag` tags
pub fn parse_tags(attrs: &[Attribute]) -> DocTags {
    parse_tag_lines(&doc_lines(attrs))
}

/// Parse tags from pre-split doc comment lines
pub fn parse_tag_lines(lines: &[String]) -> DocTags {
    let mut tags = DocTags::default();
    let mut description: Vec<&str> = Vec::new();
    // Multi-line tag currently being accumulated (example / return)
    let mut current: Option<&'static str> = None;

    for line in lines {
        if let Some(rest) = line.strip_prefix('@') {
            current = None;
            let (name, value) = match rest.split_once(char::is_whitespace) {
                Some((n, v)) => (n, v.trim()),
                None => (rest, ""),
            };
            match name {
                "param" => {
                    let (pname, pdesc) = match value.split_once(char::is_whitespace) {
                        Some((n, d)) => (n, d.trim()),
                        None => (value, ""),
                    };
                    tags.params.push((pname.to_string(), pdesc.to_string()));
                }
                "return" | "returnValue" => {
                    tags.return_desc = Some(value.to_string());
                    current = Some("return");
                }
                "since" => tags.since = Some(value.to_string()),
                "deprecated" => tags.deprecated = Some(value.to_string()),
                "ignore" => tags.ignore = true,
                "example" => {
                    tags.example = Some(value.to_string());
                    current = Some("example");
                }
                _ => {}
            }
        } else if let Some(tag) = current {
            match tag {
                "example" => {
                    let example = tags.example.get_or_insert_with(String::new);
                    if !example.is_empty() {
                        example.push('\n');
                    }
                    example.push_str(line);
                }
                "return" => {
                    if let Some(desc) = tags.return_desc.as_mut() {
                        desc.push('\n');
                        desc.push_str(line);
                    }
                }
                _ => {}
            }
        } else {
            description.push(line.as_str());
        }
    }
    tags.description = description.join("\n").trim().to_string();
    tags
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_doc_tags() {
        let item: syn::ItemFn = syn::parse_quote! {
            /// List users
            ///
            /// @param id User ID
            /// @return User information
            /// @since 1.0.0
            /// @ignore
            fn get_user() {}
        };
        let tags = parse_tags(&item.attrs);
        assert_eq!(tags.description, "List users");
        assert_eq!(tags.params, vec![("id".to_string(), "User ID".to_string())]);
        assert_eq!(tags.return_desc.as_deref(), Some("User information"));
        assert_eq!(tags.since.as_deref(), Some("1.0.0"));
        assert!(tags.ignore);
    }

    #[test]
    fn multiline_example() {
        let item: syn::ItemStruct = syn::parse_quote! {
            /// User
            /// @example {"id": 1}
            /// @deprecated Use UserV2 instead
            struct User {
                /// User ID
                id: i64,
            }
        };
        let tags = parse_tags(&item.attrs);
        assert_eq!(tags.example.as_deref(), Some("{\"id\": 1}"));
        assert_eq!(tags.deprecated.as_deref(), Some("Use UserV2 instead"));
        assert_eq!(tags.description, "User");
    }
}
