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

- [ ] T002 Add regression coverage for the additive parser result API, recovery metadata, and unchanged legacy `parse()` results in `crates/descar-core/tests/parser_tests.rs`.
- [ ] T003 Add `ParserResult` and explicit recovery metadata to `crates/descar-core/src/syntax/parser.rs`, preserving the existing `JsavParser::parse()` tuple API and parser behavior.
- [ ] T004 Define deterministic `BindingId` and `SyntaxNodeId` types in `crates/descar-core/src/semantic/typed_ast/ids.rs`.
- [ ] T005 Define syntax-independent `ResolvedType`, `TypedArraySize`, and `TypeOrigin` in `crates/descar-core/src/semantic/typed_ast/types.rs`, including opaque nominal types, arrays, vectors, `void`, and `nullptr`.
- [ ] T006 Define typed binding kinds, declaration records, and resolved function signatures in `crates/descar-core/src/semantic/typed_ast/bindings.rs` using the IDs and resolved types from `crates/descar-core/src/semantic/typed_ast/ids.rs` and `crates/descar-core/src/semantic/typed_ast/types.rs`.

**Checkpoint**: Parser status and owned type/binding primitives are available without changing semantic acceptance rules.

---

## Phase 3: User Story 1 - Ottenere un programma tipizzato separato (Priority: P1) 🎯 MVP

**Goal**: Return a traversable, independently owned typed representation for valid source while leaving the syntax AST unchanged.

**Independent Test**: Analyze a valid compilation unit, traverse the returned typed declarations and expressions, and verify the input syntax AST is unchanged and no typed node contains or points to a syntax AST node.

### Tests for User Story 1

- [ ] T007 [US1] Add a valid-program test for typed-result traversal, separation from the syntax AST, and unchanged input AST in `crates/descar-core/tests/typed_ast_tests.rs`.

### Implementation for User Story 1

- [ ] T008 [P] [US1] Define owned typed declaration and statement variants for every current parser statement, including functions, main, blocks, branches, loops, and returns, in `crates/descar-core/src/semantic/typed_ast/statements.rs`.
- [ ] T009 [P] [US1] Define owned typed expression variants for every current parser expression, including grouping, literals, operators, casts, arrays, variables, assignments, calls, and indexing, in `crates/descar-core/src/semantic/typed_ast/expressions.rs`.
- [ ] T010 [US1] Define and export `TypedCompilationUnit`, ordered top-level typed nodes, and public typed AST module APIs in `crates/descar-core/src/semantic/typed_ast/mod.rs`.
- [ ] T011 [US1] Add `TypeChecker::analyze` and build every typed statement and expression during the existing semantic traversal in `crates/descar-core/src/semantic/type_checker.rs`; keep `TypeChecker::check(&[Stmt])` as a compatibility entry point through the shared analysis implementation.

**Checkpoint**: A valid syntax unit produces a separate, traversable typed tree, and legacy type-check callers still use the same semantic rules.

---

## Phase 4: User Story 2 - Consultare informazioni di tipo complete (Priority: P1)

**Goal**: Expose resolved types, origins, binding identities, operation facts, and conversions so later phases do not repeat semantic decisions.

**Independent Test**: Analyze valid declarations, nested scopes, operators, calls, casts, arrays, and vectors; inspect each applicable node for its resolved type, value category, binding, signature, operand/argument relationship, and conversion facts.

### Tests for User Story 2

- [ ] T012 [US2] Add typed-result assertions for declaration type origins, expression types/value categories, shadowed binding identities, calls, conversions, arrays, vectors, and element access in `crates/descar-core/tests/typed_ast_tests.rs`.

### Implementation for User Story 2

- [ ] T013 [US2] Add concrete resolved type, value category, written/inferred/resolved declaration type, and type-origin fields to the typed nodes in `crates/descar-core/src/semantic/typed_ast/expressions.rs` and `crates/descar-core/src/semantic/typed_ast/statements.rs`.
- [ ] T014 [US2] Assign deterministic binding identities during the existing source-order traversal and emit declaration records for referenced variables, parameters, functions, built-ins, and opaque custom types in `crates/descar-core/src/semantic/type_checker.rs` and `crates/descar-core/src/semantic/typed_ast/bindings.rs`.
- [ ] T015 [US2] Record resolved unary/binary operators, operand/effective/result types, explicit casts, and changed-type implicit promotions as conversion facts in `crates/descar-core/src/semantic/typed_ast/expressions.rs` and `crates/descar-core/src/semantic/type_checker.rs`.
- [ ] T016 [US2] Record assignment target/value types and categories, target writability, and compound-assignment operation/conversion facts without desugaring in `crates/descar-core/src/semantic/typed_ast/expressions.rs` and `crates/descar-core/src/semantic/type_checker.rs`.
- [ ] T017 [US2] Record each function's resolved signature and each call's binding, return type, and per-argument expected type, actual type, and argument-to-parameter conversion in `crates/descar-core/src/semantic/typed_ast/bindings.rs`, `crates/descar-core/src/semantic/typed_ast/expressions.rs`, and `crates/descar-core/src/semantic/type_checker.rs`.
- [ ] T018 [US2] Record array/vector element types, resolved array sizes when available, and indexed-expression element types without adding constant evaluation in `crates/descar-core/src/semantic/typed_ast/types.rs`, `crates/descar-core/src/semantic/typed_ast/expressions.rs`, and `crates/descar-core/src/semantic/type_checker.rs`.

**Checkpoint**: Successful typed nodes expose concrete semantic facts and stable declaration data, including all current conversion and collection cases.

---

## Phase 5: User Story 3 - Conservare provenienza e diagnostica (Priority: P2)

**Goal**: Preserve source traceability, collect supported diagnostics, and never publish a typed unit for parser-recovered or semantically invalid input.

**Independent Test**: Analyze valid, semantically invalid, and parser-recovered input; verify source-located diagnostics, continued supported semantic checking, no duplicated parser diagnostics, and no typed unit for either invalid case.

### Tests for User Story 3

- [ ] T019 [US3] Add tests for multiple semantic errors, recovered parser input, inconsistent recovery metadata, source mapping, and CLI diagnostic combination in `crates/descar-core/tests/typed_ast_tests.rs` and `crates/descar/tests/typed_frontend.rs`.

### Implementation for User Story 3

- [ ] T020 [US3] Add `TypeCheckOutcome` success/failure states and make analysis continue on recovered syntax, collect supported semantic diagnostics, reject parser-error status, detect recovery nodes, and discard candidate typed output on any error in `crates/descar-core/src/semantic/type_checker.rs`.
- [ ] T021 [US3] Give every typed node a deterministic syntax-node mapping and existing `SourceSpan`, and make synthetic conversion facts inherit and mark the originating node/span in `crates/descar-core/src/semantic/typed_ast/ids.rs`, `crates/descar-core/src/semantic/typed_ast/expressions.rs`, and `crates/descar-core/src/semantic/typed_ast/statements.rs`.
- [ ] T022 [US3] Pass `ParserResult` into typed semantic analysis even after parser diagnostics, combine parser and semantic diagnostics once, and expose a typed unit only on complete success in `crates/descar/src/main.rs`.

**Checkpoint**: Invalid inputs produce diagnostics only, while successful typed facts map deterministically back to source constructs.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Measure the cost of typed generation and validate the feature against the documented workspace checks.

- [ ] T023 Update `crates/descar-core/benches/frontend.rs` to measure typed analysis alongside existing type-checker and end-to-end workloads, retaining large-program and 10,000-declaration cases.
- [ ] T024 Run the updated frontend benchmark and compare results with the captured baseline in `specs/001-typed-ast/performance-results.md`, recording machine and toolchain details without adding an unsupported performance threshold.
- [ ] T025 Run the parser, type-checker, typed AST, formatting, workspace check, workspace test, and Clippy commands from `specs/001-typed-ast/quickstart.md` and resolve regressions in the affected source or test files.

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

- Write the story's regression tests before its implementation tasks.
- In US1, statement and expression node definitions can be implemented in parallel; the root module follows both, then the shared semantic traversal populates the model.
- In US2, implement semantic fields and binding identities before recording operators, assignments, calls, and collection facts.
- In US3, implement failure outcomes and source mapping before wiring the frontend to the result API.

### Parallel Opportunities

- **US1**: T008 and T009 can run in parallel because they define independent files after foundational types exist.
- **US2**: No implementation tasks are marked parallel because they extend shared typed-node and checker files and depend on prior semantic fields.
- **US3**: No implementation tasks are marked parallel because outcome, mapping, and frontend integration depend on the same analysis result contract.

## Parallel Example: User Story 1

```text
Task: "Define owned typed declaration and statement variants in crates/descar-core/src/semantic/typed_ast/statements.rs"
Task: "Define owned typed expression variants in crates/descar-core/src/semantic/typed_ast/expressions.rs"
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
