# Criterion benchmarks

This directory contains reproducible microbenchmarks for the semantic analyzer.

## Scope

`type_checker.rs::visit_var_declaration` is private, so the benchmark exercises it through the public
`TypeChecker::check` API. It constructs the AST before timing and uses a fresh `TypeChecker` for
each sample. Checker construction is performed by Criterion's untimed batch setup, so the measured
routine focuses on semantic checking and symbol declaration.

The benchmark covers 1, 10, 100, 1,000, and 10,000 bindings in three scenarios:

- `no_initializer`: declarations without initializer expressions.
- `compatible_initializer`: each initializer is an `i32` literal.
- `incompatible_initializer`: each initializer is a `bool` literal assigned to `i32`, exercising
  diagnostic creation as well as declaration.

AST construction and source-span creation are intentionally excluded from the timed section.
Criterion reports throughput in bindings per second.

## Run

From the repository root:

```sh
cargo bench -p descar-core --bench type_checker
```

Run a focused case:

```sh
cargo bench -p descar-core --bench type_checker -- no_initializer
cargo bench -p descar-core --bench type_checker -- compatible_initializer
cargo bench -p descar-core --bench type_checker -- incompatible_initializer
```

Criterion writes reports and raw measurements to `target/criterion/`.

## Baselines and comparisons

Capture a baseline before changing the implementation:

```sh
cargo bench -p descar-core --bench type_checker -- --save-baseline before
```

After the change, use the same machine, toolchain, power profile, and command:

```sh
cargo bench -p descar-core --bench type_checker -- --baseline before
```

Do not compare measurements from different machines or substantially different system-load conditions.
Use multiple runs when a result is close to the noise threshold. A change smaller than the observed
confidence interval is not evidence of an improvement.

## Memory and allocation profiling

Criterion measures execution time and throughput. It does not report allocation counts or peak heap
usage. Do not infer memory improvements from Criterion timing alone.

For allocation and heap analysis, profile the optimized benchmark executable separately with a
platform-appropriate allocator profiler, for example DHAT or heaptrack. Keep the profiler out of
timing comparisons because instrumentation changes execution cost. Compare allocation count, allocated
bytes, peak live bytes, and allocation hot spots for the same benchmark case and input size.

## Reproducibility

Record at least:

- Git commit and benchmark baseline name.
- `rustc -Vv` and `cargo -V`.
- CPU model and operating system.
- Power/performance mode and whether the machine was otherwise idle.
- Exact benchmark command.

Run formatting, tests, and lint checks after adding or changing the benchmark:

```sh
cargo fmt --all -- --check
cargo test --workspace --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
```
