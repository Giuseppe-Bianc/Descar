# Implementation Plan: Independent Typed AST for Descar

**Branch**: [001-typed-ast] | **Date**: 2026-12-28 | **Spec**: [spec.md](./spec.md)

## Summary

Add an independently owned Typed AST in descar-core. The existing Type Checker will validate and record semantic facts in one traversal, applying its current type, binding, promotion, and control-flow rules. A successful result will contain resolved types, stable binding identities, conversions, value categories, and source mappings, with no syntax AST references or temporary symbol tables. Parser behavior and all current language acceptance rules remain unchanged. Invalid parser or semantic input will produce diagnostics and no public Typed AST.

## Technical Context

**Language/Version**: Rust 2024; stable Rust supported by the workspace.

**Primary Dependencies**: Existing workspace dependencies only. No new runtime dependency. Use standard library ownership and collections, with existing insta and criterion development dependencies.

**Storage**: In-memory owned compiler data; no external or persistent storage.

**Testing**: Rust unit and integration tests, existing insta snapshots, and the existing Criterion frontend benchmark.

**Target Platform**: Existing CI platforms: Linux, macOS, and Windows on stable, beta, and nightly Rust.

**Project Type**: Rust compiler library with a command-line executable.

**Performance Goals**: Measure the existing frontend benchmark before and after Typed AST generation. Report measured cost and avoid setting a numerical threshold before collecting a baseline.

**Constraints**:

- Preserve parser accepted and rejected inputs, syntax AST shape, diagnostics, and recovery behavior.
- Preserve current type, binding, promotion, compatibility, and control-flow semantics.
- Do not add language features, runtime dependencies, syntax AST fields, or backend lowering.
- Build the Typed AST during the same semantic traversal; never expose partial typed results.
- Keep symbol and scope tables temporary. Use deterministic identifiers and existing SourceSpan values.
- Keep TypeChecker::check(&[Stmt]) as a compatibility interface where practical; route it through the shared semantic analysis implementation.

**Scale/Scope**: All constructs currently supported by the parser and semantic checker, for one compilation unit at a time. Benchmark the existing large-program and declaration-count workloads, including the current 10,000-declaration case.

## Constitution Check

### Pre-design gate

| Constitution requirement | Result |
|---|---|
| Rust and Cargo workspace boundaries | Pass: implementation stays in descar-core, with frontend composition in descar |
| Layering | Pass: parser, semantic analysis, typed representation, and CLI remain separate responsibilities |
| Dependencies | Pass: no new runtime dependency; existing test and benchmark crates are reused |
| Rust practices | Pass: owned types, explicit outcomes, deterministic identifiers, and idiomatic error handling |
| Tests and CI | Pass: add regression coverage and run the existing workspace quality gates |
| Language behavior | Pass: parser and semantic acceptance rules are explicit constraints |

No pre-design constitution violation requires an exception.

### Post-design gate

Pass. The design keeps parser metadata additive, uses existing semantic rules and location types, and introduces no dependency, toolchain, storage, or architectural exception.

## Structure Decision

The feature belongs inside the existing descar-core semantic module. The parser gains an additive result-with-metadata entry point while its current parse() tuple interface remains available. The executable frontend in crates/descar/src/main.rs passes parser status to semantic analysis and returns a Typed AST only after success.

Planned implementation paths:

- crates/descar-core/src/semantic/typed_ast/mod.rs
- crates/descar-core/src/semantic/typed_ast/types.rs
- crates/descar-core/src/semantic/typed_ast/expressions.rs
- crates/descar-core/src/semantic/typed_ast/statements.rs
- crates/descar-core/src/semantic/typed_ast/bindings.rs
- crates/descar-core/src/semantic/typed_ast/ids.rs
- crates/descar-core/src/semantic/type_checker.rs
- crates/descar-core/src/semantic/mod.rs
- crates/descar-core/src/syntax/parser.rs
- crates/descar/src/main.rs
- crates/descar-core/tests/typed_ast_tests.rs
- crates/descar-core/benches/frontend.rs

Feature documentation:

- research.md records codebase findings and design decisions.
- data-model.md defines public semantic entities and invariants.
- contracts/type-checker-api.md defines the parser and type-checker API behavior.
- quickstart.md gives validation commands and expected results.

## Implementation Outline

1. Capture parser, type-checker, and CLI behavior with focused regression tests.
2. Add independent typed data types, type and binding identities, source mapping, and conversion facts.
3. Refactor the existing semantic traversal to return analysis facts and build typed nodes without duplicating type rules.
4. Add parser recovery metadata through a new result API; preserve the current parser output and legacy tuple API.
5. Integrate analyze-and-discard behavior and diagnostic combination in the CLI frontend.
6. Measure Typed AST generation with the existing Criterion benchmark and run workspace validation.

Function references remain governed by the existing source-order binding rules. Output declaration records must be available to resolve successful references, but the feature must not make previously invalid forward references or mutual-recursion patterns valid.

## Complexity Tracking

No constitution violations or exceptions. The representation is a new semantic model required by the feature, not a new project or infrastructure layer.
