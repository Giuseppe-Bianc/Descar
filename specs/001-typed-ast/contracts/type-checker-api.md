# Type Checker and Parser API Contract

## Parser Compatibility

The existing JsavParser::parse() method continues to return the same CompilationUnit and parser diagnostics. Its grammar, accepted and rejected inputs, AST structure, diagnostics, and recovery behavior remain unchanged.

Add an API that returns a ParserResult with:

- The recovered CompilationUnit.
- Parser diagnostics.
- Recovery metadata that indicates whether parser recovery nodes were synthesized or retained.

Do not infer recovery by testing whether an expression is nullptr. The same AST variant represents a valid nullptr literal. Existing callers can continue using parse(); the compiler frontend uses the result-with-metadata API.

## Type Checker Entry Points

Keep TypeChecker::check(&[Stmt]) -> Vec<CompileError> as a compatibility interface where practical. It and the typed entry point must use the same semantic analysis implementation and existing rules.

Add a typed entry point conceptually equivalent to:

    TypeChecker::analyze(&ParserResult) -> TypeCheckOutcome

TypeCheckOutcome has two public states:

- Success(TypedCompilationUnit)
- Failure { diagnostics }

The failure diagnostics are semantic diagnostics produced by the Type Checker. Parser diagnostics stay in ParserResult so the frontend can combine parser and semantic diagnostics without reporting parser diagnostics twice.

## Success and Failure Rules

Return Success only when parser diagnostics are empty, recovery metadata reports no recovered nodes, and semantic analysis has no errors.

When parser diagnostics or recovery metadata indicate invalid syntax, continue type checking the recovered syntax to collect supported semantic diagnostics. Return Failure and never expose the candidate Typed AST.

When semantic errors occur, continue supported analysis, collect diagnostics, discard the candidate result, and return Failure.

If recovery metadata indicates recovery but parser diagnostics are empty, treat the unit as invalid and include a source-located diagnostic for the inconsistent parser result. Do not use the nullptr literal as the recovery test.

## Identity and Mapping

References in a successful unit identify declarations by BindingId, not by name. Binding IDs and SyntaxNodeIds are deterministic for the same input. Each typed node maps to a syntax node and reuses SourceSpan. Synthetic conversion facts map to their source expression and inherit its span.

The API does not expose syntax AST objects or temporary symbol and scope tables in a successful TypedCompilationUnit.

## CLI Integration

The frontend keeps lexical errors as an early failure. It passes parser output and status to typed semantic analysis even when the parser produced diagnostics, combines parser and semantic diagnostics without duplicates, and returns a TypedCompilationUnit only after complete success. Backend lowering remains outside this feature.
