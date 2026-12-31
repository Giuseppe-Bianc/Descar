# Quickstart: Typed AST Validation

This guide validates that the Typed AST is separate from the syntax AST, contains complete semantic facts, preserves parser and language behavior, and is omitted for invalid units.

## Prerequisites

- Run commands from the repository root.
- Use the stable Rust toolchain supported by the workspace.
- Keep Cargo.lock and the existing dependency set unchanged unless the feature needs a documented workspace dependency update.

## Focused Regression Checks

Run the parser and snapshot tests before and after the implementation:

    cargo test -p descar-core --test parser_tests
    cargo test -p descar-core --test parser_snapshot

Run the current semantic checks:

    cargo test -p descar-core --test type_checker_tests
    cargo test -p descar-core --test type_checker_snapshot_tests

After adding the typed AST integration suite, run:

    cargo test -p descar-core --test typed_ast_tests

Expected outcome: existing parser ASTs and diagnostics remain unchanged; current semantic accept/reject outcomes remain unchanged; typed tests verify resolved types, binding identity, conversion facts, source mapping, and no typed result for invalid input.

## Workspace Validation

Run:

    cargo fmt --all -- --check
    cargo check --workspace --all-features
    cargo test --workspace
    cargo clippy --workspace --all-targets --all-features -- -D warnings

Expected outcome: all commands pass. Run workspace tests without all-features because the dhat-heap feature emits heap summaries that interfere with logging tests.

## CLI Smoke Check

Run:

    cargo run -- check dr_files/simple_test.dr

Expected outcome: the existing valid example checks successfully and produces no semantic error diagnostics.

## Performance Measurement

Capture and retain the existing Criterion frontend benchmark before typed generation, then run the same benchmark after integration:

    cargo bench -p descar-core --bench frontend

Compare Type Checker-only and end-to-end frontend timings for identical benchmark inputs. Include large declaration sets and nested-expression cases in the updated benchmark. Record machine and toolchain details with the results. Do not apply a pass/fail threshold until a baseline supports one.
