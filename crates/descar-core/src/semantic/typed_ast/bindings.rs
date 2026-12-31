//! Binding declarations and resolved function signatures.

use std::sync::Arc;

use crate::location::source_span::SourceSpan;

use super::{ids::BindingId, types::ResolvedType};

/// Kind of declaration represented by a binding record.
#[repr(u8)]
#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub enum BindingKind {
    /// Mutable or immutable source variable.
    Variable,
    /// Function parameter.
    Parameter,
    /// Source function.
    Function,
    /// Compiler-provided function.
    BuiltInFunction,
    /// Compiler-provided primitive type.
    BuiltInType,
    /// Opaque nominal type name.
    OpaqueType,
    /// Program entry point.
    MainFunction,
}

/// One resolved parameter in a function signature.
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct ResolvedParameter {
    /// Binding identity of the parameter declaration.
    pub binding_id: BindingId,
    /// Parameter name.
    pub name: Arc<str>,
    /// Concrete parameter type.
    pub ty: ResolvedType,
}

/// Function parameter and return types after semantic resolution.
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct ResolvedFunctionSignature {
    /// Parameters in source order.
    pub parameters: Vec<ResolvedParameter>,
    /// Function return type.
    pub return_type: ResolvedType,
}

/// Declaration data for a binding referenced by the typed AST.
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct BindingDeclaration {
    /// Stable identity of this declaration.
    pub id: BindingId,
    /// Name visible in source code, or a compiler name for built-ins.
    pub name: Arc<str>,
    /// Declaration category.
    pub kind: BindingKind,
    /// Resolved value or nominal type when applicable.
    pub ty: Option<ResolvedType>,
    /// Resolved signature for function bindings.
    pub signature: Option<ResolvedFunctionSignature>,
    /// Whether a variable binding can be assigned to.
    pub writable: Option<bool>,
    /// Source declaration location; absent for compiler-provided bindings.
    pub declaration_span: Option<SourceSpan>,
}
