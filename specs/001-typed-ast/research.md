# Research: Independent Typed AST

## Resolved Questions

There are no unresolved technical-context questions. The implementation choices below come from the feature specification, the accepted clarification on binding visibility, and inspection of the current workspace.

## Decisions

### Keep the Typed AST in descar-core semantic analysis

**Decision**: Add a typed_ast module below the existing semantic module and keep parser, type checker, typed data, and CLI responsibilities separate.

**Rationale**: The project already places type checking and symbol resolution in descar-core. This keeps the semantic result next to the phase that validates it while leaving syntax parsing and CLI composition in their current layers.

**Alternatives considered**: A new crate or service would add dependency and deployment boundaries without an independent runtime need. Adding type fields to syntax AST nodes would violate the required separation.

### Build nodes during the existing semantic traversal

**Decision**: Refactor the current Type Checker so analysis returns both validation facts and candidate typed-node data. Publish a Typed AST only after parsing and semantic analysis succeed.

**Rationale**: The current checker owns the compatibility and promotion rules. Reusing the same traversal keeps those rules authoritative and avoids a second pass that could disagree with validation.

**Alternatives considered**: A second Typed AST construction pass or duplicate rules in a builder would repeat semantic decisions. Publishing a partial tree on failure is prohibited by the specification.

### Model resolved types independently

**Decision**: Define a public ResolvedType that does not contain syntax AST expressions. Represent array size with an independent typed size value and source metadata.

**Rationale**: The current syntax and semantic array types both retain a syntax Expr for the size. Reusing either type would retain syntax data in the public Typed AST.

**Alternatives considered**: Reusing the current Type representation would break AST independence. Evaluating new forms of array-size expressions would change existing semantics and is out of scope.

### Add parser recovery metadata without changing parser behavior

**Decision**: Add a parser result API containing the existing CompilationUnit, diagnostics, and explicit recovery metadata. Keep JsavParser::parse() returning its current tuple for compatibility.

**Rationale**: The parser currently exposes no recovery flag. Expr::null_expr is used both for a valid nullptr literal and as a parser recovery placeholder, so the type checker cannot infer recovery from the AST value alone. An additive metadata API lets the frontend distinguish those cases without changing syntax AST shape or parse outcomes.

**Alternatives considered**: Testing for nullptr would reject valid programs and miss the distinction. Changing syntax AST variants or changing the existing parse() result would break the stated parser and API compatibility constraints.

### Preserve source-order binding semantics

**Decision**: Assign stable identities to bindings that the existing checker resolves. Store the declaration facts needed by later phases, regardless of record storage order, but do not predeclare later functions or introduce forward visibility.

**Rationale**: TypeChecker currently registers a function before checking its own body, so self-recursion is supported. It walks declarations in source order and does not pre-register later functions, so a call to a later sibling function is currently an error. The accepted clarification preserves those rules.

**Alternatives considered**: A whole-unit predeclaration pass could enable mutual recursion and forward calls, but it would change the current language acceptance and binding behavior.

### Make identifiers deterministic without hash iteration

**Decision**: Assign BindingId and SyntaxNodeId values with deterministic traversal or declaration order. Use maps only for lookup, never to assign output order.

**Rationale**: The output must be reproducible for identical input, while the current symbol table uses hash maps for temporary lookup.

**Alternatives considered**: Hash-derived IDs are not needed and can make output depend on hashing details or collisions.

### Reuse existing source spans and dependencies

**Decision**: Use SourceSpan and SourceLocation from the location module, standard library collections and ownership, and existing insta and criterion development dependencies.

**Rationale**: The project already defines source coordinates, diagnostics, snapshots, and benchmarks. Cargo.toml confirms the requested workspace versions and no new runtime dependency is necessary.

**Alternatives considered**: A second span system or new arena, graph, serialization, or identifier crate would add duplication or dependency without a requirement.

### Measure performance against the existing frontend benchmark

**Decision**: Capture a baseline and measure typed generation with the existing Criterion frontend benchmark. Report results without inventing a hard threshold before measurement.

**Rationale**: The workspace already has a benchmark covering a large program, declaration-count workloads up to 10,000, and end-to-end frontend execution.

**Alternatives considered**: A new benchmark framework is unnecessary. A pass/fail performance threshold cannot be justified until a baseline is measured.

## Repository Evidence

- Cargo workspace: Rust 2024, resolver 3; current runtime and development dependencies are already declared in the workspace.
- Current parser API: JsavParser::parse() returns a CompilationUnit and Vec of CompileError, with no recovery metadata.
- Recovery ambiguity: Expr::null_expr creates the same NullPtr literal variant used for valid nullptr expressions; parser recovery uses it for missing expression operands.
- Current Type Checker: TypeChecker::check(&[Stmt]) returns diagnostics; expression visitors currently return Option<Type>; the symbol table is temporary and uses nested scopes.
- Binding behavior: functions are entered before their bodies are checked, supporting self-recursion. Later sibling functions are not predeclared, so forward calls are rejected.
- Source locations: SourceSpan is the existing owned, cloneable span type and must remain the public span model.
- CLI: run_frontend currently stops after parser errors, then checks the syntax unit. It must pass recovered parser output into semantic analysis to collect supported semantic diagnostics.
- Tests and benchmark: parser and semantic integration tests are in crates/descar-core/tests; the frontend Criterion benchmark is in crates/descar-core/benches/frontend.rs.
- The CLI executable is crates/descar, while the reusable CLI crate is crates/descar-cli.
