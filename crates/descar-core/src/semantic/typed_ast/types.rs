//! Syntax-independent semantic types used by the typed AST.

use std::sync::Arc;

use crate::location::source_span::SourceSpan;

use super::ids::{BindingId, SyntaxNodeId};

/// A concrete type resolved by semantic analysis.
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub enum ResolvedType {
    /// Signed 8-bit integer.
    I8,
    /// Signed 16-bit integer.
    I16,
    /// Signed 32-bit integer.
    I32,
    /// Signed 64-bit integer.
    I64,
    /// Unsigned 8-bit integer.
    U8,
    /// Unsigned 16-bit integer.
    U16,
    /// Unsigned 32-bit integer.
    U32,
    /// Unsigned 64-bit integer.
    U64,
    /// 32-bit floating point number.
    F32,
    /// 64-bit floating point number.
    F64,
    /// Character.
    Char,
    /// String.
    String,
    /// Boolean.
    Bool,
    /// Opaque nominal type declared by source code.
    Custom { binding_id: BindingId, name: Arc<str> },
    /// Fixed-size array.
    Array { element_type: Box<Self>, size: TypedArraySize },
    /// Dynamically sized vector.
    Vector { element_type: Box<Self> },
    /// Function return type for procedures without a value result.
    Void,
    /// Null pointer type.
    NullPtr,
}

/// Array size metadata with no reference to a syntax AST expression.
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub enum TypedArraySize {
    /// A size already resolved by the existing semantic rules.
    Known(u64),
    /// A non-literal or otherwise unresolved size expression.
    SourceExpression { syntax_node_id: SyntaxNodeId, span: SourceSpan },
}

/// Source or semantic origin of a resolved declaration type.
#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub enum TypeOrigin {
    /// The source declaration contains a type annotation.
    ExplicitAnnotation,
    /// The type came from an initializer or other inferred source value.
    Inference,
    /// The type is the direct type of a literal.
    Literal,
    /// The type was obtained from an existing declaration.
    ResolvedDeclaration,
    /// The type is the result of an operation.
    DerivedOperation,
    /// The type is supplied by the language or compiler runtime.
    BuiltIn,
}
