//! Documentation model: data structures consumed by all generators

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

/// HTTP method
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum HttpMethod {
    #[default]
    Get,
    Post,
    Put,
    Delete,
    Patch,
    Head,
    Options,
}

impl HttpMethod {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Delete => "DELETE",
            Self::Patch => "PATCH",
            Self::Head => "HEAD",
            Self::Options => "OPTIONS",
        }
    }

    /// Parse from a string (case-insensitive)
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_uppercase().as_str() {
            "GET" => Some(Self::Get),
            "POST" => Some(Self::Post),
            "PUT" => Some(Self::Put),
            "DELETE" => Some(Self::Delete),
            "PATCH" => Some(Self::Patch),
            "HEAD" => Some(Self::Head),
            "OPTIONS" => Some(Self::Options),
            _ => None,
        }
    }
}

impl fmt::Display for HttpMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A complete API document
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiDoc {
    pub project_name: String,
    pub apis: Vec<Api>,
    /// Data model (struct / enum) definitions, indexed by name
    pub schemas: BTreeMap<String, Schema>,
}

/// A single endpoint
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Api {
    /// Handler function name / endpoint identifier
    pub name: String,
    /// Group (module / controller)
    pub group: String,
    pub method: HttpMethod,
    /// Request content type; empty means `application/json`
    #[serde(default)]
    pub content_type: String,
    /// Path template, e.g. `/users/{id}`
    pub path: String,
    pub description: String,
    pub path_variables: Vec<Field>,
    pub query_params: Vec<Field>,
    pub headers: Vec<Field>,
    pub request_body: Option<Schema>,
    pub responses: Vec<ApiResponse>,
    pub deprecated: bool,
    /// Minimum version, from the `@since` doc tag
    pub since: Option<String>,
}

/// Field / parameter description
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Field {
    pub name: String,
    pub ty: TypeRef,
    pub required: bool,
    pub description: String,
    /// Example value, from the `@example` doc tag
    pub example: Option<String>,
    pub default_value: Option<String>,
}

/// Type reference: only records the type name and generic arguments,
/// without expanding type definitions
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TypeRef {
    pub name: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub generics: Vec<TypeRef>,
}

impl TypeRef {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            generics: Vec::new(),
        }
    }

    pub fn generic(name: impl Into<String>, generics: Vec<TypeRef>) -> Self {
        Self {
            name: name.into(),
            generics,
        }
    }

    pub fn option(inner: TypeRef) -> Self {
        Self::generic("Option", vec![inner])
    }

    pub fn vec(inner: TypeRef) -> Self {
        Self::generic("Vec", vec![inner])
    }

    pub fn is_option(&self) -> bool {
        self.name == "Option"
    }

    pub fn is_vec(&self) -> bool {
        matches!(
            self.name.as_str(),
            "Vec" | "VecDeque" | "HashSet" | "BTreeSet" | "LinkedList"
        )
    }

    pub fn is_map(&self) -> bool {
        matches!(self.name.as_str(), "HashMap" | "BTreeMap")
    }

    /// First generic argument
    pub fn inner(&self) -> Option<&TypeRef> {
        self.generics.first()
    }

    /// Strip the outer `Option` and return the inner type
    pub fn strip_option(&self) -> &TypeRef {
        if self.is_option() {
            self.inner().unwrap_or(self)
        } else {
            self
        }
    }

    /// Value type of a map
    pub fn map_value(&self) -> Option<&TypeRef> {
        self.generics.get(1)
    }

    /// Canonical key of this type reference, e.g. `Page<Product>` or `Option<Vec<User>>`
    pub fn type_key(&self) -> String {
        if self.generics.is_empty() {
            self.name.clone()
        } else {
            let generics = self
                .generics
                .iter()
                .map(TypeRef::type_key)
                .collect::<Vec<_>>()
                .join(", ");
            format!("{}<{}>", self.name, generics)
        }
    }
}

/// Data model definition (struct or enum)
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Schema {
    pub name: String,
    pub description: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<Field>,
    /// Enum values; when non-empty this schema is an enum rather than a struct
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub enum_values: Vec<String>,
}

impl Schema {
    pub fn is_enum(&self) -> bool {
        !self.enum_values.is_empty()
    }
}

/// Endpoint response
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiResponse {
    pub status: u16,
    pub description: String,
    pub body: Option<Schema>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_ref_helpers() {
        let ty = TypeRef::option(TypeRef::vec(TypeRef::new("User")));
        assert!(ty.is_option());
        let inner = ty.strip_option();
        assert!(inner.is_vec());
        assert_eq!(inner.inner().unwrap().name, "User");
    }

    #[test]
    fn http_method_display_and_parse() {
        assert_eq!(HttpMethod::parse("post"), Some(HttpMethod::Post));
        assert_eq!(HttpMethod::Delete.to_string(), "DELETE");
    }
}
