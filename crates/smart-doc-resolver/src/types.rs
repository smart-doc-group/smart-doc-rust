//! Convert `syn::Type` into the documentation model's `TypeRef`

use smart_doc_core::model::TypeRef;
use syn::GenericArgument;

/// Convert `syn::Type` into a `TypeRef` (keeps generic arguments, does not expand type definitions)
pub fn to_type_ref(ty: &syn::Type) -> TypeRef {
    match ty {
        syn::Type::Path(type_path) => {
            let Some(segment) = type_path.path.segments.last() else {
                return TypeRef::new("unknown");
            };
            let name = normalize_name(&segment.ident.to_string());
            let mut generics = Vec::new();
            if let syn::PathArguments::AngleBracketed(args) = &segment.arguments {
                for arg in &args.args {
                    if let GenericArgument::Type(inner) = arg {
                        generics.push(to_type_ref(inner));
                    }
                }
            }
            TypeRef { name, generics }
        }
        // &str / &T -> use the inner type
        syn::Type::Reference(reference) => to_type_ref(&reference.elem),
        syn::Type::Slice(slice) => TypeRef::vec(to_type_ref(&slice.elem)),
        syn::Type::Array(array) => TypeRef::vec(to_type_ref(&array.elem)),
        syn::Type::Paren(paren) => to_type_ref(&paren.elem),
        syn::Type::Group(group) => to_type_ref(&group.elem),
        syn::Type::Ptr(ptr) => to_type_ref(&ptr.elem),
        syn::Type::Tuple(tuple) => {
            if tuple.elems.is_empty() {
                TypeRef::new("()")
            } else {
                TypeRef::generic("Tuple", tuple.elems.iter().map(to_type_ref).collect())
            }
        }
        _ => TypeRef::new("unknown"),
    }
}

/// Normalize common type names: `str` becomes `String`
fn normalize_name(name: &str) -> String {
    match name {
        "str" => "String".to_string(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ty(src: &str) -> TypeRef {
        to_type_ref(&syn::parse_str(src).unwrap())
    }

    #[test]
    fn plain_types() {
        assert_eq!(ty("String"), TypeRef::new("String"));
        assert_eq!(ty("i64"), TypeRef::new("i64"));
        assert_eq!(ty("&str"), TypeRef::new("String"));
    }

    #[test]
    fn generic_types() {
        assert_eq!(
            ty("Option<Vec<User>>"),
            TypeRef::option(TypeRef::vec(TypeRef::new("User")))
        );
        assert_eq!(
            ty("HashMap<String, i32>"),
            TypeRef::generic("HashMap", vec![TypeRef::new("String"), TypeRef::new("i32")])
        );
    }

    #[test]
    fn slices_and_arrays() {
        assert_eq!(ty("&[u8]"), TypeRef::vec(TypeRef::new("u8")));
        assert_eq!(ty("[String; 3]"), TypeRef::vec(TypeRef::new("String")));
    }
}
