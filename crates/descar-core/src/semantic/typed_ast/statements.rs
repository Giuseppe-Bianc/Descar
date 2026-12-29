//! Independently owned typed declarations and statements.

use std::sync::Arc;

use crate::location::source_span::SourceSpan;

use super::{
    bindings::ResolvedFunctionSignature,
    expressions::TypedExpr,
    ids::{BindingId, SyntaxNodeId},
    types::{ResolvedType, TypeOrigin},
};

/// Source mapping attached to every typed syntax node.
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct TypedNodeMetadata {
    /// Deterministic identity of the corresponding syntax node.
    pub syntax_node_id: SyntaxNodeId,
    /// Existing source extent of the syntax node.
    pub span: SourceSpan,
}

/// A typed variable or constant binding.
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct TypedVariableBinding {
    /// Stable identity of the declaration.
    pub binding_id: BindingId,
    /// Source name.
    pub name: Arc<str>,
    /// Type written on the containing declaration, if present.
    pub written_type: Option<ResolvedType>,
    /// Type inferred from the initializer, if one was present.
    pub inferred_type: Option<ResolvedType>,
    /// Type used by semantic analysis.
    pub resolved_type: ResolvedType,
    /// Origin of the resolved declaration type.
    pub type_origin: TypeOrigin,
    /// Whether assignments to this binding are allowed.
    pub writable: bool,
    /// Initializer in source order, when present.
    pub initializer: Option<TypedExpr>,
    /// Type-changing conversion applied to the initializer, if any.
    pub initializer_conversion: Option<Box<super::expressions::ConversionFact>>,
    /// Source mapping for this binding declaration.
    pub metadata: TypedNodeMetadata,
}

/// A typed function parameter.
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct TypedParameter {
    /// Stable identity of the parameter declaration.
    pub binding_id: BindingId,
    /// Source name.
    pub name: Arc<str>,
    /// Type written in the parameter declaration.
    pub written_type: ResolvedType,
    /// Type inferred from the declaration when applicable.
    pub inferred_type: Option<ResolvedType>,
    /// Resolved parameter type.
    pub resolved_type: ResolvedType,
    /// Origin of the resolved parameter type.
    pub type_origin: TypeOrigin,
    /// Source mapping for this parameter declaration.
    pub metadata: TypedNodeMetadata,
}

/// A typed statement or declaration, preserving source child order.
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub enum TypedStmt {
    /// Expression statement.
    Expression { expr: Box<TypedExpr>, metadata: TypedNodeMetadata },
    /// Variable or constant declaration.
    VariableDeclaration { bindings: Vec<TypedVariableBinding>, writable: bool, metadata: TypedNodeMetadata },
    /// Function declaration.
    Function {
        binding_id: BindingId,
        name: Arc<str>,
        parameters: Vec<TypedParameter>,
        written_return_type: Option<ResolvedType>,
        inferred_return_type: Option<Box<ResolvedType>>,
        resolved_return_type: Box<ResolvedType>,
        return_type_origin: TypeOrigin,
        signature: Box<ResolvedFunctionSignature>,
        body: Box<Self>,
        metadata: TypedNodeMetadata,
    },
    /// Program entry point.
    MainFunction { binding_id: BindingId, body: Box<Self>, metadata: TypedNodeMetadata },
    /// Conditional with its source branches preserved.
    If { condition: Box<TypedExpr>, then_branch: Box<Self>, else_branch: TypedElseBranch, metadata: TypedNodeMetadata },
    /// While loop.
    While { condition: Box<TypedExpr>, body: Box<Self>, metadata: TypedNodeMetadata },
    /// For loop with each optional component preserved separately.
    For {
        initializer: Option<Box<Self>>,
        condition: Option<Box<TypedExpr>>,
        increment: Option<Box<TypedExpr>>,
        body: Box<Self>,
        metadata: TypedNodeMetadata,
    },
    /// Lexical block.
    Block { statements: Vec<Self>, metadata: TypedNodeMetadata },
    /// Return statement.
    Return {
        value: Option<Box<TypedExpr>>,
        conversion: Option<Box<super::expressions::ConversionFact>>,
        metadata: TypedNodeMetadata,
    },
    /// Break statement.
    Break { metadata: TypedNodeMetadata },
    /// Continue statement.
    Continue { metadata: TypedNodeMetadata },
}

/// Typed `else` branch retaining the difference between a block and `else if`.
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub enum TypedElseBranch {
    /// No else branch.
    None,
    /// A block branch.
    Block(Box<TypedStmt>),
    /// An else-if branch.
    ElseIf(Box<TypedStmt>),
}

/// Complete typed result for one successfully analyzed compilation unit.
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct TypedCompilationUnit {
    /// Source mapping for the compilation-unit root.
    pub metadata: TypedNodeMetadata,
    /// Typed declarations in source order.
    pub declarations: Vec<TypedStmt>,
    /// Binding declarations referenced by the typed tree.
    pub bindings: Vec<super::bindings::BindingDeclaration>,
}

/// Creates node metadata from a stable syntax identity and source extent.
#[must_use]
pub fn node_metadata(syntax_node_id: SyntaxNodeId, span: &SourceSpan) -> TypedNodeMetadata {
    TypedNodeMetadata { syntax_node_id, span: span.clone() }
}
