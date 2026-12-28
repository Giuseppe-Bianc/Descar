---
description: "Actionable implementation tasks for the independent Typed AST feature"
---

# Tasks: Independent Typed AST for Descar

**Input**: Design documents from `specs/001-typed-ast/`

**Prerequisites**: `plan.md`, `spec.md`, `data-model.md`, `research.md`, `contracts/type-checker-api.md`, `quickstart.md`

**Tests**: Include regression tests because the feature specification requires parser and semantic behavior preservation, and the project constitution requires tests for behavior changes.

**Organization**: Tasks are grouped by user story so the typed result, its detailed facts, and its failure/source behavior can be implemented and reviewed in priority order.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel with another marked task because the tasks edit different files and have no dependency on each other.
- **[Story]**: User story this task implements (`US1`, `US2`, or `US3`).
- Each task names the implementation or test file it changes.

## Phase 1: Setup

**Purpose**: Capture the existing frontend performance baseline before changing semantic analysis.

- [ ] T001 Run `cargo bench -p descar-core --bench frontend` and record machine, toolchain, and baseline results in `specs/001-typed-ast/performance-results.md`.

---

## Phase 2: Foundational

**Purpose**: Establish parser status and owned semantic primitives required by all user stories.

- [ ] T002 Add parser-result tests for a successful parse, a recovered parse, recovery status, and unchanged legacy parse output in crates/descar-core/tests/parser_tests.rs.
- [ ] T003 Add the ParserResult data type and an additive result-returning parser entry point in crates/descar-core/src/syntax/parser.rs.
- [ ] T004 Set recovery metadata at each parser recovery path in crates/descar-core/src/syntax/parser.rs; do not infer recovery by inspecting nullptr expressions.
- [ ] T005 Keep JsavParser::parse() returning its existing CompilationUnit and diagnostics tuple by delegating to the new result API in crates/descar-core/src/syntax/parser.rs.
- [ ] T006 Define BindingId and SyntaxNodeId newtypes with deterministic ordering and reserved identity support in crates/descar-core/src/semantic/typed_ast/ids.rs.
- [ ] T007 Define syntax-independent primitive, opaque nominal, void, and nullptr ResolvedType variants in crates/descar-core/src/semantic/typed_ast/types.rs.
- [ ] T008 Define array and vector ResolvedType variants, TypedArraySize, and TypeOrigin in crates/descar-core/src/semantic/typed_ast/types.rs.
- [ ] T009 Define BindingKind, binding declaration records, and resolved function signatures in crates/descar-core/src/semantic/typed_ast/bindings.rs using ids.rs and types.rs.

**Checkpoint**: Parser status and typed semantic primitives are available without changing parser or type-checker acceptance rules.

---

## Phase 3: User Story 1 - Ottenere un programma tipizzato separato (Priority: P1) 🎯 MVP

**Goal**: Return a traversable, independently owned typed representation for valid source while leaving the syntax AST unchanged.

**Independent Test**: Analyze a valid compilation unit, traverse its typed declarations and expressions, and verify that the input syntax AST is unchanged and no typed node contains or points to a syntax AST node.

### Tests for User Story 1

- [ ] T010 [US1] Add a valid-program test that checks successful analysis, typed-tree traversal, and equality of the syntax AST before and after analysis in crates/descar-core/tests/typed_ast_tests.rs.

### Implementation for User Story 1

- [ ] T011 [P] [US1] Define owned typed variable, parameter, function, and main declaration records in crates/descar-core/src/semantic/typed_ast/statements.rs.
- [ ] T012 [P] [US1] Define owned typed expression-statement, block, if/else, while, for, return, break, and continue variants in crates/descar-core/src/semantic/typed_ast/statements.rs.
- [ ] T013 [P] [US1] Define owned typed literal, variable-reference, grouping, and array-literal variants in crates/descar-core/src/semantic/typed_ast/expressions.rs.
- [ ] T014 [P] [US1] Define owned typed unary, binary, cast, assignment, call, and array-access variants in crates/descar-core/src/semantic/typed_ast/expressions.rs.
- [ ] T015 [US1] Define TypedCompilationUnit with ordered typed top-level nodes and export the public typed AST modules in crates/descar-core/src/semantic/typed_ast/mod.rs.
- [ ] T016 [US1] Add TypeChecker::analyze(&ParserResult) and a shared internal analysis entry point; retain TypeChecker::check(&[Stmt]) through that shared implementation in crates/descar-core/src/semantic/type_checker.rs.
- [ ] T017 [US1] Build typed variable, parameter, function, and main declaration nodes from the existing declaration traversal in crates/descar-core/src/semantic/type_checker.rs.
- [ ] T018 [US1] Build a typed node for every expression form from its existing semantic visitor in crates/descar-core/src/semantic/type_checker.rs.
- [ ] T019 [US1] Build typed statement and control-flow nodes in parser child order, preserving else-if chains and separate for-loop components, in crates/descar-core/src/semantic/type_checker.rs.

**Checkpoint**: A valid syntax unit produces a separate, traversable typed tree, and legacy type-check callers use the same semantic rules.

---

## Phase 4: User Story 2 - Consultare informazioni di tipo complete (Priority: P1)

**Goal**: Expose resolved types, origins, binding identities, operation facts, and conversions so later phases do not repeat semantic decisions.

**Independent Test**: Analyze valid declarations, nested scopes, operators, calls, casts, arrays, and vectors; inspect each applicable node for its resolved type, value category, binding, signature, operand/argument relationship, and conversion facts.

### Tests for User Story 2

- [ ] T020 [US2] Add assertions for declaration type origin, expression resolved type, and L-value/R-value category in crates/descar-core/tests/typed_ast_tests.rs.
- [ ] T021 [US2] Add assertions for shadowed binding identities, operator and cast conversions, per-argument call facts, array/vector types, and element access in crates/descar-core/tests/typed_ast_tests.rs.

### Implementation for User Story 2

- [ ] T022 [US2] Add a concrete ResolvedType and ValueCategory to every typed value expression, with a separate function-binding reference form for call callees, in crates/descar-core/src/semantic/typed_ast/expressions.rs.
- [ ] T023 [US2] Store written, inferred, and resolved types plus TypeOrigin on typed variable, parameter, and function declarations in crates/descar-core/src/semantic/typed_ast/statements.rs.
- [ ] T024 [US2] Assign deterministic BindingIds to variables and parameters and attach the resolved IDs to declaration records and variable references in crates/descar-core/src/semantic/type_checker.rs.
- [ ] T025 [US2] Assign function, built-in, and opaque custom-type identities and emit their declaration data in crates/descar-core/src/semantic/type_checker.rs and crates/descar-core/src/semantic/typed_ast/bindings.rs.
- [ ] T026 [US2] Record the resolved unary or binary operator, operand types, effective types, and result type on operation nodes in crates/descar-core/src/semantic/typed_ast/expressions.rs and crates/descar-core/src/semantic/type_checker.rs.
- [ ] T027 [US2] Record each written cast and its explicit-cast conversion kind with source and destination types in crates/descar-core/src/semantic/typed_ast/expressions.rs and crates/descar-core/src/semantic/type_checker.rs.
- [ ] T028 [US2] Record changed-type numeric promotions and required null conversions as distinct conversion facts; omit identity conversions in crates/descar-core/src/semantic/typed_ast/expressions.rs and crates/descar-core/src/semantic/type_checker.rs.
- [ ] T029 [US2] Record assignment target and value types/categories and target writability on assignment nodes in crates/descar-core/src/semantic/typed_ast/expressions.rs and crates/descar-core/src/semantic/type_checker.rs.
- [ ] T030 [US2] Record the resolved operation and conversions inside one compound-assignment node without desugaring it in crates/descar-core/src/semantic/typed_ast/expressions.rs and crates/descar-core/src/semantic/type_checker.rs.
- [ ] T031 [US2] Store resolved function signatures and link each call node to its function binding and return type in crates/descar-core/src/semantic/typed_ast/bindings.rs, crates/descar-core/src/semantic/typed_ast/expressions.rs, and crates/descar-core/src/semantic/type_checker.rs.
- [ ] T032 [US2] Store each call argument's expected parameter type, actual type, and argument-to-parameter conversion in crates/descar-core/src/semantic/typed_ast/expressions.rs and crates/descar-core/src/semantic/type_checker.rs.
- [ ] T033 [US2] Populate array/vector element types and typed array sizes when the existing semantics resolve a size, without adding constant evaluation, in crates/descar-core/src/semantic/type_checker.rs.
- [ ] T034 [US2] Populate the resolved element type for each array-access expression in crates/descar-core/src/semantic/typed_ast/expressions.rs and crates/descar-core/src/semantic/type_checker.rs.

**Checkpoint**: Successful typed nodes expose concrete semantic facts and stable declaration data for every supported expression and declaration form.

---

## Phase 5: User Story 3 - Conservare provenienza e diagnostica (Priority: P2)

**Goal**: Preserve source traceability, collect supported diagnostics, and never publish a typed unit for parser-recovered or semantically invalid input.

**Independent Test**: Analyze valid, semantically invalid, and parser-recovered input; verify source-located diagnostics, continued supported semantic checking, no duplicated parser diagnostics, and no typed unit for either invalid case.

### Tests for User Story 3

- [ ] T035 [P] [US3] Add tests proving that multiple semantic errors produce diagnostics without a TypedCompilationUnit in crates/descar-core/tests/typed_ast_tests.rs.
- [ ] T036 [US3] Add tests that recovered syntax and inconsistent parser recovery metadata produce failure without a TypedCompilationUnit in crates/descar-core/tests/typed_ast_tests.rs.
- [ ] T037 [P] [US3] Add a frontend test for parser and semantic diagnostic aggregation without duplicates in crates/descar/tests/typed_frontend.rs.

### Implementation for User Story 3

- [ ] T038 [US3] Make TypeCheckOutcome return only diagnostics when parser status or semantic analysis is invalid, discarding any candidate typed unit in crates/descar-core/src/semantic/type_checker.rs.
- [ ] T039 [US3] Continue semantic analysis on recovered syntax to collect supported semantic diagnostics without copying parser diagnostics into the type-check outcome in crates/descar-core/src/semantic/type_checker.rs.
- [ ] T040 [US3] Detect recovered syntax nodes even when ParserResult reports no recovery and emit a source-located inconsistency diagnostic in crates/descar-core/src/semantic/type_checker.rs.
- [ ] T041 [US3] Assign every typed node a deterministic SyntaxNodeId and existing SourceSpan through a total source-node mapping in crates/descar-core/src/semantic/typed_ast/ids.rs, crates/descar-core/src/semantic/typed_ast/statements.rs, and crates/descar-core/src/semantic/typed_ast/expressions.rs.
- [ ] T042 [US3] Mark synthetic conversion facts and copy their originating expression's SyntaxNodeId and SourceSpan in crates/descar-core/src/semantic/typed_ast/expressions.rs and crates/descar-core/src/semantic/type_checker.rs.
- [ ] T043 [US3] Switch the executable frontend to the result-returning parser API and pass ParserResult to TypeChecker::analyze in crates/descar/src/main.rs.
- [ ] T044 [US3] Combine parser and semantic diagnostics once and expose the typed unit only on complete frontend success in crates/descar/src/main.rs.

**Checkpoint**: Invalid inputs produce diagnostics only, while successful typed facts map deterministically back to source constructs.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Measure the cost of typed generation and validate the feature against the documented workspace checks.

- [ ] T045 Update crates/descar-core/benches/frontend.rs to measure TypeChecker::analyze separately from the legacy checker and end-to-end frontend.
- [ ] T046 Keep the existing large-program and 10,000-declaration workloads and include nested-expression typed-analysis coverage in crates/descar-core/benches/frontend.rs.
- [ ] T047 Run the updated frontend benchmark and compare it with the baseline in specs/001-typed-ast/performance-results.md, recording machine and toolchain details without setting an unsupported threshold.
- [ ] T048 Run the focused and workspace validation commands listed in specs/001-typed-ast/quickstart.md and resolve regressions in the affected source or test files.

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: Capture the existing frontend benchmark before feature changes.
- **Foundational (Phase 2)**: Depends on Setup; parser status and semantic primitives block story work.
- **User Story 1 (Phase 3)**: Depends on the Foundation; establishes the public tree and shared analyzer.
- **User Story 2 (Phase 4)**: Depends on User Story 1; enriches the returned tree with semantic facts.
- **User Story 3 (Phase 5)**: Depends on User Story 1 and the conversion/source facts from User Story 2; completes invalid-input behavior and frontend integration.
- **Polish (Phase 6)**: Depends on the desired stories being complete.

### User Story Dependencies

- **US1 (P1)**: Starts after the Foundation; no dependency on another user story.
- **US2 (P1)**: Starts after US1 because it populates the typed nodes and analyzer introduced there.
- **US3 (P2)**: Starts after US1 and US2 so failure handling, conversion provenance, and CLI composition use the completed result model.

### Within Each User Story

- Write each story's regression tests before its implementation tasks.
- In US1, typed declaration/statement model work and typed expression model work start in parallel; the second task for each model file follows the first. The root module and analyzer follow both model branches.
- In US2, add type and category fields before binding and operation facts; implement compound assignments after ordinary assignment facts and call argument facts after signatures.
- In US3, write core and frontend failure tests before implementation; then implement failure behavior, source mapping, and frontend composition in dependency order.

### Parallel Opportunities

- **US1**: T011 and T013 can start together. After both finish, T012 and T014 can run together.
- **US3**: T035 and T037 can start together because they edit different test files. T036 follows T035 and can run alongside T037.
- Other tasks share implementation files or depend on earlier tasks and are intentionally sequential.

## Parallel Example: User Story 1

```text
Task: Define typed variable, parameter, function, and main declaration records in crates/descar-core/src/semantic/typed_ast/statements.rs  
Task: Define typed literal, variable-reference, grouping, and array-literal variants in crates/descar-core/src/semantic/typed_ast/expressions.rs
```

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Capture the benchmark baseline and complete the foundational parser and typed semantic primitives.
2. Complete US1 and verify that a valid compilation unit produces a separate, traversable typed tree while the syntax AST remains unchanged.
3. Stop at the US1 checkpoint to review the public representation and compatibility entry point.

### Incremental Delivery

1. Complete Setup and Foundation, then add the independently owned typed result in US1.
2. Add complete semantic facts and stable binding records in US2.
3. Add source-linked diagnostics and parser/CLI failure integration in US3.
4. Measure the updated frontend and run the documented workspace validation in Polish.
