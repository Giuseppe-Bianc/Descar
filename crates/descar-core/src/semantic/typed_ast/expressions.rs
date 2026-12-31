//! Independently owned typed expression nodes and semantic facts.

use std::sync::Arc;

use crate::{
    location::source_span::SourceSpan,
    syntax::ast::{
        assignment_op::AssignmentOp, binary_op::BinaryOp, literal_value::LiteralValue, unary_op::UnaryOp,
        unary_op_side::UnaryOpSide,
    },
};

use super::{bindings::ResolvedFunctionSignature, ids::BindingId, statements::TypedNodeMetadata, types::ResolvedType};

/// Whether an expression denotes assignable storage or a computed value.
#[repr(u8)]
#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq)]
pub enum ValueCategory {
    /// A writable or potentially writable location.
    LValue,
    /// A computed or literal value.
    RValue,
}

/// A semantic conversion that changes a value's type.
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct ConversionFact {
    /// Type before conversion.
    pub source_type: ResolvedType,
    /// Type after conversion.
    pub destination_type: ResolvedType,
    /// Existing conversion family selected by semantic analysis.
    pub kind: ConversionKind,
    /// Source node that caused this conversion.
    pub syntax_node_id: super::ids::SyntaxNodeId,
    /// Source span inherited from the source construct.
    pub span: SourceSpan,
    /// Whether this conversion is implicit and represented only as a semantic fact.
    pub synthetic: bool,
}

/// Kind of conversion represented in a typed node.
#[repr(u8)]
#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq)]
pub enum ConversionKind {
    /// Implicit numeric promotion.
    NumericPromotion,
    /// Conversion from nullptr to a custom nominal type.
    NullToCustom,
    /// Conversion from nullptr to an array type.
    NullToArray,
    /// Conversion from nullptr to a vector type.
    NullToVector,
    /// A source-written cast.
    ExplicitCast,
    /// Coercion from an argument to its parameter type.
    ArgumentCoercion,
    /// Coercion to an assignment target type.
    AssignmentCoercion,
    /// Coercion to a function return type.
    ReturnCoercion,
}

/// Operator used by a unary, binary, or compound assignment node.
#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq)]
pub enum TypedOperator {
    /// Unary operator.
    Unary(UnaryOp),
    /// Binary operator.
    Binary(BinaryOp),
}

/// Resolved operand and result facts for an operation.
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct TypedOperationFacts {
    /// Resolved source operator.
    pub operator: TypedOperator,
    /// Type of the left operand, or the sole operand for a unary operation.
    pub left_type: ResolvedType,
    /// Type of the right operand for a binary operation.
    pub right_type: Option<ResolvedType>,
    /// Effective type of the left operand after semantic conversions.
    pub effective_left_type: ResolvedType,
    /// Effective type of the right operand after semantic conversions.
    pub effective_right_type: Option<ResolvedType>,
    /// Resolved result type.
    pub result_type: ResolvedType,
    /// Type-changing conversions performed for this operation.
    pub conversions: Vec<ConversionFact>,
}

/// Resolved function binding used as a call target.
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct TypedFunctionReference {
    /// Function binding identity.
    pub binding_id: BindingId,
    /// Function name.
    pub name: Arc<str>,
    /// Resolved signature when available.
    pub signature: Option<Box<ResolvedFunctionSignature>>,
}

/// Argument and parameter relationship for one call argument.
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct TypedCallArgument {
    /// Argument expression.
    pub value: TypedExpr,
    /// Expected parameter type.
    pub expected_type: ResolvedType,
    /// Actual expression type.
    pub actual_type: ResolvedType,
    /// Conversion applied when the argument type changes.
    pub conversion: Option<Box<ConversionFact>>,
}

/// One owned typed value expression.
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct TypedExpr {
    /// Concrete type resolved by semantic analysis.
    pub ty: ResolvedType,
    /// L-value or r-value category.
    pub category: ValueCategory,
    /// Source mapping for this expression.
    pub metadata: TypedNodeMetadata,
    /// Expression form and its child expressions.
    pub kind: TypedExprKind,
}

/// Typed expression form, preserving source structure.
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub enum TypedExprKind {
    /// Literal value.
    Literal { value: LiteralValue },
    /// Variable reference resolved to a declaration identity.
    VariableReference { binding_id: BindingId, name: Arc<str> },
    /// Parenthesized expression.
    Grouping { expr: Box<TypedExpr> },
    /// Array literal in source order.
    ArrayLiteral { elements: Vec<TypedExpr> },
    /// Unary operator.
    Unary { operator: UnaryOp, side: UnaryOpSide, operand: Box<TypedExpr>, operation: Option<Box<TypedOperationFacts>> },
    /// Binary operator.
    Binary {
        operator: BinaryOp,
        left: Box<TypedExpr>,
        right: Box<TypedExpr>,
        operation: Option<Box<TypedOperationFacts>>,
    },
    /// Explicit source cast.
    Cast { expr: Box<TypedExpr>, target_type: Box<ResolvedType>, conversion: Option<Box<ConversionFact>> },
    /// Simple or compound assignment, preserved as one node.
    Assignment {
        operator: AssignmentOp,
        target: Box<TypedExpr>,
        value: Box<TypedExpr>,
        target_type: Box<ResolvedType>,
        value_type: Box<ResolvedType>,
        target_category: ValueCategory,
        value_category: ValueCategory,
        writable: bool,
        conversion: Option<Box<ConversionFact>>,
        operation: Option<Box<TypedOperationFacts>>,
    },
    /// Function call with a binding reference as its callee.
    Call { callee: TypedFunctionReference, arguments: Vec<TypedCallArgument> },
    /// Array or vector element access.
    ArrayAccess { array: Box<TypedExpr>, index: Box<TypedExpr>, element_type: Box<ResolvedType> },
}
