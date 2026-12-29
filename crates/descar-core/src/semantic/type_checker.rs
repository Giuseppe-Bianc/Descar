//! Type checking and semantic analysis for the Descar language.
//!
//! This module performs semantic analysis on the AST, validating type correctness,
//! variable scoping, and control flow constraints. It implements type inference,
//! type promotion rules, and comprehensive error detection.
//!
//! # Type System Features
//!
//! - **Type Inference**: Automatic type deduction from literals and expressions
//! - **Type Promotion**: Implicit conversion between compatible numeric types
//! - **Scope Management**: Lexical scoping with symbol table management
//! - **Control Flow Analysis**: Validation of break/continue/return statements
//!
//! # Type Hierarchy
//!
//! The type checker implements a numeric type hierarchy for promotion:
//! `F64 > F32 > U64 > I64 > U32 > I32 > U16 > I16 > U8 > I8`
//!
//! # Examples
//!
//! ```rust,no_run
//! use descar_core::semantic::type_checker::TypeChecker;
//! use descar_core::syntax::ast::Stmt;
//!
//! let mut checker = TypeChecker::new();
//! let statements: Vec<Stmt> = vec![];
//! let errors = checker.check(&statements);
//!
//! if errors.is_empty() {
//!     // Type checking succeeded
//! } else {
//!     // Report type errors
//! }
//! ```
use crate::error::compile_error::CompileError;
use crate::error::error_code::ErrorCode;
use crate::location::source_span::SourceSpan;
use crate::semantic::symbol_table::{
    FunctionSymbol, ResolvedParameter, ScopeKind, Symbol, SymbolTable, VariableSymbol,
};
use crate::semantic::typed_ast::{
    bindings::{BindingDeclaration, BindingKind, ResolvedFunctionSignature},
    expressions::{
        ConversionFact, ConversionKind, TypedCallArgument, TypedExpr, TypedExprKind, TypedFunctionReference,
        TypedOperationFacts, TypedOperator, ValueCategory,
    },
    ids::{BindingId, SyntaxNodeId},
    statements::{
        TypedCompilationUnit, TypedElseBranch, TypedNodeMetadata, TypedParameter, TypedStmt, TypedVariableBinding,
    },
    types::{ResolvedType, TypeOrigin, TypedArraySize},
};
use crate::syntax::ast::assignment_op::AssignmentOp;
use crate::syntax::ast::binary_op::BinaryOp;
use crate::syntax::ast::else_branch::ElseBranch;
use crate::syntax::ast::stmt::VarBinding;
use crate::syntax::ast::unary_op::UnaryOp;
use crate::syntax::ast::{Expr, LiteralValue, Parameter, Stmt, Type, TypeSyntax};
use crate::syntax::parser::ParserResult;
use crate::tokens::number::Number;
use std::collections::HashMap;
use std::sync::Arc;

/// Type checker for semantic analysis of Descar programs.
///
/// The type checker validates that all operations are type-safe, variables are
/// properly declared and used, and control flow constructs are valid. It maintains
/// a symbol table for scoping and tracks context for validation (loop depth,
/// function return types).
///
/// # Fields
///
/// * `in_loop` - Tracks whether currently inside a loop (for break/continue validation)
/// * `return_type_stack` - Stack of expected return types for nested functions
/// * `errors` - Accumulated type errors found during checking
/// * `symbol_table` - Symbol table for variable and function declarations
///
/// # Type Checking Process
///
/// 1. Traverse the AST depth-first
/// 2. For each node, validate types and scoping rules
/// 3. Apply type promotion where necessary
/// 4. Accumulate errors without stopping (to report multiple issues)
/// 5. Return all errors found
///
/// # Examples
///
/// ```rust,no_run
/// use descar_core::semantic::type_checker::TypeChecker;
/// use descar_core::syntax::ast::Stmt;
/// let mut checker = TypeChecker::new();
/// let statements :Vec<Stmt> = vec![];
/// let errors = checker.check(&statements);
/// ```
pub struct TypeChecker {
    in_loop: bool,
    return_type_stack: Vec<Type>,
    errors: Vec<CompileError>,
    symbol_table: SymbolTable,
    capture_typed_facts: bool,
    binding_scopes: Vec<HashMap<Arc<str>, BindingId>>,
    next_binding_id: u32,
    next_syntax_node_id: u32,
    statement_binding_ids: HashMap<usize, Vec<BindingId>>,
    parameter_binding_ids: HashMap<usize, BindingId>,
    expression_types: HashMap<usize, Type>,
    expression_binding_ids: HashMap<usize, BindingId>,
    call_binding_ids: HashMap<usize, BindingId>,
    custom_type_binding_ids: HashMap<Arc<str>, BindingId>,
    typed_bindings: Vec<BindingDeclaration>,
    typed_function_signatures: HashMap<BindingId, ResolvedFunctionSignature>,
    resolved_type_syntax: HashMap<usize, ResolvedType>,
    unresolved_array_size_ids: HashMap<Expr, SyntaxNodeId>,
    typed_statement_nodes: HashMap<usize, TypedStmt>,
    typed_expression_nodes: HashMap<usize, TypedExpr>,
}

/// Outcome of typed semantic analysis.
#[derive(Debug)]
pub enum TypeCheckOutcome {
    /// Analysis succeeded and produced one complete typed unit.
    Success(TypedCompilationUnit),
    /// Analysis failed. Parser diagnostics remain in [`ParserResult`].
    Failure { diagnostics: Vec<CompileError> },
}

// Gerarchia per la promozione dei tipi numerici
const HIERARCHY: [Type; 10] =
    [Type::F64, Type::F32, Type::U64, Type::I64, Type::U32, Type::I32, Type::U16, Type::I16, Type::U8, Type::I8];

impl TypeChecker {
    /// Creates a new type checker with empty state.
    ///
    /// Initializes a fresh symbol table and error collection for a new
    /// type checking pass.
    ///
    /// # Returns
    ///
    /// A new `TypeChecker` instance ready to check statements.
    ///
    /// # Examples
    ///
    /// ```rust,no_run
    /// use descar_core::semantic::type_checker::TypeChecker;
    /// use descar_core::syntax::ast::Stmt;
    /// let mut checker = TypeChecker::new();
    /// ```
    #[must_use]
    pub fn new() -> Self {
        Self {
            symbol_table: SymbolTable::new(),
            errors: Vec::new(),
            in_loop: false,
            return_type_stack: Vec::new(),
            capture_typed_facts: false,
            binding_scopes: vec![HashMap::new()],
            next_binding_id: BindingId::FIRST_SOURCE_ID,
            next_syntax_node_id: 0,
            statement_binding_ids: HashMap::new(),
            parameter_binding_ids: HashMap::new(),
            expression_types: HashMap::new(),
            expression_binding_ids: HashMap::new(),
            call_binding_ids: HashMap::new(),
            custom_type_binding_ids: HashMap::new(),
            typed_bindings: Vec::new(),
            typed_function_signatures: HashMap::new(),
            resolved_type_syntax: HashMap::new(),
            unresolved_array_size_ids: HashMap::new(),
            typed_statement_nodes: HashMap::new(),
            typed_expression_nodes: HashMap::new(),
        }
    }

    /// Records a type error with an optional error code.
    ///
    /// # Arguments
    ///
    /// * `code` - Optional error code for the error
    /// * `message` - Error message describing the type violation
    /// * `span` - Source location where the error occurred
    fn type_error_with_code(&mut self, code: Option<ErrorCode>, message: impl Into<Arc<str>>, span: &SourceSpan) {
        self.errors.push(CompileError::TypeError { code, message: message.into(), span: span.clone(), help: None });
    }

    /// Performs type checking on a list of statements.
    ///
    /// This is the main entry point for type checking. It traverses the entire
    /// AST, validating types and collecting errors. The checker continues after
    /// encountering errors to report as many issues as possible in one pass.
    ///
    /// # Arguments
    ///
    /// * `statements` - The AST statements to type check
    ///
    /// # Returns
    ///
    /// A vector of all type errors found. An empty vector indicates successful
    /// type checking with no errors.
    ///
    /// # Examples
    ///
    /// ```rust,no_run
    /// use descar_core::semantic::type_checker::TypeChecker;
    /// use descar_core::syntax::ast::Stmt;
    /// let mut checker = TypeChecker::new();
    /// let statements :Vec<Stmt> = vec![];
    /// let errors = checker.check(&statements);
    ///
    /// if !errors.is_empty() {
    ///     for error in errors {
    ///         eprintln!("{}", error);
    ///     }
    /// }
    /// ```
    pub fn check(&mut self, statements: &[Stmt]) -> Vec<CompileError> {
        self.capture_typed_facts = false;
        self.check_statements_internal(statements)
    }

    /// Analyzes parser output and returns a typed unit only when the complete input is valid.
    ///
    /// # Panics
    ///
    /// Panics if semantic traversal fails to materialize a typed node for a top-level
    /// declaration when returning [`TypeCheckOutcome::Success`]. This indicates an
    /// internal compiler invariant violation.
    pub fn analyze(&mut self, parsed: &ParserResult) -> TypeCheckOutcome {
        self.reset_typed_facts();
        self.capture_typed_facts = true;
        let mut diagnostics = self.check_statements_internal(&parsed.unit.declarations);

        let inconsistent_recovery_metadata = if !parsed.recovered && !parsed.recovery_spans.is_empty() {
            parsed.recovery_spans.first().cloned()
        } else if parsed.recovered && parsed.recovery_spans.is_empty() {
            parsed.diagnostics.first().and_then(CompileError::span).cloned().or_else(|| Some(parsed.unit.span.clone()))
        } else if !parsed.recovered && !parsed.diagnostics.is_empty() {
            parsed.diagnostics.first().and_then(CompileError::span).cloned()
        } else {
            None
        };
        if let Some(span) = inconsistent_recovery_metadata {
            diagnostics.push(CompileError::TypeError {
                code: None,
                message: "Inconsistent parser recovery metadata".into(),
                span,
                help: None,
            });
        }

        if !diagnostics.is_empty()
            || !parsed.diagnostics.is_empty()
            || parsed.recovered
            || !parsed.recovery_spans.is_empty()
        {
            return TypeCheckOutcome::Failure { diagnostics };
        }

        let metadata = self.next_node_metadata(&parsed.unit.span);
        let declarations = parsed
            .unit
            .declarations
            .iter()
            .map(|statement| {
                self.typed_statement_nodes
                    .remove(&Self::pointer_key(statement))
                    .unwrap_or_else(|| panic!("semantic traversal did not materialize typed statement: {statement:#?}"))
            })
            .collect();
        self.capture_typed_facts = false;
        TypeCheckOutcome::Success(TypedCompilationUnit {
            metadata,
            declarations,
            bindings: std::mem::take(&mut self.typed_bindings),
        })
    }

    fn check_statements_internal(&mut self, statements: &[Stmt]) -> Vec<CompileError> {
        self.visit_statements(statements);
        std::mem::take(&mut self.errors)
    }

    fn reset_typed_facts(&mut self) {
        self.capture_typed_facts = false;
        self.symbol_table = SymbolTable::new();
        self.binding_scopes.clear();
        self.binding_scopes.push(HashMap::new());
        self.next_binding_id = BindingId::FIRST_SOURCE_ID;
        self.next_syntax_node_id = 0;
        self.statement_binding_ids.clear();
        self.parameter_binding_ids.clear();
        self.expression_types.clear();
        self.expression_binding_ids.clear();
        self.call_binding_ids.clear();
        self.custom_type_binding_ids.clear();
        self.typed_bindings.clear();
        self.typed_bindings.extend(
            [
                (BindingId::BUILTIN_I8, "i8", ResolvedType::I8),
                (BindingId::BUILTIN_I16, "i16", ResolvedType::I16),
                (BindingId::BUILTIN_I32, "i32", ResolvedType::I32),
                (BindingId::BUILTIN_I64, "i64", ResolvedType::I64),
                (BindingId::BUILTIN_U8, "u8", ResolvedType::U8),
                (BindingId::BUILTIN_U16, "u16", ResolvedType::U16),
                (BindingId::BUILTIN_U32, "u32", ResolvedType::U32),
                (BindingId::BUILTIN_U64, "u64", ResolvedType::U64),
                (BindingId::BUILTIN_F32, "f32", ResolvedType::F32),
                (BindingId::BUILTIN_F64, "f64", ResolvedType::F64),
                (BindingId::BUILTIN_CHAR, "char", ResolvedType::Char),
                (BindingId::BUILTIN_STRING, "string", ResolvedType::String),
                (BindingId::BUILTIN_BOOL, "bool", ResolvedType::Bool),
                (BindingId::BUILTIN_VOID, "void", ResolvedType::Void),
                (BindingId::BUILTIN_NULLPTR, "nullptr", ResolvedType::NullPtr),
            ]
            .into_iter()
            .map(|(id, name, ty)| BindingDeclaration {
                id,
                name: Arc::from(name),
                kind: BindingKind::BuiltInType,
                ty: Some(ty),
                signature: None,
                writable: None,
                declaration_span: None,
            }),
        );
        self.typed_function_signatures.clear();
        self.resolved_type_syntax.clear();
        self.unresolved_array_size_ids.clear();
        self.typed_statement_nodes.clear();
        self.typed_expression_nodes.clear();
    }

    fn next_node_metadata(&mut self, span: &SourceSpan) -> TypedNodeMetadata {
        let id = SyntaxNodeId::new(self.next_syntax_node_id);
        self.next_syntax_node_id = self.next_syntax_node_id.saturating_add(1);
        TypedNodeMetadata { syntax_node_id: id, span: span.clone() }
    }

    fn resolved_type(&mut self, ty: &Type) -> ResolvedType {
        match ty {
            Type::I8 => ResolvedType::I8,
            Type::I16 => ResolvedType::I16,
            Type::I32 => ResolvedType::I32,
            Type::I64 => ResolvedType::I64,
            Type::U8 => ResolvedType::U8,
            Type::U16 => ResolvedType::U16,
            Type::U32 => ResolvedType::U32,
            Type::U64 => ResolvedType::U64,
            Type::F32 => ResolvedType::F32,
            Type::F64 => ResolvedType::F64,
            Type::Char => ResolvedType::Char,
            Type::String => ResolvedType::String,
            Type::Bool => ResolvedType::Bool,
            Type::Custom { name } => {
                let id = if let Some(id) = self.custom_type_binding_ids.get(name) {
                    *id
                } else {
                    let id = self.allocate_binding_id();
                    self.custom_type_binding_ids.insert(Arc::clone(name), id);
                    id
                };
                let resolved_type = ResolvedType::Custom { binding_id: id, name: Arc::clone(name) };
                if !self.typed_bindings.iter().any(|binding| binding.id == id) {
                    self.typed_bindings.push(BindingDeclaration {
                        id,
                        name: Arc::clone(name),
                        kind: BindingKind::OpaqueType,
                        ty: Some(resolved_type.clone()),
                        signature: None,
                        writable: None,
                        declaration_span: None,
                    });
                }
                resolved_type
            }
            Type::Array { element_type, size } => {
                let size = self.get_size(size).map_or_else(
                    || {
                        let syntax_node_id = if let Some(id) = self.unresolved_array_size_ids.get(size.as_ref()) {
                            *id
                        } else {
                            let id = SyntaxNodeId::new(self.next_syntax_node_id);
                            self.next_syntax_node_id = self.next_syntax_node_id.saturating_add(1);
                            self.unresolved_array_size_ids.insert(size.as_ref().clone(), id);
                            id
                        };
                        TypedArraySize::SourceExpression { syntax_node_id, span: size.span().clone() }
                    },
                    TypedArraySize::Known,
                );
                ResolvedType::Array { element_type: Box::new(self.resolved_type(element_type)), size }
            }
            Type::Vector { element_type } => {
                ResolvedType::Vector { element_type: Box::new(self.resolved_type(element_type)) }
            }
            Type::Void => ResolvedType::Void,
            Type::NullPtr => ResolvedType::NullPtr,
        }
    }

    fn materialize_typed_statement(&mut self, statement: &Stmt) -> Option<TypedStmt> {
        match statement {
            Stmt::Expression { expr } => {
                let typed_expr = self.typed_expression_nodes.remove(&Self::pointer_key(expr.as_ref()))?;
                let metadata = self.next_node_metadata(expr.span());
                Some(TypedStmt::Expression { expr: Box::new(typed_expr), metadata })
            }
            Stmt::VarDeclaration { bindings, type_annotation, is_mutable, span } => self.materialize_var_declaration(
                Self::pointer_key(statement),
                bindings,
                type_annotation,
                *is_mutable,
                span,
            ),
            Stmt::Function { name, parameters, return_type, body, span } => {
                self.materialize_function(Self::pointer_key(statement), name, parameters, return_type, body, span)
            }
            Stmt::MainFunction { body, span } => {
                let binding_id = *self.statement_binding_ids.get(&Self::pointer_key(statement))?.first()?;
                let typed_body = self.typed_statement_nodes.remove(&Self::pointer_key(body.as_ref()))?;
                let metadata = self.next_node_metadata(span);
                Some(TypedStmt::MainFunction { binding_id, body: Box::new(typed_body), metadata })
            }
            Stmt::If { condition, then_branch, else_branch, span } => {
                let condition = self.typed_expression_nodes.remove(&Self::pointer_key(condition.as_ref()))?;
                let then_branch = self.typed_statement_nodes.remove(&Self::pointer_key(then_branch.as_ref()))?;
                let else_branch = match else_branch {
                    ElseBranch::None => TypedElseBranch::None,
                    ElseBranch::Block(stmt) => TypedElseBranch::Block(Box::new(
                        self.typed_statement_nodes.remove(&Self::pointer_key(stmt.as_ref()))?,
                    )),
                    ElseBranch::ElseIf(stmt) => TypedElseBranch::ElseIf(Box::new(
                        self.typed_statement_nodes.remove(&Self::pointer_key(stmt.as_ref()))?,
                    )),
                };
                let metadata = self.next_node_metadata(span);
                Some(TypedStmt::If {
                    condition: Box::new(condition),
                    then_branch: Box::new(then_branch),
                    else_branch,
                    metadata,
                })
            }
            Stmt::While { condition, body, span } => {
                let condition = self.typed_expression_nodes.remove(&Self::pointer_key(condition.as_ref()))?;
                let body = self.typed_statement_nodes.remove(&Self::pointer_key(body.as_ref()))?;
                let metadata = self.next_node_metadata(span);
                Some(TypedStmt::While { condition: Box::new(condition), body: Box::new(body), metadata })
            }
            Stmt::For { initializer, condition, increment, body, span } => {
                let initializer = match initializer {
                    Some(stmt) => Some(Box::new(self.typed_statement_nodes.remove(&Self::pointer_key(stmt.as_ref()))?)),
                    None => None,
                };
                let condition = match condition {
                    Some(expr) => Some(Box::new(self.typed_expression_nodes.remove(&Self::pointer_key(expr))?)),
                    None => None,
                };
                let increment = match increment {
                    Some(expr) => Some(Box::new(self.typed_expression_nodes.remove(&Self::pointer_key(expr))?)),
                    None => None,
                };
                let body = self.typed_statement_nodes.remove(&Self::pointer_key(body.as_ref()))?;
                let metadata = self.next_node_metadata(span);
                Some(TypedStmt::For { initializer, condition, increment, body: Box::new(body), metadata })
            }
            Stmt::Block { statements, span } => {
                let typed_statements = statements
                    .iter()
                    .map(|stmt| self.typed_statement_nodes.remove(&Self::pointer_key(stmt)))
                    .collect::<Option<Vec<_>>>()?;
                let metadata = self.next_node_metadata(span);
                Some(TypedStmt::Block { statements: typed_statements, metadata })
            }
            Stmt::Return { value, span } => self.materialize_return(value.as_ref(), span),
            Stmt::Break { span } => {
                let metadata = self.next_node_metadata(span);
                Some(TypedStmt::Break { metadata })
            }
            Stmt::Continue { span } => {
                let metadata = self.next_node_metadata(span);
                Some(TypedStmt::Continue { metadata })
            }
        }
    }

    fn materialize_var_declaration(
        &mut self, statement_key: usize, bindings: &[VarBinding], type_annotation: &TypeSyntax, is_mutable: bool,
        span: &SourceSpan,
    ) -> Option<TypedStmt> {
        let declared_type = self.resolved_type_syntax.get(&Self::pointer_key(type_annotation))?.clone();
        let written_type = (!matches!(type_annotation, TypeSyntax::Void)).then(|| declared_type.clone());
        let binding_ids = self.statement_binding_ids.get(&statement_key)?.clone();
        let metadata = self.next_node_metadata(span);
        let mut typed_bindings = Vec::with_capacity(bindings.len());
        for (index, binding) in bindings.iter().enumerate() {
            let initializer = match binding.initializer.as_ref() {
                Some(expr) => Some(self.typed_expression_nodes.remove(&Self::pointer_key(expr))?),
                None => None,
            };
            let inferred_type = initializer.as_ref().map(|expr| expr.ty.clone());
            let resolved_type =
                written_type.clone().or_else(|| inferred_type.clone()).unwrap_or_else(|| declared_type.clone());
            let initializer_conversion = initializer.as_ref().and_then(|expr| {
                (expr.ty != resolved_type).then(|| {
                    Box::new(ConversionFact {
                        source_type: expr.ty.clone(),
                        destination_type: resolved_type.clone(),
                        kind: Self::conversion_kind(&expr.ty, &resolved_type, ConversionKind::AssignmentCoercion),
                        syntax_node_id: expr.metadata.syntax_node_id,
                        span: expr.metadata.span.clone(),
                        synthetic: true,
                    })
                })
            });
            let binding_id = *binding_ids.get(index)?;
            let binding_metadata = self.next_node_metadata(&binding.span);
            typed_bindings.push(TypedVariableBinding {
                binding_id,
                name: Arc::clone(&binding.name),
                written_type: written_type.clone(),
                inferred_type,
                resolved_type: resolved_type.clone(),
                type_origin: if written_type.is_some() {
                    TypeOrigin::ExplicitAnnotation
                } else {
                    TypeOrigin::Inference
                },
                writable: is_mutable,
                initializer,
                initializer_conversion,
                metadata: binding_metadata,
            });
            self.typed_bindings.push(BindingDeclaration {
                id: binding_id,
                name: Arc::clone(&binding.name),
                kind: BindingKind::Variable,
                ty: Some(resolved_type),
                signature: None,
                writable: Some(is_mutable),
                declaration_span: Some(binding.span.clone()),
            });
        }
        Some(TypedStmt::VariableDeclaration { bindings: typed_bindings, writable: is_mutable, metadata })
    }

    fn materialize_function(
        &mut self, statement_key: usize, name: &Arc<str>, parameters: &[Parameter], return_type: &TypeSyntax,
        body: &Stmt, span: &SourceSpan,
    ) -> Option<TypedStmt> {
        let binding_id = *self.statement_binding_ids.get(&statement_key)?.first()?;
        let resolved_return_type = self.resolved_type_syntax.get(&Self::pointer_key(return_type))?.clone();
        let signature = self.typed_function_signatures.get(&binding_id)?.clone();
        let mut typed_parameters = Vec::with_capacity(parameters.len());
        for parameter in parameters {
            let binding_id = *self.parameter_binding_ids.get(&Self::pointer_key(parameter))?;
            let ty = self.resolved_type_syntax.get(&Self::pointer_key(&parameter.type_annotation))?.clone();
            let metadata = self.next_node_metadata(&parameter.span);
            typed_parameters.push(TypedParameter {
                binding_id,
                name: Arc::clone(&parameter.name),
                written_type: ty.clone(),
                inferred_type: None,
                resolved_type: ty,
                type_origin: TypeOrigin::ExplicitAnnotation,
                metadata,
            });
        }
        let typed_body = self.typed_statement_nodes.remove(&Self::pointer_key(body))?;
        let metadata = self.next_node_metadata(span);
        Some(TypedStmt::Function {
            binding_id,
            name: Arc::clone(name),
            parameters: typed_parameters,
            written_return_type: (!matches!(return_type, TypeSyntax::Void)).then(|| resolved_return_type.clone()),
            inferred_return_type: None,
            resolved_return_type: Box::new(resolved_return_type),
            return_type_origin: if matches!(return_type, TypeSyntax::Void) {
                TypeOrigin::BuiltIn
            } else {
                TypeOrigin::ExplicitAnnotation
            },
            signature: Box::new(signature),
            body: Box::new(typed_body),
            metadata,
        })
    }

    fn materialize_return(&mut self, value: Option<&Expr>, span: &SourceSpan) -> Option<TypedStmt> {
        let value = match value {
            Some(expr) => Some(Box::new(self.typed_expression_nodes.remove(&Self::pointer_key(expr))?)),
            None => None,
        };
        let expected = self.return_type_stack.last().cloned().map(|ty| self.resolved_type(&ty));
        let conversion = value.as_ref().and_then(|expr| {
            expected.as_ref().and_then(|expected| {
                (expr.ty != *expected).then(|| {
                    Box::new(ConversionFact {
                        source_type: expr.ty.clone(),
                        destination_type: expected.clone(),
                        kind: Self::conversion_kind(&expr.ty, expected, ConversionKind::ReturnCoercion),
                        syntax_node_id: expr.metadata.syntax_node_id,
                        span: expr.metadata.span.clone(),
                        synthetic: true,
                    })
                })
            })
        });
        let metadata = self.next_node_metadata(span);
        Some(TypedStmt::Return { value, conversion, metadata })
    }

    fn materialize_typed_expression(&mut self, expression: &Expr) -> Option<TypedExpr> {
        let internal_type = self.expression_types.get(&Self::pointer_key(expression))?.clone();
        let ty = self.resolved_type(&internal_type);
        let metadata = self.next_node_metadata(expression.span());
        let (kind, category) = match expression {
            Expr::Literal { value, .. } => (TypedExprKind::Literal { value: value.clone() }, ValueCategory::RValue),
            Expr::Variable { name, .. } => {
                let binding_id = *self.expression_binding_ids.get(&Self::pointer_key(expression))?;
                (TypedExprKind::VariableReference { binding_id, name: Arc::clone(name) }, ValueCategory::LValue)
            }
            Expr::Grouping { expr, .. } => {
                let expr = self.typed_expression_nodes.remove(&Self::pointer_key(expr.as_ref()))?;
                let category = expr.category;
                (TypedExprKind::Grouping { expr: Box::new(expr) }, category)
            }
            Expr::ArrayLiteral { elements, .. } => {
                let elements = elements
                    .iter()
                    .map(|expr| self.typed_expression_nodes.remove(&Self::pointer_key(expr)))
                    .collect::<Option<Vec<_>>>()?;
                (TypedExprKind::ArrayLiteral { elements }, ValueCategory::RValue)
            }
            Expr::Unary { op, side, expr, .. } => {
                let operand = self.typed_expression_nodes.remove(&Self::pointer_key(expr.as_ref()))?;
                let operation = Box::new(TypedOperationFacts {
                    operator: TypedOperator::Unary(*op),
                    left_type: operand.ty.clone(),
                    right_type: None,
                    effective_left_type: operand.ty.clone(),
                    effective_right_type: None,
                    result_type: ty.clone(),
                    conversions: Vec::new(),
                });
                (
                    TypedExprKind::Unary {
                        operator: *op,
                        side: *side,
                        operand: Box::new(operand),
                        operation: Some(operation),
                    },
                    ValueCategory::RValue,
                )
            }
            Expr::Binary { left, op, right, .. } => {
                let left = self.typed_expression_nodes.remove(&Self::pointer_key(left.as_ref()))?;
                let right = self.typed_expression_nodes.remove(&Self::pointer_key(right.as_ref()))?;
                let operation = Self::binary_operation_facts(*op, &left, &right, &ty);
                (
                    TypedExprKind::Binary {
                        operator: *op,
                        left: Box::new(left),
                        right: Box::new(right),
                        operation: Some(Box::new(operation)),
                    },
                    ValueCategory::RValue,
                )
            }
            Expr::Cast { expr, target_type, .. } => {
                (self.materialize_cast_expr(expr, target_type, &metadata)?, ValueCategory::RValue)
            }
            Expr::Assign { op, target, value, .. } => {
                (self.materialize_assign_expr(*op, target, value)?, ValueCategory::RValue)
            }
            Expr::Call { callee, arguments, .. } => {
                (self.materialize_call_expr(Self::pointer_key(expression), callee, arguments)?, ValueCategory::RValue)
            }
            Expr::ArrayAccess { array, index, .. } => {
                let array = self.typed_expression_nodes.remove(&Self::pointer_key(array.as_ref()))?;
                let index = self.typed_expression_nodes.remove(&Self::pointer_key(index.as_ref()))?;
                (
                    TypedExprKind::ArrayAccess {
                        array: Box::new(array),
                        index: Box::new(index),
                        element_type: Box::new(ty.clone()),
                    },
                    ValueCategory::LValue,
                )
            }
        };
        Some(TypedExpr { ty, category, metadata, kind })
    }

    fn materialize_cast_expr(
        &mut self, expr: &Expr, target_type: &TypeSyntax, metadata: &TypedNodeMetadata,
    ) -> Option<TypedExprKind> {
        let expr = self.typed_expression_nodes.remove(&Self::pointer_key(expr))?;
        let target_type = self.resolved_type_syntax.get(&Self::pointer_key(target_type))?.clone();
        let conversion = (expr.ty != target_type).then(|| {
            Box::new(ConversionFact {
                source_type: expr.ty.clone(),
                destination_type: target_type.clone(),
                kind: ConversionKind::ExplicitCast,
                syntax_node_id: metadata.syntax_node_id,
                span: metadata.span.clone(),
                synthetic: false,
            })
        });
        Some(TypedExprKind::Cast { expr: Box::new(expr), target_type: Box::new(target_type), conversion })
    }

    fn materialize_assign_expr(&mut self, op: AssignmentOp, target: &Expr, value: &Expr) -> Option<TypedExprKind> {
        let target = self.typed_expression_nodes.remove(&Self::pointer_key(target))?;
        let value = self.typed_expression_nodes.remove(&Self::pointer_key(value))?;
        let conversion = (value.ty != target.ty).then(|| {
            Box::new(ConversionFact {
                source_type: value.ty.clone(),
                destination_type: target.ty.clone(),
                kind: Self::conversion_kind(&value.ty, &target.ty, ConversionKind::AssignmentCoercion),
                syntax_node_id: value.metadata.syntax_node_id,
                span: value.metadata.span.clone(),
                synthetic: true,
            })
        });
        let operation = op
            .compound_binary_op()
            .map(|binary_op| Box::new(Self::binary_operation_facts(binary_op, &target, &value, &target.ty)));
        Some(TypedExprKind::Assignment {
            operator: op,
            target_type: Box::new(target.ty.clone()),
            value_type: Box::new(value.ty.clone()),
            target_category: target.category,
            value_category: value.category,
            writable: true,
            target: Box::new(target),
            value: Box::new(value),
            conversion,
            operation,
        })
    }

    fn materialize_call_expr(&mut self, call_key: usize, callee: &Expr, arguments: &[Expr]) -> Option<TypedExprKind> {
        let binding_id = *self.call_binding_ids.get(&call_key)?;
        let signature = self.typed_function_signatures.get(&binding_id)?.clone();
        let mut typed_arguments = Vec::with_capacity(arguments.len());
        for (index, argument) in arguments.iter().enumerate() {
            let value = self.typed_expression_nodes.remove(&Self::pointer_key(argument))?;
            let expected_type =
                signature.parameters.get(index).map_or_else(|| value.ty.clone(), |parameter| parameter.ty.clone());
            let conversion = (value.ty != expected_type).then(|| {
                Box::new(ConversionFact {
                    source_type: value.ty.clone(),
                    destination_type: expected_type.clone(),
                    kind: Self::conversion_kind(&value.ty, &expected_type, ConversionKind::ArgumentCoercion),
                    syntax_node_id: value.metadata.syntax_node_id,
                    span: value.metadata.span.clone(),
                    synthetic: true,
                })
            });
            typed_arguments.push(TypedCallArgument { actual_type: value.ty.clone(), expected_type, value, conversion });
        }
        let Expr::Variable { name, .. } = callee else { return None };
        Some(TypedExprKind::Call {
            callee: TypedFunctionReference { binding_id, name: Arc::clone(name), signature: Some(Box::new(signature)) },
            arguments: typed_arguments,
        })
    }

    fn ensure_typed_target(&mut self, expression: &Expr) -> Option<()> {
        let key = Self::pointer_key(expression);
        if self.typed_expression_nodes.contains_key(&key) {
            return Some(());
        }
        if let Expr::Grouping { expr, .. } = expression {
            self.ensure_typed_target(expr)?;
        }
        let typed = self.materialize_typed_expression(expression)?;
        self.typed_expression_nodes.insert(key, typed);
        Some(())
    }
    fn binary_operation_facts(
        operator: BinaryOp, left: &TypedExpr, right: &TypedExpr, result_type: &ResolvedType,
    ) -> TypedOperationFacts {
        let promote = matches!(
            operator,
            BinaryOp::BitwiseAnd
                | BinaryOp::BitwiseOr
                | BinaryOp::BitwiseXor
                | BinaryOp::ShiftLeft
                | BinaryOp::ShiftRight
        ) || (Self::resolved_numeric(&left.ty)
            && Self::resolved_numeric(&right.ty)
            && matches!(
                operator,
                BinaryOp::Add
                    | BinaryOp::Subtract
                    | BinaryOp::Multiply
                    | BinaryOp::Divide
                    | BinaryOp::Modulo
                    | BinaryOp::Equal
                    | BinaryOp::NotEqual
                    | BinaryOp::Less
                    | BinaryOp::LessEqual
                    | BinaryOp::Greater
                    | BinaryOp::GreaterEqual
            ));
        let (effective_left_type, effective_right_type) = if promote {
            let common = Self::promote_resolved_types(&left.ty, &right.ty);
            (common.clone(), common)
        } else {
            (left.ty.clone(), right.ty.clone())
        };
        let mut conversions = Vec::new();
        if left.ty != effective_left_type {
            conversions.push(ConversionFact {
                source_type: left.ty.clone(),
                destination_type: effective_left_type.clone(),
                kind: ConversionKind::NumericPromotion,
                syntax_node_id: left.metadata.syntax_node_id,
                span: left.metadata.span.clone(),
                synthetic: true,
            });
        }
        if right.ty != effective_right_type {
            conversions.push(ConversionFact {
                source_type: right.ty.clone(),
                destination_type: effective_right_type.clone(),
                kind: ConversionKind::NumericPromotion,
                syntax_node_id: right.metadata.syntax_node_id,
                span: right.metadata.span.clone(),
                synthetic: true,
            });
        }
        TypedOperationFacts {
            operator: TypedOperator::Binary(operator),
            left_type: left.ty.clone(),
            right_type: Some(right.ty.clone()),
            effective_left_type,
            effective_right_type: Some(effective_right_type),
            result_type: result_type.clone(),
            conversions,
        }
    }

    fn conversion_kind(source: &ResolvedType, target: &ResolvedType, fallback: ConversionKind) -> ConversionKind {
        if *source == ResolvedType::NullPtr {
            match target {
                ResolvedType::Array { .. } => ConversionKind::NullToArray,
                ResolvedType::Vector { .. } => ConversionKind::NullToVector,
                ResolvedType::Custom { .. } => ConversionKind::NullToCustom,
                _ => fallback,
            }
        } else if Self::resolved_numeric(source) && Self::resolved_numeric(target) {
            ConversionKind::NumericPromotion
        } else {
            fallback
        }
    }

    const fn resolved_numeric(ty: &ResolvedType) -> bool {
        matches!(
            ty,
            ResolvedType::I8
                | ResolvedType::I16
                | ResolvedType::I32
                | ResolvedType::I64
                | ResolvedType::U8
                | ResolvedType::U16
                | ResolvedType::U32
                | ResolvedType::U64
                | ResolvedType::F32
                | ResolvedType::F64
        )
    }

    fn promote_resolved_types(left: &ResolvedType, right: &ResolvedType) -> ResolvedType {
        let hierarchy = [
            ResolvedType::F64,
            ResolvedType::F32,
            ResolvedType::U64,
            ResolvedType::I64,
            ResolvedType::U32,
            ResolvedType::I32,
            ResolvedType::U16,
            ResolvedType::I16,
            ResolvedType::U8,
            ResolvedType::I8,
        ];
        hierarchy.iter().find(|ty| **ty == *left || **ty == *right).cloned().unwrap_or_else(|| left.clone())
    }

    // Helper method per dichiarare simboli
    /// Records a symbol declaration error in the type checker's error collection.
    ///
    /// Delegates declaration to the symbol table and stores any resulting
    /// compilation error for reporting after the semantic analysis pass.
    fn declare_symbol(&mut self, name: impl Into<Arc<str>>, symbol: Symbol, declared_at: &SourceSpan) {
        let name = name.into();
        match self.symbol_table.declare(Arc::clone(&name), symbol, declared_at.clone()) {
            Ok(()) if self.capture_typed_facts => {
                let id = self.allocate_binding_id();
                if let Some(scope) = self.binding_scopes.last_mut() {
                    scope.insert(name, id);
                }
            }
            Ok(()) => {}
            Err(error) => self.errors.push(error),
        }
    }

    const fn allocate_binding_id(&mut self) -> BindingId {
        let id = BindingId::new(self.next_binding_id);
        self.next_binding_id = self.next_binding_id.saturating_add(1);
        id
    }

    fn lookup_binding_id(&self, name: &str) -> Option<BindingId> {
        self.binding_scopes.iter().rev().find_map(|scope| scope.get(name).copied())
    }

    fn pointer_key<T>(value: &T) -> usize {
        std::ptr::from_ref(value) as usize
    }

    fn push_scope(&mut self, kind: ScopeKind, span: Option<SourceSpan>) {
        self.symbol_table.push_scope(kind, span);
        self.binding_scopes.push(HashMap::new());
    }

    fn pop_scope(&mut self) {
        self.symbol_table.pop_scope();
        if self.binding_scopes.len() > 1 {
            self.binding_scopes.pop();
        }
    }

    /// Visits each statement in source order.
    ///
    /// Each statement is dispatched to the corresponding semantic analysis
    /// routine.
    fn visit_statements(&mut self, statements: &[Stmt]) {
        for stmt in statements {
            self.visit_stmt(stmt);
        }
    }

    /// Dispatches a statement to its specialized semantic analysis routine.
    ///
    /// The visitor handles expressions, declarations, functions, control-flow
    /// constructs, blocks, returns, and loop-control statements.
    /// Lowers a source-level type annotation into the semantic type model.
    ///
    /// Array extent expressions remain attached to the semantic array type because
    /// this language currently permits non-literal extent expressions.
    fn resolve_type_syntax(&mut self, type_syntax: &TypeSyntax) -> Type {
        let resolved = match type_syntax {
            TypeSyntax::I8 => Type::I8,
            TypeSyntax::I16 => Type::I16,
            TypeSyntax::I32 => Type::I32,
            TypeSyntax::I64 => Type::I64,
            TypeSyntax::U8 => Type::U8,
            TypeSyntax::U16 => Type::U16,
            TypeSyntax::U32 => Type::U32,
            TypeSyntax::U64 => Type::U64,
            TypeSyntax::F32 => Type::F32,
            TypeSyntax::F64 => Type::F64,
            TypeSyntax::Char => Type::Char,
            TypeSyntax::String => Type::String,
            TypeSyntax::Bool => Type::Bool,
            TypeSyntax::Custom { name } => {
                if self.capture_typed_facts && !self.custom_type_binding_ids.contains_key(name) {
                    let id = self.allocate_binding_id();
                    self.custom_type_binding_ids.insert(Arc::clone(name), id);
                }
                Type::Custom { name: name.clone() }
            }
            TypeSyntax::Array { element_type, size } => {
                Type::Array { element_type: Box::new(self.resolve_type_syntax(element_type)), size: size.clone() }
            }
            TypeSyntax::Vector { element_type } => {
                Type::Vector { element_type: Box::new(self.resolve_type_syntax(element_type)) }
            }
            TypeSyntax::Void => Type::Void,
        };
        if self.capture_typed_facts {
            let typed_type = self.resolved_type(&resolved);
            self.resolved_type_syntax.insert(Self::pointer_key(type_syntax), typed_type);
        }
        resolved
    }

    fn visit_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Expression { expr } => {
                self.visit_expr(expr);
            }
            Stmt::VarDeclaration { bindings, type_annotation, is_mutable, span } => {
                self.visit_var_declaration(bindings, type_annotation, *is_mutable, span);
            }
            Stmt::Function { name, parameters, return_type, body, span } => {
                self.visit_function(name, parameters, return_type, body, span, false);
            }
            Stmt::If { condition, then_branch, else_branch, span } => {
                self.visit_if(condition, then_branch, else_branch, span);
            }
            Stmt::While { condition, body, span } => {
                self.visit_while(condition, body, span);
            }
            Stmt::For { initializer, condition, increment, body, span } => {
                self.visit_for(initializer, condition, increment, body, span);
            }
            Stmt::Block { statements, span } => self.visit_block(statements, span),
            Stmt::Return { value, span } => self.visit_return(value.as_ref(), span),
            Stmt::Break { span } => self.visit_break(span),
            Stmt::Continue { span } => self.visit_continue(span),
            Stmt::MainFunction { body, span } => {
                self.visit_main_function(body, span);
            }
        }

        if self.capture_typed_facts {
            let ids = match stmt {
                Stmt::VarDeclaration { bindings, .. } => {
                    bindings.iter().filter_map(|binding| self.lookup_binding_id(&binding.name)).collect::<Vec<_>>()
                }
                Stmt::Function { name, .. } => self.lookup_binding_id(name).into_iter().collect(),
                Stmt::MainFunction { .. } => self.lookup_binding_id("main").into_iter().collect(),
                _ => Vec::new(),
            };
            if !ids.is_empty() {
                self.statement_binding_ids.insert(Self::pointer_key(stmt), ids);
            }
            if let Some(typed_statement) = self.materialize_typed_statement(stmt) {
                self.typed_statement_nodes.insert(Self::pointer_key(stmt), typed_statement);
            }
        }
    }

    /// Validates variable initializers and registers declared variables.
    ///
    /// An initializer must be assignable to the declared type. Each binding is
    /// then inserted into the current scope with its type, mutability, and source
    /// location.
    fn visit_var_declaration(
        &mut self, bindings: &[VarBinding], type_syntax: &TypeSyntax, is_mutable: bool, span: &SourceSpan,
    ) {
        let type_annotation = self.resolve_type_syntax(type_syntax);

        for binding in bindings {
            if let Some(init_expr) = binding.initializer.as_ref()
                && let Some(init_type) = self.visit_expr(init_expr)
                && !self.is_assignable(&init_type, &type_annotation)
            {
                self.type_error_with_code(
                    Some(ErrorCode::E2002),
                    format!("Cannot assign {init_type} to {type_annotation} for variable '{}'", binding.name),
                    init_expr.span(),
                );
            }

            self.declare_symbol(
                Arc::clone(&binding.name),
                Symbol::Variable(VariableSymbol {
                    name: Arc::clone(&binding.name),
                    ty: type_annotation.clone(),
                    mutable: is_mutable,
                    defined_at: span.clone(),
                    last_assignment: None,
                }),
                span,
            );
        }
    }

    /// Registers and analyzes a function declaration.
    ///
    /// Creates the function symbol, establishes a function scope, registers its
    /// parameters, checks the function body, and verifies that non-void functions
    /// contain a valid return path.
    fn visit_function(
        &mut self, name: &Arc<str>, parameters: &[Parameter], return_type: &TypeSyntax, body: &Stmt, span: &SourceSpan,
        is_main: bool,
    ) {
        let resolved_return_type = self.resolve_type_syntax(return_type);
        let resolved_parameters = parameters
            .iter()
            .map(|parameter| ResolvedParameter {
                name: parameter.name.clone(),
                ty: self.resolve_type_syntax(&parameter.type_annotation),
                defined_at: parameter.span.clone(),
            })
            .collect::<Vec<_>>();
        let func_symbol = FunctionSymbol {
            name: Arc::clone(name),
            parameters: resolved_parameters.clone(),
            return_type: resolved_return_type.clone(),
            defined_at: span.clone(),
        };
        self.declare_symbol(Arc::clone(name), Symbol::Function(func_symbol), span);
        let function_binding_id = self.lookup_binding_id(name);
        self.push_scope(ScopeKind::Function, Some(span.clone()));
        self.return_type_stack.push(resolved_return_type.clone());
        self.declare_function_parameters(parameters, &resolved_parameters);
        if self.capture_typed_facts
            && let Some(binding_id) = function_binding_id
        {
            let return_type = self
                .resolved_type_syntax
                .get(&Self::pointer_key(return_type))
                .cloned()
                .unwrap_or_else(|| self.resolved_type(&resolved_return_type));
            let signature_parameters = parameters
                .iter()
                .zip(&resolved_parameters)
                .filter_map(|(source_parameter, parameter)| {
                    self.parameter_binding_ids.get(&Self::pointer_key(source_parameter)).copied().map(|parameter_id| {
                        crate::semantic::typed_ast::bindings::ResolvedParameter {
                            binding_id: parameter_id,
                            name: Arc::clone(&parameter.name),
                            ty: self
                                .resolved_type_syntax
                                .get(&Self::pointer_key(&source_parameter.type_annotation))
                                .cloned()
                                .unwrap_or_else(|| self.resolved_type(&parameter.ty)),
                        }
                    })
                })
                .collect();
            let signature =
                ResolvedFunctionSignature { parameters: signature_parameters, return_type: return_type.clone() };
            self.typed_function_signatures.insert(binding_id, signature.clone());
            self.typed_bindings.push(BindingDeclaration {
                id: binding_id,
                name: Arc::clone(name),
                kind: if is_main { BindingKind::MainFunction } else { BindingKind::Function },
                ty: Some(return_type),
                signature: Some(signature),
                writable: None,
                declaration_span: Some(span.clone()),
            });
        }
        match body {
            Stmt::Block { statements, .. } => {
                self.visit_statements(statements);
                if self.capture_typed_facts
                    && let Some(typed_body) = self.materialize_typed_statement(body)
                {
                    self.typed_statement_nodes.insert(Self::pointer_key(body), typed_body);
                }
            }
            _ => self.visit_stmt(body),
        }

        if resolved_return_type != Type::Void && !self.function_has_return(body) {
            self.type_error_with_code(
                Some(ErrorCode::E2003),
                format!(
                    "Function '{name}' may not return value in all code paths (expected return type: {resolved_return_type})"
                ),
                span,
            );
        }
        self.return_type_stack.pop();
        self.pop_scope();
    }

    /// Declares function parameters in the current scope and records their typed bindings.
    fn declare_function_parameters(&mut self, parameters: &[Parameter], resolved_parameters: &[ResolvedParameter]) {
        for (source_parameter, param) in parameters.iter().zip(resolved_parameters) {
            self.declare_symbol(
                Arc::clone(&param.name),
                Symbol::Variable(VariableSymbol {
                    name: Arc::clone(&param.name),
                    ty: param.ty.clone(),
                    mutable: true,
                    defined_at: param.defined_at.clone(),
                    last_assignment: None,
                }),
                &param.defined_at,
            );
            if self.capture_typed_facts
                && let Some(binding_id) = self.lookup_binding_id(&param.name)
            {
                self.parameter_binding_ids.insert(Self::pointer_key(source_parameter), binding_id);
                let ty = self
                    .resolved_type_syntax
                    .get(&Self::pointer_key(&source_parameter.type_annotation))
                    .cloned()
                    .unwrap_or_else(|| self.resolved_type(&param.ty));
                self.typed_bindings.push(BindingDeclaration {
                    id: binding_id,
                    name: Arc::clone(&param.name),
                    kind: BindingKind::Parameter,
                    ty: Some(ty),
                    signature: None,
                    writable: Some(true),
                    declaration_span: Some(param.defined_at.clone()),
                });
            }
        }
    }

    /// Type-checks the program entry point as a void function.
    ///
    /// The main function is analyzed using the regular function checking logic
    /// with no parameters and a Void return type.
    fn visit_main_function(&mut self, body: &Stmt, span: &SourceSpan) {
        self.visit_function(&Arc::from("main"), &[], &TypeSyntax::Void, body, span, true);
    }

    /// Validates that a control-flow condition has boolean type.
    ///
    /// Reports E2004 when the condition expression produces a non-boolean type.
    fn check_condition(&mut self, condition: &Expr, construct: &str) {
        if let Some(cond_type) = self.visit_expr(condition)
            && cond_type != Type::Bool
        {
            self.type_error_with_code(
                Some(ErrorCode::E2004),
                format!("Condition in {construct} must be boolean, found {cond_type}"),
                condition.span(),
            );
        }
    }

    /// Type-checks an if statement and both of its possible branches.
    ///
    /// The condition must be boolean. Present else or else-if branches are
    /// visited using the same statement analysis rules.
    fn visit_if(&mut self, condition: &Expr, then_branch: &Stmt, else_branch: &ElseBranch, _span: &SourceSpan) {
        self.check_condition(condition, "'if' statement");
        self.visit_stmt(then_branch);

        match else_branch {
            ElseBranch::None => {}
            ElseBranch::Block(stmt) | ElseBranch::ElseIf(stmt) => {
                self.visit_stmt(stmt);
            }
        }
    }

    /// Type-checks a while loop and manages loop scope and context.
    ///
    /// The loop condition must be boolean. A block scope is created for the loop
    /// body and the loop state is restored after the body is analyzed.
    fn visit_while(&mut self, condition: &Expr, body: &Stmt, _span: &SourceSpan) {
        self.check_condition(condition, "'while' loop");

        let was_in_loop = self.in_loop;
        self.in_loop = true;
        self.push_scope(ScopeKind::Block, Some(condition.span().clone()));
        self.visit_stmt(body);
        self.pop_scope();
        self.in_loop = was_in_loop;
    }

    #[allow(clippy::ref_option)]
    /// Type-checks a for loop and manages its lexical and loop context.
    ///
    /// The initializer, optional condition, increment expression, and body are
    /// analyzed in a dedicated block scope. The loop state is restored afterward.
    fn visit_for(
        &mut self, initializer: &Option<Box<Stmt>>, condition: &Option<Expr>, increment: &Option<Expr>, body: &Stmt,
        span: &SourceSpan,
    ) {
        self.push_scope(ScopeKind::Block, Some(span.clone()));

        if let Some(init) = initializer {
            self.visit_stmt(init);
        }
        if let Some(cond) = condition {
            self.check_condition(cond, "For loop");
        }
        if let Some(inc) = increment {
            self.visit_expr(inc);
        }

        let was_in_loop = self.in_loop;
        self.in_loop = true;
        self.visit_stmt(body);
        self.in_loop = was_in_loop;

        self.pop_scope();
    }

    /// Creates a block scope and type-checks all statements inside it.
    ///
    /// The scope is removed after all contained statements have been analyzed.
    fn visit_block(&mut self, statements: &[Stmt], span: &SourceSpan) {
        self.push_scope(ScopeKind::Block, Some(span.clone()));
        self.visit_statements(statements);
        self.pop_scope();
    }

    /// Validates a return statement against the current function return type.
    ///
    /// Reports errors when a return appears outside a function, returns a value
    /// from a void function, omits a required value, or returns an incompatible
    /// value.
    fn visit_return(&mut self, value: Option<&Expr>, span: &SourceSpan) {
        if self.return_type_stack.is_empty() {
            self.type_error_with_code(Some(ErrorCode::E2005), "Return statement must be inside function body", span);
            return;
        }
        let expected_type = self.return_type_stack.last().cloned().unwrap_or(Type::Void);
        match (value, &expected_type) {
            (Some(expr), Type::Void) => {
                self.type_error_with_code(
                    Some(ErrorCode::E2006),
                    "Cannot return a value from void function",
                    expr.span(),
                );
            }
            (Some(expr), _) => {
                if let Some(actual_type) = self.visit_expr(expr)
                    && !self.is_assignable(&actual_type, &expected_type)
                {
                    self.type_error_with_code(
                        Some(ErrorCode::E2007),
                        format!("Return type mismatch: expected {expected_type} found {actual_type}"),
                        expr.span(),
                    );
                }
            }
            (None, Type::Void) => {}
            (None, _) => {
                self.type_error_with_code(
                    Some(ErrorCode::E2008),
                    format!("Return type mismatch, expected {expected_type} found Void"),
                    span,
                );
            }
        }
    }

    /// Validates a break statement.
    ///
    /// A break is valid only while the type checker is analyzing a loop.
    fn visit_break(&mut self, span: &SourceSpan) {
        if !self.in_loop {
            self.type_error_with_code(Some(ErrorCode::E2009), "Break statement outside loop", span);
        }
    }

    /// Validates a continue statement.
    ///
    /// A continue is valid only while the type checker is analyzing a loop.
    fn visit_continue(&mut self, span: &SourceSpan) {
        if !self.in_loop {
            self.type_error_with_code(Some(ErrorCode::E2010), "Continue statement outside loop", span);
        }
    }

    /// Dispatches an expression to the appropriate type-checking routine.
    ///
    /// Returns the inferred or declared type of the expression when analysis
    /// succeeds.
    fn visit_expr(&mut self, expr: &Expr) -> Option<Type> {
        let result = match expr {
            Expr::Binary { left, op, right, span } => self.visit_binary_expr(left, *op, right, span),
            Expr::Cast { expr, target_type, span } => {
                let resolved_target = self.resolve_type_syntax(target_type);
                self.visit_cast_expr(expr, &resolved_target, span)
            }
            Expr::Unary { op, expr, span, .. } => self.visit_unary_expr(*op, expr, span),
            Expr::Grouping { expr, span: _ } => self.visit_expr(expr),
            Expr::Literal { value, span } => self.visit_literal(value, span),
            Expr::ArrayLiteral { elements, span } => self.visit_array_literal(elements, span),
            Expr::Variable { name, span } => self.visit_variable(name, span),
            Expr::Assign { target, op, value, span } => self.visit_assign(target, *op, value, span),
            Expr::Call { callee, arguments, span } => self.visit_call(callee, arguments, span),
            Expr::ArrayAccess { array, index, span } => self.visit_array_access(array, index, span),
        };

        if self.capture_typed_facts
            && let Some(ty) = &result
        {
            self.expression_types.insert(Self::pointer_key(expr), ty.clone());
            match expr {
                Expr::Variable { name, .. } => {
                    if let Some(binding_id) = self.lookup_binding_id(name) {
                        self.expression_binding_ids.insert(Self::pointer_key(expr), binding_id);
                    }
                }
                Expr::Call { callee, .. } => {
                    if let Expr::Variable { name, .. } = callee.as_ref()
                        && let Some(binding_id) = self.lookup_binding_id(name)
                    {
                        self.call_binding_ids.insert(Self::pointer_key(expr), binding_id);
                    }
                }
                Expr::Unary { op: UnaryOp::Increment | UnaryOp::Decrement, expr: operand, .. } => {
                    self.remember_expression_type(operand, ty.clone());
                    let _ = self.ensure_typed_target(operand);
                }
                _ => {}
            }
            if let Some(typed_expression) = self.materialize_typed_expression(expr) {
                self.typed_expression_nodes.insert(Self::pointer_key(expr), typed_expression);
            }
        }
        result
    }

    fn remember_expression_type(&mut self, expr: &Expr, ty: Type) {
        if !self.capture_typed_facts {
            return;
        }
        self.expression_types.insert(Self::pointer_key(expr), ty.clone());
        match expr {
            Expr::Variable { name, .. } => {
                if let Some(binding_id) = self.lookup_binding_id(name) {
                    self.expression_binding_ids.insert(Self::pointer_key(expr), binding_id);
                }
            }
            Expr::Grouping { expr: inner, .. } => self.remember_expression_type(inner, ty),
            _ => {}
        }
    }

    /// Type-checks explicit casts without changing implicit assignability.
    ///
    /// In addition to numeric conversions, this accepts char-to-string casts,
    /// null-pointer-to-aggregate casts, and identity casts. String parsing,
    /// arbitrary custom conversions, and pointer reinterpretation are unsupported.
    fn visit_cast_expr(&mut self, expr: &Expr, target_type: &Type, span: &SourceSpan) -> Option<Type> {
        let source_type = self.visit_expr(expr)?;
        let source_numeric = Self::is_numeric(&source_type);
        let target_numeric = Self::is_numeric(target_type);
        let aggregate_target = matches!(target_type, Type::Array { .. } | Type::Vector { .. } | Type::Custom { .. });
        let same_type = source_type == *target_type
            || (self.is_assignable(&source_type, target_type) && self.is_assignable(target_type, &source_type));
        let supported = (source_numeric && (target_numeric || matches!(target_type, Type::Char | Type::Bool)))
            || (matches!(source_type, Type::Char | Type::Bool) && target_numeric)
            || (matches!(source_type, Type::Char) && matches!(target_type, Type::String))
            || (matches!(source_type, Type::NullPtr) && aggregate_target)
            || same_type;

        if supported {
            Some(target_type.clone())
        } else {
            self.type_error_with_code(
                Some(ErrorCode::E2002),
                format!("Unsupported explicit cast from {source_type} to {target_type}"),
                span,
            );
            None
        }
    }

    /// Type-checks a binary expression and determines its resulting type.
    ///
    /// Assignment expressions use the same type rules through
    /// `check_binary_operation`, without being represented as binary nodes.
    fn visit_binary_expr(&mut self, left: &Expr, op: BinaryOp, right: &Expr, span: &SourceSpan) -> Option<Type> {
        let left_type = self.visit_expr(left);
        let right_type = self.visit_expr(right);

        let (Some(left_type), Some(right_type)) = (left_type, right_type) else {
            return None;
        };

        self.check_binary_operation(op, left_type, right_type, span, left.span())
    }

    #[allow(clippy::too_many_lines)]
    /// Applies binary operator type rules to already-resolved operand types.
    ///
    /// This is shared by binary expressions and compound assignments. It does
    /// not traverse expressions or perform assignment-target mutability checks.
    fn check_binary_operation(
        &mut self, op: BinaryOp, mut left_type: Type, mut right_type: Type, span: &SourceSpan, left_span: &SourceSpan,
    ) -> Option<Type> {
        // Bitwise and shift operators require integer operands.
        if matches!(
            op,
            BinaryOp::BitwiseAnd
                | BinaryOp::BitwiseOr
                | BinaryOp::BitwiseXor
                | BinaryOp::ShiftLeft
                | BinaryOp::ShiftRight
        ) {
            if Self::is_integer_type(&left_type) && Self::is_integer_type(&right_type) {
                let common_type = self.promote_numeric_types(&left_type, &right_type);
                left_type = common_type.clone();
                right_type = common_type;
            } else {
                self.type_error_with_code(
                    Some(ErrorCode::E2011),
                    format!(
                        "Bitwise operator '{op:?}' require integer operand types, found {left_type} and {right_type}"
                    ),
                    span,
                );
                return None;
            }
        }

        // Arithmetic and comparison operators promote compatible numeric operands.
        if matches!(
            op,
            BinaryOp::Add
                | BinaryOp::Subtract
                | BinaryOp::Multiply
                | BinaryOp::Divide
                | BinaryOp::Modulo
                | BinaryOp::Equal
                | BinaryOp::NotEqual
                | BinaryOp::Less
                | BinaryOp::LessEqual
                | BinaryOp::Greater
                | BinaryOp::GreaterEqual
        ) && Self::is_numeric(&left_type)
            && Self::is_numeric(&right_type)
        {
            let common_type = self.promote_numeric_types(&left_type, &right_type);
            left_type = common_type.clone();
            right_type = common_type;
        }

        let compatibility_error = match op {
            BinaryOp::And | BinaryOp::Or => {
                if self.are_compatible(&left_type, &right_type) {
                    None
                } else {
                    Some((
                        ErrorCode::E2012,
                        format!(
                            "Logical operator '{op:?}' requires boolean operands types, found {left_type} and {right_type}"
                        ),
                    ))
                }
            }
            BinaryOp::Add | BinaryOp::Subtract | BinaryOp::Multiply | BinaryOp::Divide | BinaryOp::Modulo => {
                if self.are_compatible(&left_type, &right_type) {
                    None
                } else {
                    Some((
                        ErrorCode::E2013,
                        format!(
                            "Binary operator '{op:?}' requires numeric operands, found {left_type} and {right_type}"
                        ),
                    ))
                }
            }
            BinaryOp::Equal
            | BinaryOp::NotEqual
            | BinaryOp::Less
            | BinaryOp::LessEqual
            | BinaryOp::Greater
            | BinaryOp::GreaterEqual => {
                if self.are_compatible(&left_type, &right_type) {
                    None
                } else {
                    Some((
                        ErrorCode::E2014,
                        format!(
                            "Comparison operator '{op:?}' requires compatible types, found {left_type} and {right_type}"
                        ),
                    ))
                }
            }
            BinaryOp::BitwiseAnd
            | BinaryOp::BitwiseOr
            | BinaryOp::BitwiseXor
            | BinaryOp::ShiftLeft
            | BinaryOp::ShiftRight => None,
        };

        if let Some((code, message)) = compatibility_error {
            self.type_error_with_code(Some(code), message, span);
            return None;
        }

        Some(match op {
            BinaryOp::Add | BinaryOp::Subtract | BinaryOp::Multiply | BinaryOp::Divide | BinaryOp::Modulo => {
                if !Self::is_numeric(&left_type) {
                    self.type_error_with_code(
                        Some(ErrorCode::E2016),
                        format!("Arithmetic operation not supported for {left_type}"),
                        left_span,
                    );
                }
                left_type
            }
            BinaryOp::Equal
            | BinaryOp::NotEqual
            | BinaryOp::Less
            | BinaryOp::LessEqual
            | BinaryOp::Greater
            | BinaryOp::GreaterEqual => Type::Bool,
            BinaryOp::And | BinaryOp::Or => {
                if left_type != Type::Bool {
                    self.type_error_with_code(
                        Some(ErrorCode::E2017),
                        format!("Logical operation requires bool, found {left_type}"),
                        left_span,
                    );
                }
                Type::Bool
            }
            BinaryOp::BitwiseAnd
            | BinaryOp::BitwiseOr
            | BinaryOp::BitwiseXor
            | BinaryOp::ShiftLeft
            | BinaryOp::ShiftRight => left_type,
        })
    }

    /// Type-checks a unary expression and returns its resulting type.
    ///
    /// Validates numeric, boolean, integer, and mutability requirements for
    /// negation, logical and bitwise not, increment, and decrement operations.
    fn visit_unary_expr(&mut self, op: UnaryOp, expr: &Expr, _span: &SourceSpan) -> Option<Type> {
        let expr_type = match op {
            UnaryOp::Increment | UnaryOp::Decrement => {
                let mut target = expr;
                while let Expr::Grouping { expr: inner, .. } = target {
                    target = inner.as_ref();
                }
                self.visit_assignment_target(target)?
            }
            _ => self.visit_expr(expr)?,
        };

        match op {
            UnaryOp::Negate => {
                if Self::is_numeric(&expr_type) {
                    Some(expr_type)
                } else {
                    self.type_error_with_code(
                        Some(ErrorCode::E2018),
                        format!("Negation requires numeric type operand, found {expr_type}"),
                        expr.span(),
                    );
                    None
                }
            }

            UnaryOp::Not => {
                if expr_type == Type::Bool {
                    Some(Type::Bool)
                } else {
                    self.type_error_with_code(
                        Some(ErrorCode::E2019),
                        format!("Logical not requires boolean type operand, found {expr_type}"),
                        expr.span(),
                    );
                    None
                }
            }

            UnaryOp::BitwiseNot => {
                if Self::is_integer_type(&expr_type) {
                    Some(expr_type)
                } else {
                    self.type_error_with_code(
                        Some(ErrorCode::E2018),
                        format!("Bitwise not requires integer operand type, found {expr_type}"),
                        expr.span(),
                    );
                    None
                }
            }

            UnaryOp::Increment | UnaryOp::Decrement => {
                if Self::is_numeric(&expr_type) {
                    Some(expr_type)
                } else {
                    self.type_error_with_code(
                        Some(ErrorCode::E2018),
                        format!("Increment/decrement requires numeric operand, found {expr_type}"),
                        expr.span(),
                    );
                    None
                }
            }
        }
    }

    #[allow(clippy::unnecessary_wraps)]
    /// Infers the type represented by a literal value.
    ///
    /// Numeric literals are classified according to their parsed number type,
    /// while string, character, boolean, and null-pointer literals map directly
    /// to their corresponding Descar types.
    const fn visit_literal(&self, value: &LiteralValue, _span: &SourceSpan) -> Option<Type> {
        Some(match value {
            LiteralValue::Numeric(n) => self.type_of_number(n),
            LiteralValue::StringLit(_) => Type::String,
            LiteralValue::CharLit(_) => Type::Char,
            LiteralValue::Bool(_) => Type::Bool,
            LiteralValue::NullPtr => Type::NullPtr,
        })
    }

    /// Returns the Descar type represented by a parsed numeric literal.
    #[must_use]
    pub const fn type_of_number(&self, n: &Number) -> Type {
        match n {
            Number::I8(_) => Type::I8,
            Number::I16(_) => Type::I16,
            Number::I32(_) => Type::I32,
            Number::Integer(_) => Type::I64,
            Number::U8(_) => Type::U8,
            Number::U16(_) => Type::U16,
            Number::U32(_) => Type::U32,
            Number::UnsignedInteger(_) => Type::U64,
            Number::Float32(_) | Number::Scientific32(_, _) => Type::F32,
            Number::Float64(_) | Number::Scientific64(_, _) => Type::F64,
        }
    }

    fn record_array_element_type(&mut self, element_type: &mut Option<Type>, ty: Type, span: &SourceSpan) {
        match element_type.as_ref() {
            Some(prev) if !self.is_same_type(prev, &ty) => self.type_error_with_code(
                Some(ErrorCode::E2021),
                format!("All array elements must be same type, found mixed types: {prev} and {ty}"),
                span,
            ),
            Some(_) => {}
            None => *element_type = Some(ty),
        }
    }

    #[allow(clippy::cast_possible_wrap)]
    /// Infers the type of an array literal and validates its elements.
    ///
    /// Array literals must contain at least one element and all elements must have
    /// the same type. The resulting array type records the inferred element type
    /// and the literal length.
    fn visit_array_literal(&mut self, elements: &[Expr], span: &SourceSpan) -> Option<Type> {
        if elements.is_empty() {
            self.type_error_with_code(
                Some(ErrorCode::E2020),
                "Array literals must have at least one element for type inference",
                span,
            );
            return None; // Ritorna None dopo aver segnalato l'errore
        }
        let len = elements.len();
        let mut element_type = None;
        for element in elements {
            let Some(ty) = self.visit_expr(element) else { continue };
            self.record_array_element_type(&mut element_type, ty, element.span());
        }
        element_type.map(|ty| {
            // Create proper size expression with actual length
            let size_expr =
                Expr::Literal { value: LiteralValue::Numeric(Number::Integer(len as i64)), span: span.clone() };
            Type::Array { element_type: Box::new(ty), size: Box::new(size_expr) }
        })
    }

    /// Returns whether two types are identical for type-checking purposes.
    ///
    /// Array element types are compared recursively. Nonnegative integer literal
    /// lengths are normalized before comparison; if neither length can be
    /// evaluated, the expressions must be structurally equal.
    #[must_use]
    pub fn is_same_type(&self, t1: &Type, t2: &Type) -> bool {
        match (t1, t2) {
            (Type::Array { element_type: elem1, size: size1 }, Type::Array { element_type: elem2, size: size2 }) => {
                // First check if element types are the same
                if !self.is_same_type(elem1, elem2) {
                    return false;
                }

                // Then compare the sizes by evaluating the expressions
                match (self.get_size(size1), self.get_size(size2)) {
                    (Some(s1), Some(s2)) => s1 == s2,
                    (None, None) => size1 == size2,
                    _ => false,
                }
            }
            _ => t1 == t2,
        }
    }

    /// Converts a signed integer to u64 if possible.
    fn signed_to_size<T: Into<i64> + Copy>(n: T) -> Option<u64> {
        n.into().try_into().ok()
    }

    /// Evaluates a nonnegative integer literal as an array size.
    ///
    /// Returns `None` for negative integers, floating-point literals, and
    /// expressions that are not integer literals.
    #[must_use]
    pub fn get_size(&self, expr: &Expr) -> Option<u64> {
        if let Expr::Literal { value, .. } = expr {
            match value {
                LiteralValue::Numeric(Number::I8(n)) => Self::signed_to_size(*n),
                LiteralValue::Numeric(Number::I16(n)) => Self::signed_to_size(*n),
                LiteralValue::Numeric(Number::I32(n)) => Self::signed_to_size(*n),
                LiteralValue::Numeric(Number::Integer(n)) => Self::signed_to_size(*n),
                // Unsigned types (already efficient)
                LiteralValue::Numeric(Number::U8(n)) => Some(u64::from(*n)),
                LiteralValue::Numeric(Number::U16(n)) => Some(u64::from(*n)),
                LiteralValue::Numeric(Number::U32(n)) => Some(u64::from(*n)),
                LiteralValue::Numeric(Number::UnsignedInteger(n)) => Some(*n),
                _ => None,
            }
        } else {
            None
        }
    }

    /// Resolves a variable reference and returns its declared type.
    ///
    /// Reports whether the name is undefined or refers to a function instead of a
    /// variable.
    fn visit_variable(&mut self, name: &str, span: &SourceSpan) -> Option<Type> {
        if let Some(var) = self.symbol_table.lookup_variable(name) {
            Some(var.ty)
        } else {
            if self.symbol_table.lookup_function(name).is_some() {
                self.type_error_with_code(
                    Some(ErrorCode::E2022),
                    format!("'{name}' is a function and cannot be used as variable"),
                    span,
                );
            } else {
                self.type_error_with_code(Some(ErrorCode::E2023), format!("Undefined variable '{name}'"), span);
            }
            None
        }
    }

    /// Extracts the underlying variable name from a variable-like expression.
    ///
    /// Recursively unwraps grouping and array-access expressions so mutation
    /// checks can identify the base variable. Returns None for other expressions.
    fn base_variable_name(expr: &Expr) -> Option<&str> {
        match expr {
            Expr::Variable { name, .. } => Some(name),
            Expr::ArrayAccess { array, .. } | Expr::Grouping { expr: array, .. } => Self::base_variable_name(array),
            _ => None,
        }
    }

    /// Resolves an assignment target and verifies that it can be mutated.
    ///
    /// Array-element targets are checked through array-access type resolution.
    fn visit_assignment_target(&mut self, target: &Expr) -> Option<Type> {
        match target {
            Expr::Variable { name, span } => {
                if let Some(var) = self.symbol_table.lookup_variable(name) {
                    if var.mutable {
                        Some(var.ty)
                    } else {
                        self.type_error_with_code(
                            Some(ErrorCode::E2024),
                            format!("Cannot assign to immutable variable '{name}'"),
                            span,
                        );
                        None
                    }
                } else {
                    if matches!(self.symbol_table.lookup(name), Some(Symbol::Function(_))) {
                        self.type_error_with_code(
                            Some(ErrorCode::E2022),
                            format!("'{name}' is a function and cannot be used as variable"),
                            span,
                        );
                    } else {
                        self.type_error_with_code(Some(ErrorCode::E2025), format!("Undefined variable '{name}'"), span);
                    }
                    None
                }
            }
            Expr::ArrayAccess { array, index, span } => {
                let target_is_mutable = if let Some(name) = Self::base_variable_name(array)
                    && let Some(var) = self.symbol_table.lookup_variable(name)
                    && !var.mutable
                {
                    self.type_error_with_code(
                        Some(ErrorCode::E2024),
                        format!("Cannot assign to immutable variable '{name}'"),
                        span,
                    );
                    false
                } else {
                    true
                };

                let element_type = self.visit_array_access(array, index, span);
                if target_is_mutable { element_type } else { None }
            }
            _ => {
                self.type_error_with_code(Some(ErrorCode::E1003), "Invalid assignment target", target.span());
                None
            }
        }
    }

    /// Type-checks simple and compound assignment expressions.
    ///
    /// Target resolution and mutability validation are always assignment
    /// responsibilities. Compound assignments then apply the corresponding
    /// binary operation's type rules to the resolved target and value types.
    fn visit_assign(&mut self, target: &Expr, op: AssignmentOp, value: &Expr, span: &SourceSpan) -> Option<Type> {
        let target_type = self.visit_assignment_target(target);
        if let Some(ty) = &target_type {
            self.remember_expression_type(target, ty.clone());
            let _ = self.ensure_typed_target(target);
        }
        let value_type = self.visit_expr(value);
        let (Some(target_type), Some(value_type)) = (target_type, value_type) else {
            return None;
        };

        if let Some(binary_op) = op.compound_binary_op() {
            let result_type =
                self.check_binary_operation(binary_op, target_type.clone(), value_type, span, target.span())?;
            if !self.is_assignable(&result_type, &target_type) {
                self.type_error_with_code(
                    Some(ErrorCode::E2002),
                    format!("Cannot assign {result_type} to {target_type}"),
                    span,
                );
            }
            return Some(target_type);
        }

        if !self.is_assignable(&value_type, &target_type) {
            let message = match target {
                Expr::ArrayAccess { .. } => {
                    format!("Cannot assign {value_type} to array element of type {target_type}")
                }
                _ => format!("Cannot assign {value_type} to {target_type}"),
            };
            self.type_error_with_code(Some(ErrorCode::E2002), message, value.span());
        }

        Some(target_type)
    }

    /// Type-checks a function call and validates its arguments.
    ///
    /// The callee must resolve to a function. The argument count and each
    /// argument's assignability to the corresponding parameter type are checked,
    /// and the function return type is returned on success.
    fn visit_call(&mut self, callee: &Expr, arguments: &[Expr], span: &SourceSpan) -> Option<Type> {
        let Expr::Variable { name: callee_name, .. } = callee else {
            self.type_error_with_code(Some(ErrorCode::E2026), "Callee must be a function name", callee.span());
            for arg in arguments {
                self.visit_expr(arg);
            }
            return None;
        };
        let Some(func) = self.symbol_table.lookup_function(callee_name) else {
            self.type_error_with_code(
                Some(ErrorCode::E2027),
                format!("Undefined function: '{callee_name}'"),
                callee.span(),
            );
            for arg in arguments {
                self.visit_expr(arg);
            }
            return None;
        };
        if arguments.len() != func.parameters.len() {
            self.type_error_with_code(
                Some(ErrorCode::E2028),
                format!(
                    "Function '{}' expects {} arguments, found {}",
                    callee_name,
                    func.parameters.len(),
                    arguments.len()
                ),
                span,
            );
        }
        for (i, (arg, param)) in arguments.iter().zip(&func.parameters).enumerate() {
            if let Some(arg_type) = self.visit_expr(arg)
                && !self.is_assignable(&arg_type, &param.ty)
            {
                self.type_error_with_code(
                    Some(ErrorCode::E2029),
                    format!("Argument {} type mismatch: expected {}, found {}", i + 1, param.ty, arg_type),
                    arg.span(),
                );
            }
        }
        Some(func.return_type.clone())
    }

    /// Type-checks an array or vector access expression.
    ///
    /// The index must have an integer type and the target must be an array or
    /// vector. Returns the element type when both checks succeed.
    fn visit_array_access(&mut self, array: &Expr, index: &Expr, _span: &SourceSpan) -> Option<Type> {
        let array_type = self.visit_expr(array);
        let index_type = self.visit_expr(index);
        let (Some(array_type), Some(index_type)) = (array_type, index_type) else {
            return None;
        };
        if !Self::is_integer_type(&index_type) {
            self.type_error_with_code(
                Some(ErrorCode::E2030),
                format!("Array index must be integer type, found {index_type}"),
                index.span(),
            );
            return None;
        }
        match array_type {
            Type::Array { element_type, .. } | Type::Vector { element_type } => Some(*element_type),
            other_type => {
                self.type_error_with_code(
                    Some(ErrorCode::E2031),
                    format!("Cannot index into non-array type {other_type}"),
                    array.span(),
                );
                None
            }
        }
    }

    // Funzione per la promozione automatica dei tipi numerici
    /// Selects a promoted type for a binary operation.
    ///
    /// Two numeric types produce the higher-ranked type. If only one input is in
    /// the numeric hierarchy, that type is returned; if neither is, `t1` is returned.
    #[inline]
    #[must_use]
    pub fn promote_numeric_types(&self, t1: &Type, t2: &Type) -> Type {
        if let (Some(rank1), Some(rank2)) = (Self::promotion_rank(t1), Self::promotion_rank(t2)) {
            return if rank1 >= rank2 { t1.clone() } else { t2.clone() };
        }

        // Non-numeric types and unsupported pairs keep the original fallback.
        self.compute_promotion(t1, t2)
    }

    #[inline]
    /// Returns the numeric promotion rank of a type.
    ///
    /// Higher ranks represent types earlier in the numeric promotion hierarchy.
    /// Non-numeric types return None.
    fn promotion_rank(ty: &Type) -> Option<usize> {
        HIERARCHY.iter().position(|candidate| candidate == ty).map(|index| HIERARCHY.len() - index)
    }

    // Extract the original promotion logic into a separate function
    #[allow(clippy::unused_self)]
    /// Computes the promoted numeric type for a pair of types.
    ///
    /// Returns the first matching type from the numeric hierarchy. When neither
    /// input belongs to the hierarchy, the first input type is used as a fallback.
    fn compute_promotion(&self, t1: &Type, t2: &Type) -> Type {
        // Trova il tipo con rango più alto nella gerarchia
        for ty in &HIERARCHY {
            if t1 == ty || t2 == ty {
                return ty.clone();
            }
        }
        // This should never happen if HIERARCHY contains all numeric types
        // Return the first type as a fallback to maintain type safety
        t1.clone()
    }

    /// Returns whether a value of `source` type can be assigned to `target`.
    ///
    /// In addition to identical types, this accepts supported numeric widening,
    /// characters assigned to strings, null pointers assigned to arrays, vectors,
    /// or custom types, recursively assignable vectors, and arrays with assignable
    /// element types and equal evaluable lengths.
    #[inline]
    #[must_use]
    #[allow(clippy::unnested_or_patterns)]
    pub fn is_assignable(&self, source: &Type, target: &Type) -> bool {
        match (source, target) {
        // Numeric promotions
        (Type::I8, Type::I16 | Type::I32 | Type::I64 | Type::F32 | Type::F64)
        | (Type::I16, Type::I32 | Type::I64 | Type::F32 | Type::F64)
        | (Type::I32, Type::I64 | Type::F32 | Type::F64)
        | (Type::I64, Type::F64)
        | (Type::U8, Type::U16 | Type::U32 | Type::U64 | Type::F32 | Type::F64)
        | (Type::U16, Type::U32 | Type::U64 | Type::F32 | Type::F64)
        | (Type::U32, Type::U64 | Type::F32 | Type::F64)
        | (Type::U64, Type::F64)
        | (Type::F32, Type::F64)
        // Nullptr assignable to pointer types
        | (
            Type::NullPtr,
            Type::Array { .. } | Type::Vector { .. } | Type::Custom { .. },
        )
        // Char assignable to String
        | (Type::Char, Type::String) => true,
        // Array: requires compatible types and equal sizes
        (
            Type::Array {
                element_type: source_elem,
                size: source_size,
            },
            Type::Array {
                element_type: target_elem,
                size: target_size,
            },
        ) => {
            if !self.is_assignable(source_elem, target_elem) {
                return false;
            }

            match (self.get_size(source_size), self.get_size(target_size)) {
                (Some(source_val), Some(target_val)) => source_val == target_val,
                _ => false,
            }
        }

        (
            Type::Vector {
                element_type: source_elem,
            },
            Type::Vector {
                element_type: target_elem,
            },
        ) => self.is_assignable(source_elem, target_elem),

        // Identical types
        _ => source == target,
    }
    }

    /// Checks if a type is an integer type.
    const fn is_integer_type(ty: &Type) -> bool {
        matches!(ty, Type::I8 | Type::I16 | Type::I32 | Type::I64 | Type::U8 | Type::U16 | Type::U32 | Type::U64)
    }

    /// Checks if two types are compatible (either can be assigned to the other).
    fn are_compatible(&self, t1: &Type, t2: &Type) -> bool {
        self.is_assignable(t1, t2) || self.is_assignable(t2, t1)
    }

    /// Checks if a type is numeric (integer or floating point).
    const fn is_numeric(ty: &Type) -> bool {
        Self::is_integer_type(ty) || matches!(ty, Type::F32 | Type::F64)
    }

    /// Returns whether a return appears in a statement, requiring both branches
    /// of a conditional to contain returns.
    #[inline]
    #[allow(clippy::only_used_in_recursion, clippy::self_only_used_in_recursion)]
    fn function_has_return(&self, body: &Stmt) -> bool {
        match body {
            Stmt::Return { .. } => true,

            Stmt::Block { statements, .. } => statements.iter().any(|stmt| self.function_has_return(stmt)),

            Stmt::While { body, .. } | Stmt::For { body, .. } => self.function_has_return(body),

            Stmt::If { then_branch, else_branch, .. } => {
                let then_has_return = self.function_has_return(then_branch);

                let else_has_return = match else_branch {
                    ElseBranch::None => false,
                    ElseBranch::Block(stmt) | ElseBranch::ElseIf(stmt) => self.function_has_return(stmt),
                };

                then_has_return && else_has_return
            }

            _ => false,
        }
    }
}

impl Default for TypeChecker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::syntax::ast::unary_op_side::UnaryOpSide;

    fn variable(name: &str, span: SourceSpan) -> Expr {
        Expr::Variable { name: name.into(), span }
    }

    fn number(span: SourceSpan) -> Expr {
        Expr::new_number_literal(Number::Integer(1), span)
    }

    fn immutable_declarations(span: &SourceSpan) -> Vec<Stmt> {
        let array_type =
            TypeSyntax::Array { element_type: Box::new(TypeSyntax::I64), size: Box::new(number(span.clone())) };

        vec![
            Stmt::VarDeclaration {
                bindings: vec![VarBinding {
                    name: "value".into(),
                    initializer: Some(number(span.clone())),
                    span: span.clone(),
                }],
                type_annotation: TypeSyntax::I64,
                is_mutable: false,
                span: span.clone(),
            },
            Stmt::VarDeclaration {
                bindings: vec![VarBinding { name: "items".into(), initializer: None, span: span.clone() }],
                type_annotation: array_type,
                is_mutable: false,
                span: span.clone(),
            },
        ]
    }

    fn unary(op: UnaryOp, side: UnaryOpSide, expr: Expr, span: SourceSpan) -> Stmt {
        Stmt::Expression { expr: Box::new(Expr::Unary { op, side, expr: Box::new(expr), span }) }
    }

    #[test]
    fn resolves_nested_type_syntax_into_semantic_types() {
        let span = SourceSpan::default();
        let size = number(span);
        let syntax = TypeSyntax::Array {
            element_type: Box::new(TypeSyntax::Vector {
                element_type: Box::new(TypeSyntax::Custom { name: Arc::from("Record") }),
            }),
            size: Box::new(size.clone()),
        };

        let resolved = TypeChecker::new().resolve_type_syntax(&syntax);

        assert_eq!(
            resolved,
            Type::Array {
                element_type: Box::new(Type::Vector {
                    element_type: Box::new(Type::Custom { name: Arc::from("Record") }),
                }),
                size: Box::new(size),
            }
        );
    }

    #[test]
    fn function_return_inside_while_body_counts_as_return() {
        let span = SourceSpan::default();
        let statements = [Stmt::Function {
            name: "while_return".into(),
            parameters: vec![],
            return_type: TypeSyntax::I64,
            body: Box::new(Stmt::While {
                condition: Box::new(Expr::new_bool_literal(true, span.clone())),
                body: Box::new(Stmt::Return { value: Some(number(span.clone())), span: span.clone() }),
                span: span.clone(),
            }),
            span,
        }];

        let errors = TypeChecker::new().check(&statements);
        assert!(
            !errors.iter().any(|error| error.error_code() == Some(&ErrorCode::E2003)),
            "unexpected missing-return error: {errors:#?}"
        );
    }

    #[test]
    fn function_return_inside_for_body_counts_as_return() {
        let span = SourceSpan::default();
        let statements = [Stmt::Function {
            name: "for_return".into(),
            parameters: vec![],
            return_type: TypeSyntax::I64,
            body: Box::new(Stmt::For {
                initializer: None,
                condition: Some(Expr::new_bool_literal(true, span.clone())),
                increment: None,
                body: Box::new(Stmt::Return { value: Some(number(span.clone())), span: span.clone() }),
                span: span.clone(),
            }),
            span,
        }];

        let errors = TypeChecker::new().check(&statements);
        assert!(
            !errors.iter().any(|error| error.error_code() == Some(&ErrorCode::E2003)),
            "unexpected missing-return error: {errors:#?}"
        );
    }

    #[test]
    fn immutable_increment_and_decrement_reject_prefix_and_postfix_targets() {
        let span = SourceSpan::default();
        let array_access = || Expr::ArrayAccess {
            array: Box::new(variable("items", span.clone())),
            index: Box::new(number(span.clone())),
            span: span.clone(),
        };

        let cases = [
            (UnaryOp::Increment, UnaryOpSide::Prefix, variable("value", span.clone())),
            (UnaryOp::Increment, UnaryOpSide::Postfix, variable("value", span.clone())),
            (UnaryOp::Decrement, UnaryOpSide::Prefix, variable("value", span.clone())),
            (UnaryOp::Decrement, UnaryOpSide::Postfix, variable("value", span.clone())),
            (UnaryOp::Increment, UnaryOpSide::Prefix, array_access()),
            (UnaryOp::Increment, UnaryOpSide::Postfix, array_access()),
            (
                UnaryOp::Decrement,
                UnaryOpSide::Prefix,
                Expr::Grouping { expr: Box::new(array_access()), span: span.clone() },
            ),
            (
                UnaryOp::Decrement,
                UnaryOpSide::Postfix,
                Expr::Grouping { expr: Box::new(array_access()), span: span.clone() },
            ),
        ];

        for (op, side, target) in cases {
            let mut statements = immutable_declarations(&span);
            statements.push(unary(op, side, target, span.clone()));

            let errors = TypeChecker::new().check(&statements);

            assert_eq!(
                errors.iter().filter_map(CompileError::error_code).filter(|code| **code == ErrorCode::E2024).count(),
                1,
                "expected one E2024 for {op:?} {side:?}"
            );
            assert!(
                !errors.iter().any(|error| error.error_code() == Some(&ErrorCode::E2018)),
                "immutable mutation must be rejected with E2024 before numeric validation"
            );
        }
    }

    #[test]
    fn compound_operators_accept_mutable_targets() {
        let span = SourceSpan::default();
        let operators = [
            AssignmentOp::AddAssign,
            AssignmentOp::SubtractAssign,
            AssignmentOp::MultiplyAssign,
            AssignmentOp::DivideAssign,
            AssignmentOp::ModuloAssign,
            AssignmentOp::BitwiseAndAssign,
            AssignmentOp::BitwiseOrAssign,
            AssignmentOp::BitwiseXorAssign,
            AssignmentOp::ShiftLeftAssign,
            AssignmentOp::ShiftRightAssign,
        ];

        for op in operators {
            let statements = [
                Stmt::VarDeclaration {
                    bindings: vec![VarBinding {
                        name: "value".into(),
                        initializer: Some(number(span.clone())),
                        span: span.clone(),
                    }],
                    type_annotation: TypeSyntax::I64,
                    is_mutable: true,
                    span: span.clone(),
                },
                Stmt::Expression {
                    expr: Box::new(Expr::Assign {
                        target: Box::new(variable("value", span.clone())),
                        op,
                        value: Box::new(number(span.clone())),
                        span: span.clone(),
                    }),
                },
            ];

            let errors = TypeChecker::new().check(&statements);
            assert!(errors.is_empty(), "unexpected errors for {op:?}: {errors:#?}");
        }
    }

    #[test]
    fn compound_operators_reject_immutable_targets_with_e2024() {
        let span = SourceSpan::default();
        let operators = [
            AssignmentOp::AddAssign,
            AssignmentOp::SubtractAssign,
            AssignmentOp::MultiplyAssign,
            AssignmentOp::DivideAssign,
            AssignmentOp::ModuloAssign,
            AssignmentOp::BitwiseAndAssign,
            AssignmentOp::BitwiseOrAssign,
            AssignmentOp::BitwiseXorAssign,
            AssignmentOp::ShiftLeftAssign,
            AssignmentOp::ShiftRightAssign,
        ];

        for op in operators {
            let statements = [
                Stmt::VarDeclaration {
                    bindings: vec![VarBinding {
                        name: "value".into(),
                        initializer: Some(number(span.clone())),
                        span: span.clone(),
                    }],
                    type_annotation: TypeSyntax::I64,
                    is_mutable: false,
                    span: span.clone(),
                },
                Stmt::Expression {
                    expr: Box::new(Expr::Assign {
                        target: Box::new(variable("value", span.clone())),
                        op,
                        value: Box::new(number(span.clone())),
                        span: span.clone(),
                    }),
                },
            ];

            let errors = TypeChecker::new().check(&statements);
            assert_eq!(
                errors.iter().filter_map(CompileError::error_code).filter(|code| **code == ErrorCode::E2024).count(),
                1,
                "expected one E2024 for {op:?}: {errors:#?}"
            );
        }
    }

    #[test]
    fn compound_arithmetic_and_bitwise_operations_promote_numeric_operands() {
        let span = SourceSpan::default();
        let declarations = [Stmt::VarDeclaration {
            bindings: vec![VarBinding {
                name: "value".into(),
                initializer: Some(Expr::new_number_literal(Number::I32(1), span.clone())),
                span: span.clone(),
            }],
            type_annotation: TypeSyntax::I32,
            is_mutable: true,
            span: span.clone(),
        }];

        let mut checker = TypeChecker::new();
        checker.visit_statements(&declarations);

        let arithmetic = checker.visit_assign(
            &variable("value", span.clone()),
            AssignmentOp::AddAssign,
            &Expr::new_number_literal(Number::I8(1), span.clone()),
            &span,
        );
        assert_eq!(arithmetic, Some(Type::I32));

        let bitwise = checker.visit_assign(
            &variable("value", span.clone()),
            AssignmentOp::BitwiseAndAssign,
            &Expr::new_number_literal(Number::I8(1), span.clone()),
            &span,
        );
        assert_eq!(bitwise, Some(Type::I32));
        assert!(checker.errors.is_empty(), "unexpected compound operation errors: {:#?}", checker.errors);
    }

    #[test]
    fn mutable_non_numeric_increment_still_uses_e2018() {
        let span = SourceSpan::default();
        let statements = [
            Stmt::VarDeclaration {
                bindings: vec![VarBinding {
                    name: "flag".into(),
                    initializer: Some(Expr::new_bool_literal(true, span.clone())),
                    span: span.clone(),
                }],
                type_annotation: TypeSyntax::Bool,
                is_mutable: true,
                span: span.clone(),
            },
            unary(UnaryOp::Increment, UnaryOpSide::Prefix, variable("flag", span.clone()), span),
        ];

        let errors = TypeChecker::new().check(&statements);

        assert!(errors.iter().any(|error| error.error_code() == Some(&ErrorCode::E2018)));
        assert!(!errors.iter().any(|error| error.error_code() == Some(&ErrorCode::E2024)));
    }

    #[test]
    fn analyze_consumes_all_cached_typed_nodes() {
        let source = "\
            fun identity(value: i32): i32 { return value }\n\
            main {\n\
              var items: i32[2] = {1i32, 2i32}\n\
              var idx: i32 = 0i32\n\
              {\n\
                { items[idx] = identity((idx + 1i32) as i32) }\n\
                ((items[idx]))++\n\
                items[idx] += 1i32\n\
              }\n\
              if (idx == 0i32) { idx++ } else if (idx == 1i32) { idx-- } else { idx = 0i32 }\n\
              while (idx < 2i32) { idx++ }\n\
              for (var i: i32 = 0i32; i < 2i32; i++) { items[i] = i }\n\
            }";
        let mut lexer = crate::lex::lexer::Lexer::new("consume_cache_test", source);
        let (tokens, lex_errors) = crate::lex::lexer::lexer_tokenize_with_errors(&mut lexer);
        assert!(lex_errors.is_empty(), "unexpected lexer errors: {lex_errors:#?}");
        let parsed = crate::syntax::parser::JsavParser::new(&tokens).parse_with_recovery();
        assert!(parsed.diagnostics.is_empty(), "unexpected parser errors: {:#?}", parsed.diagnostics);
        assert!(!parsed.recovered, "unexpected parser recovery");
        let mut checker = TypeChecker::new();

        let outcome = checker.analyze(&parsed);

        assert!(matches!(outcome, TypeCheckOutcome::Success(_)), "expected success, got: {outcome:#?}");
        assert!(
            checker.typed_statement_nodes.is_empty(),
            "expected all cached statement nodes to be consumed, found {}",
            checker.typed_statement_nodes.len()
        );
        assert!(
            checker.typed_expression_nodes.is_empty(),
            "expected all cached expression nodes to be consumed, found {}",
            checker.typed_expression_nodes.len()
        );
    }
}
