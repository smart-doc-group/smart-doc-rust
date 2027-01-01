//! Generic parameter substitution: resolves instantiated generic types like `Page<User>`

use std::collections::HashMap;

use smart_doc_core::model::TypeRef;

/// Generic environment: maps type parameters to concrete types
#[derive(Debug, Clone, Default)]
pub struct GenericEnv {
    bindings: HashMap<String, TypeRef>,
}

impl GenericEnv {
    pub fn new() -> Self {
        Self::default()
    }

    /// Bind one parameter pair, e.g. `T -> User`
    pub fn bind(&mut self, param: impl Into<String>, arg: TypeRef) {
        self.bindings.insert(param.into(), arg);
    }

    /// Bind a list of type parameters to a list of type arguments in order
    pub fn bind_all(&mut self, params: &[String], args: &[TypeRef]) {
        for (param, arg) in params.iter().zip(args) {
            self.bindings.insert(param.clone(), arg.clone());
        }
    }

    /// Recursively substitute generic parameters inside a type
    pub fn substitute(&self, ty: &TypeRef) -> TypeRef {
        if ty.generics.is_empty() {
            if let Some(bound) = self.bindings.get(&ty.name) {
                return bound.clone();
            }
        }
        let generics = ty.generics.iter().map(|g| self.substitute(g)).collect();
        TypeRef {
            name: ty.name.clone(),
            generics,
        }
    }
}

/// Split a generic type: returns (base type name, type arguments),
/// e.g. `Page<User>` -> ("Page", [User])
pub fn split_generic(ty: &TypeRef) -> (String, Vec<TypeRef>) {
    (ty.name.clone(), ty.generics.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn substitutes_nested_generic() {
        let mut env = GenericEnv::new();
        env.bind("T", TypeRef::new("User"));
        let ty = TypeRef::generic(
            "Page",
            vec![TypeRef::option(TypeRef::new("T")), TypeRef::new("String")],
        );
        let out = env.substitute(&ty);
        assert_eq!(
            out,
            TypeRef::generic("Page", vec![TypeRef::option(TypeRef::new("User")), TypeRef::new("String")])
        );
    }
}
