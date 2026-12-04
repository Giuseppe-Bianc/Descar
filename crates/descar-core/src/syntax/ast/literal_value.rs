// crates/descar-core/src/syntax/ast/literal_value.rs

use std::sync::Arc;

use crate::tokens::number::Number;

/// Value of a literal expression.
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub enum LiteralValue {
    /// Numeric literal value.
    Numeric(Number),

    /// String literal value.
    StringLit(Arc<str>),

    /// Character literal value.
    CharLit(Arc<str>),

    /// Boolean literal value.
    Bool(bool),

    /// Null pointer literal value.
    NullPtr,
}
