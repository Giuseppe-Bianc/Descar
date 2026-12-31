use descar_core::{
    lex::lexer::{Lexer, lexer_tokenize_with_errors},
    semantic::{
        type_checker::{TypeCheckOutcome, TypeChecker},
        typed_ast::{
            bindings::BindingKind,
            expressions::{ConversionKind, TypedExpr, TypedExprKind, TypedOperator, ValueCategory},
            ids::BindingId,
            statements::TypedStmt,
            types::{ResolvedType, TypeOrigin, TypedArraySize},
        },
    },
    syntax::parser::JsavParser,
};

fn parse(input: &str) -> descar_core::syntax::parser::ParserResult {
    let mut lexer = Lexer::new("typed_ast_test", input);
    let (tokens, errors) = lexer_tokenize_with_errors(&mut lexer);
    assert!(errors.is_empty(), "unexpected lexer errors: {errors:#?}");
    JsavParser::new(&tokens).parse_with_recovery()
}

#[test]
fn valid_program_produces_an_independent_traversable_typed_tree() {
    let parsed = parse(
        "var global: i64 = 1\n\
         fun add(left: i64, right: i64): i64 { return left + right }\n\
         main { var local: i64 = add(global, 2) }",
    );
    let syntax_before = parsed.unit.clone();

    let outcome = TypeChecker::new().analyze(&parsed);
    let TypeCheckOutcome::Success(typed) = outcome else {
        panic!("expected a typed unit, got {outcome:#?}");
    };

    assert_eq!(parsed.unit, syntax_before, "analysis must not modify the syntax AST");
    assert!(matches!(
        typed.declarations.as_slice(),
        [
            TypedStmt::VariableDeclaration { .. },
            TypedStmt::Function { name, .. },
            TypedStmt::MainFunction { .. }
        ] if name.as_ref() == "add"
    ));

    let TypedStmt::MainFunction { body, .. } = &typed.declarations[2] else {
        panic!("expected typed main declaration");
    };
    let TypedStmt::Block { statements, .. } = body.as_ref() else {
        panic!("expected typed main block");
    };
    let TypedStmt::VariableDeclaration { bindings, .. } = &statements[0] else {
        panic!("expected local variable declaration");
    };
    let Some(initializer) = &bindings[0].initializer else {
        panic!("expected an initializer");
    };
    assert!(matches!(initializer.kind, TypedExprKind::Call { .. }));
}

#[test]
fn recursive_call_uses_the_function_binding_and_signature_during_analysis() {
    let parsed = parse(
        "fun countdown(value: i32): i32 {\n\
           if (value == 0i32) { return 0i32 } else { return countdown(value - 1i32) }\n\
         }",
    );
    let TypeCheckOutcome::Success(typed) = TypeChecker::new().analyze(&parsed) else {
        panic!("expected a typed recursive function");
    };

    let TypedStmt::Function { binding_id, signature, body, .. } = &typed.declarations[0] else {
        panic!("expected a function declaration");
    };
    let TypedStmt::Block { statements, .. } = body.as_ref() else {
        panic!("expected a function body");
    };
    let TypedStmt::If { else_branch, .. } = &statements[0] else {
        panic!("expected an if statement");
    };
    let descar_core::semantic::typed_ast::statements::TypedElseBranch::Block(return_block) = else_branch else {
        panic!("expected an else block");
    };
    let TypedStmt::Block { statements, .. } = return_block.as_ref() else {
        panic!("expected an else body");
    };
    let TypedStmt::Return { value: Some(value), .. } = &statements[0] else {
        panic!("expected a recursive return call");
    };
    let TypedExprKind::Call { callee, .. } = &value.kind else {
        panic!("expected a recursive call");
    };

    assert_eq!(callee.binding_id, *binding_id);
    assert_eq!(callee.signature.as_deref(), Some(signature.as_ref()));
}

#[test]
fn built_in_and_opaque_types_have_stable_declaration_identities() {
    let parsed = parse("var primitive: i32 = 1i32\nvar opaque: Record = nullptr as Record");
    let outcome = TypeChecker::new().analyze(&parsed);
    let TypeCheckOutcome::Success(typed) = outcome else {
        panic!("expected a typed unit with built-in and opaque types: {outcome:#?}");
    };

    let primitive_declaration = typed
        .bindings
        .iter()
        .find(|binding| binding.id == BindingId::BUILTIN_I32)
        .expect("the built-in i32 declaration must be available");
    assert_eq!(primitive_declaration.kind, BindingKind::BuiltInType);
    assert_eq!(primitive_declaration.name.as_ref(), "i32");
    assert_eq!(primitive_declaration.ty, Some(ResolvedType::I32));
    assert_eq!(ResolvedType::I32.binding_id(), Some(BindingId::BUILTIN_I32));

    let TypedStmt::VariableDeclaration { bindings, .. } = &typed.declarations[1] else {
        panic!("expected an opaque type declaration");
    };
    let opaque_type = &bindings[0].resolved_type;
    let opaque_id = opaque_type.binding_id().expect("opaque type uses must keep their identity");
    let opaque_declaration = typed
        .bindings
        .iter()
        .find(|binding| binding.id == opaque_id)
        .expect("the opaque type declaration must be available");
    assert_eq!(opaque_declaration.kind, BindingKind::OpaqueType);
    assert_eq!(opaque_declaration.ty.as_ref(), Some(opaque_type));
}

#[test]
fn declarations_and_expressions_expose_resolved_types_and_value_categories() {
    let parsed = parse("var global: i64 = 1\nfun read(value: i64): i64 { return value + 1 }");
    let TypeCheckOutcome::Success(typed) = TypeChecker::new().analyze(&parsed) else {
        panic!("expected a typed unit");
    };

    let TypedStmt::VariableDeclaration { bindings, .. } = &typed.declarations[0] else {
        panic!("expected variable declaration");
    };
    assert_eq!(bindings[0].written_type, Some(ResolvedType::I64));
    assert_eq!(bindings[0].inferred_type, Some(ResolvedType::I64));
    assert_eq!(bindings[0].resolved_type, ResolvedType::I64);
    assert_eq!(bindings[0].type_origin, TypeOrigin::ExplicitAnnotation);

    let TypedStmt::Function { body, .. } = &typed.declarations[1] else {
        panic!("expected function declaration");
    };
    let TypedStmt::Block { statements, .. } = body.as_ref() else {
        panic!("expected function body");
    };
    let TypedStmt::Return { value: Some(value), .. } = &statements[0] else {
        panic!("expected return value");
    };
    assert_eq!(value.ty, ResolvedType::I64);
    assert_eq!(value.category, ValueCategory::RValue);
    let TypedExprKind::Binary { left, .. } = &value.kind else {
        panic!("expected binary expression");
    };
    assert_eq!(left.category, ValueCategory::LValue);
}

#[test]
#[allow(clippy::too_many_lines)]
fn typed_facts_preserve_bindings_operations_calls_and_collection_types() {
    let parsed = parse(
        "fun accept(first: i64, second: f64): i64 { return first }\n\
         main {\n\
           var value: i64 = 1\n\
           { var value: i64 = 2\n value + 1i32 }\n\
           var converted: i64 = 1i32 as i64\n\
           var items: i32[2] = {1i32, 2i32}\n\
           var dynamic: vector<i32> = nullptr\n\
           var result: i64 = accept(1i32, 2f)\n\
           items[0i32]\n\
           items[0i32] += 1i32\
         }",
    );
    let TypeCheckOutcome::Success(typed) = TypeChecker::new().analyze(&parsed) else {
        panic!("expected a typed unit");
    };

    let TypedStmt::MainFunction { body, .. } = &typed.declarations[1] else {
        panic!("expected main declaration");
    };
    let TypedStmt::Block { statements, .. } = body.as_ref() else {
        panic!("expected main block");
    };
    let TypedStmt::VariableDeclaration { bindings: outer, .. } = &statements[0] else {
        panic!("expected outer variable");
    };
    let TypedStmt::Block { statements: nested, .. } = &statements[1] else {
        panic!("expected nested block");
    };
    let TypedStmt::VariableDeclaration { bindings: inner, .. } = &nested[0] else {
        panic!("expected shadowing variable");
    };
    assert_ne!(outer[0].binding_id, inner[0].binding_id);
    let TypedStmt::Expression { expr: promoted, .. } = &nested[1] else {
        panic!("expected promoted expression");
    };
    let TypedExprKind::Binary { right, operation: Some(operation), .. } = &promoted.kind else {
        panic!("expected resolved binary operation");
    };
    assert_eq!(operation.effective_left_type, ResolvedType::I64);
    assert_eq!(operation.effective_right_type, Some(ResolvedType::I64));
    assert_eq!(operation.conversions.len(), 1);
    assert!(operation.conversions[0].synthetic);
    assert_eq!(operation.conversions[0].syntax_node_id, right.metadata.syntax_node_id);
    assert_eq!(operation.conversions[0].span, right.metadata.span);

    let TypedStmt::VariableDeclaration { bindings: converted, .. } = &statements[2] else {
        panic!("expected cast declaration");
    };
    let TypedExprKind::Cast { conversion: Some(conversion), .. } = &converted[0].initializer.as_ref().unwrap().kind
    else {
        panic!("expected cast conversion fact");
    };
    assert!(!conversion.synthetic);
    assert_eq!(conversion.source_type, ResolvedType::I32);
    assert_eq!(conversion.destination_type, ResolvedType::I64);

    let TypedStmt::VariableDeclaration { bindings: items, .. } = &statements[3] else {
        panic!("expected array declaration");
    };
    assert!(matches!(
        items[0].resolved_type,
        ResolvedType::Array { ref element_type, size: TypedArraySize::Known(2) }
            if element_type.as_ref() == &ResolvedType::I32
    ));
    let TypedStmt::VariableDeclaration { bindings: dynamic, .. } = &statements[4] else {
        panic!("expected vector declaration");
    };
    assert_eq!(dynamic[0].resolved_type, ResolvedType::Vector { element_type: Box::new(ResolvedType::I32) });
    assert_eq!(
        dynamic[0].initializer_conversion.as_ref().map(|conversion| conversion.kind),
        Some(ConversionKind::NullToVector)
    );
    let initializer = dynamic[0].initializer.as_ref().unwrap();
    let conversion = dynamic[0].initializer_conversion.as_ref().unwrap();
    assert_eq!(conversion.syntax_node_id, initializer.metadata.syntax_node_id);
    assert_eq!(conversion.span, initializer.metadata.span);

    let TypedStmt::VariableDeclaration { bindings: result, .. } = &statements[5] else {
        panic!("expected call declaration");
    };
    let TypedExprKind::Call { callee, arguments } = &result[0].initializer.as_ref().unwrap().kind else {
        panic!("expected function call");
    };
    assert_eq!(arguments.len(), 2);
    assert_eq!(arguments[0].expected_type, ResolvedType::I64);
    assert_eq!(arguments[0].actual_type, ResolvedType::I32);
    assert!(arguments[0].conversion.is_some());
    assert_eq!(arguments[1].expected_type, ResolvedType::F64);
    assert_eq!(arguments[1].actual_type, ResolvedType::F32);
    assert!(arguments[1].conversion.is_some());
    assert_eq!(callee.signature.as_ref().unwrap().parameters.len(), 2);

    let TypedStmt::Expression { expr: access, .. } = &statements[6] else {
        panic!("expected array access");
    };
    assert_eq!(access.ty, ResolvedType::I32);
    assert_eq!(access.category, ValueCategory::LValue);
    let TypedExprKind::ArrayAccess { element_type, .. } = &access.kind else {
        panic!("expected array access node");
    };
    assert_eq!(element_type.as_ref(), &ResolvedType::I32);

    let TypedStmt::Expression { expr: compound, .. } = &statements[7] else {
        panic!("expected compound assignment");
    };
    let TypedExprKind::Assignment { operation: Some(operation), .. } = &compound.kind else {
        panic!("expected compound assignment facts");
    };
    assert_eq!(operation.operator, TypedOperator::Binary(descar_core::syntax::ast::binary_op::BinaryOp::Add));
}

#[test]
fn semantic_errors_accumulate_without_publishing_a_typed_unit() {
    let parsed = parse("main { break\nmissing\nvar value: i32 = \"wrong\" }");
    let outcome = TypeChecker::new().analyze(&parsed);
    let TypeCheckOutcome::Failure { diagnostics } = outcome else {
        panic!("invalid source must not publish a typed unit");
    };

    assert!(diagnostics.len() >= 3, "expected multiple semantic diagnostics: {diagnostics:#?}");
}

#[test]
fn recovered_syntax_and_inconsistent_recovery_metadata_fail_without_a_typed_unit() {
    let mut recovered = parse("main { var value: i64 = 1");
    assert!(recovered.recovered);
    assert_ne!(recovered.recovery_spans.len(), 0);
    assert!(matches!(TypeChecker::new().analyze(&recovered), TypeCheckOutcome::Failure { .. }));

    recovered.diagnostics.clear();
    recovered.recovered = false;
    let TypeCheckOutcome::Failure { diagnostics } = TypeChecker::new().analyze(&recovered) else {
        panic!("recovery nodes with cleared status must not publish a typed unit");
    };
    assert!(diagnostics.iter().any(|diagnostic| {
        diagnostic.to_string().to_lowercase().contains("inconsistent parser recovery metadata")
            && diagnostic.span().is_some()
    }));
}

fn collect_expr_ids(expression: &TypedExpr, ids: &mut Vec<u32>) {
    ids.push(expression.metadata.syntax_node_id.get());
    match &expression.kind {
        TypedExprKind::Literal { .. } | TypedExprKind::VariableReference { .. } => {}
        TypedExprKind::Grouping { expr } | TypedExprKind::Cast { expr, .. } => collect_expr_ids(expr, ids),
        TypedExprKind::ArrayLiteral { elements } => {
            for element in elements {
                collect_expr_ids(element, ids);
            }
        }
        TypedExprKind::Unary { operand, .. } => collect_expr_ids(operand, ids),
        TypedExprKind::Binary { left, right, .. } => {
            collect_expr_ids(left, ids);
            collect_expr_ids(right, ids);
        }
        TypedExprKind::Assignment { target, value, .. } => {
            collect_expr_ids(target, ids);
            collect_expr_ids(value, ids);
        }
        TypedExprKind::Call { arguments, .. } => {
            for argument in arguments {
                collect_expr_ids(&argument.value, ids);
            }
        }
        TypedExprKind::ArrayAccess { array, index, .. } => {
            collect_expr_ids(array, ids);
            collect_expr_ids(index, ids);
        }
    }
}

fn collect_stmt_ids(statement: &TypedStmt, ids: &mut Vec<u32>) {
    match statement {
        TypedStmt::Expression { expr, metadata } => {
            ids.push(metadata.syntax_node_id.get());
            collect_expr_ids(expr, ids);
        }
        TypedStmt::VariableDeclaration { bindings, metadata, .. } => {
            ids.push(metadata.syntax_node_id.get());
            for binding in bindings {
                ids.push(binding.metadata.syntax_node_id.get());
                if let Some(initializer) = &binding.initializer {
                    collect_expr_ids(initializer, ids);
                }
            }
        }
        TypedStmt::Function { parameters, body, metadata, .. } => {
            ids.push(metadata.syntax_node_id.get());
            ids.extend(parameters.iter().map(|parameter| parameter.metadata.syntax_node_id.get()));
            collect_stmt_ids(body, ids);
        }
        TypedStmt::MainFunction { body, metadata, .. } => {
            ids.push(metadata.syntax_node_id.get());
            collect_stmt_ids(body, ids);
        }
        TypedStmt::If { condition, then_branch, else_branch, metadata } => {
            ids.push(metadata.syntax_node_id.get());
            collect_expr_ids(condition, ids);
            collect_stmt_ids(then_branch, ids);
            match else_branch {
                descar_core::semantic::typed_ast::statements::TypedElseBranch::None => {}
                descar_core::semantic::typed_ast::statements::TypedElseBranch::Block(stmt)
                | descar_core::semantic::typed_ast::statements::TypedElseBranch::ElseIf(stmt) => {
                    collect_stmt_ids(stmt, ids);
                }
            }
        }
        TypedStmt::While { condition, body, metadata } => {
            ids.push(metadata.syntax_node_id.get());
            collect_expr_ids(condition, ids);
            collect_stmt_ids(body, ids);
        }
        TypedStmt::For { initializer, condition, increment, body, metadata } => {
            ids.push(metadata.syntax_node_id.get());
            if let Some(initializer) = initializer {
                collect_stmt_ids(initializer, ids);
            }
            if let Some(condition) = condition {
                collect_expr_ids(condition, ids);
            }
            if let Some(increment) = increment {
                collect_expr_ids(increment, ids);
            }
            collect_stmt_ids(body, ids);
        }
        TypedStmt::Block { statements, metadata } => {
            ids.push(metadata.syntax_node_id.get());
            for statement in statements {
                collect_stmt_ids(statement, ids);
            }
        }
        TypedStmt::Return { value, metadata, .. } => {
            ids.push(metadata.syntax_node_id.get());
            if let Some(value) = value {
                collect_expr_ids(value, ids);
            }
        }
        TypedStmt::Break { metadata } | TypedStmt::Continue { metadata } => ids.push(metadata.syntax_node_id.get()),
    }
}

#[test]
fn syntax_node_ids_are_unique_and_deterministic_with_source_spans() {
    let parsed = parse("var global: i64 = 1\nfun read(value: i64): i64 { return value + 1 }");
    let TypeCheckOutcome::Success(first) = TypeChecker::new().analyze(&parsed) else {
        panic!("expected a typed unit");
    };
    let TypeCheckOutcome::Success(second) = TypeChecker::new().analyze(&parsed) else {
        panic!("expected a second typed unit");
    };

    assert_eq!(first, second);
    assert_eq!(first.metadata.span, parsed.unit.span);
    let mut ids = vec![first.metadata.syntax_node_id.get()];
    for declaration in &first.declarations {
        collect_stmt_ids(declaration, &mut ids);
    }
    let unique: std::collections::BTreeSet<_> = ids.iter().copied().collect();
    assert_eq!(ids.len(), unique.len(), "syntax node IDs must identify distinct typed nodes");
}

#[test]
fn reusing_type_checker_for_analyze_resets_symbol_table() {
    let mut checker = TypeChecker::new();
    let first = parse(
        "var prior_global: i64 = 1\n\
         fun prior_fn(): i64 { return prior_global }",
    );
    let second = parse("main { var value: i64 = prior_fn() + prior_global }");

    assert!(matches!(checker.analyze(&first), TypeCheckOutcome::Success(_)));

    let TypeCheckOutcome::Failure { diagnostics } = checker.analyze(&second) else {
        panic!("declarations from a prior analyzed unit must not leak into the next");
    };
    assert!(
        diagnostics.iter().any(|diagnostic| diagnostic.to_string().contains("E2027")),
        "expected undefined function diagnostic, got: {diagnostics:#?}"
    );
    assert!(
        diagnostics.iter().any(|diagnostic| diagnostic.to_string().contains("E2023")),
        "expected undefined variable diagnostic, got: {diagnostics:#?}"
    );
}

#[test]
fn unresolved_array_extent_reuses_syntax_node_id_across_materialization() {
    let parsed = parse(
        "main {\n\
           var arr: i32[n] = nullptr\n\
           arr\n\
           nullptr as i32[m]\n\
         }",
    );
    let outcome = TypeChecker::new().analyze(&parsed);
    let TypeCheckOutcome::Success(typed) = outcome else {
        panic!("expected a typed unit, got: {outcome:#?}");
    };

    let TypedStmt::MainFunction { body, .. } = &typed.declarations[0] else {
        panic!("expected main declaration");
    };
    let TypedStmt::Block { statements, .. } = body.as_ref() else {
        panic!("expected main block");
    };

    let TypedStmt::VariableDeclaration { bindings, .. } = &statements[0] else {
        panic!("expected array variable declaration");
    };
    let TypedStmt::Expression { expr: var_ref, .. } = &statements[1] else {
        panic!("expected variable reference expression");
    };
    assert_eq!(
        var_ref.ty, bindings[0].resolved_type,
        "variable reference type must reuse the declaration's unresolved array extent identity"
    );

    let TypedStmt::Expression { expr: cast_expr, .. } = &statements[2] else {
        panic!("expected cast expression");
    };
    let TypedExprKind::Cast { target_type, .. } = &cast_expr.kind else {
        panic!("expected cast node");
    };
    assert_eq!(
        cast_expr.ty,
        *target_type.as_ref(),
        "cast expression type must reuse the cast target's unresolved array extent identity"
    );

    let (
        ResolvedType::Array { size: TypedArraySize::SourceExpression { syntax_node_id: arr_id, .. }, .. },
        ResolvedType::Array { size: TypedArraySize::SourceExpression { syntax_node_id: cast_id, .. }, .. },
    ) = (&bindings[0].resolved_type, target_type.as_ref())
    else {
        panic!("expected unresolved source-expression array extents");
    };
    assert_ne!(arr_id, cast_id, "distinct unresolved array extents must have distinct syntax node IDs");
}
