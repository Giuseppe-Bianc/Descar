# Frontend Performance Results

## Baseline Before Typed AST

- Date: 2026-12-29
- OS: Microsoft Windows NT 10.0.26300.0
- CPU: AMD64 Family 25 Model 80 Stepping 0, AuthenticAMD
- Rust: `rustc 1.100.1 (20ddd0171 2026-11-25)`, `x86_64-pc-windows-msvc`, LLVM 23.1.5
- Benchmark: Criterion 0.8.2, existing `frontend` benchmark, 2,000 samples per case
- Build target: `%TEMP%\descar-typed-ast-baseline` because Cargo could not create `target\release\build\itoa` in the repository target directory (access denied)

| Benchmark | Estimate | 99% confidence interval |
|---|---:|---:|
| Large program lexer | 47.393 µs | 46.605–48.236 µs |
| Large program parser | 29.069 µs | 28.430–29.781 µs |
| Large program type checker | 12.062 µs | 11.874–12.257 µs |
| 1 declaration, no initializer | 138.61 ns | 137.08–140.28 ns |
| 1 declaration, initializer | 146.80 ns | 145.40–148.31 ns |
| 10 declarations, no initializers | 1.2588 µs | 1.2155–1.3467 µs |
| 10 declarations, initializers | 1.3841 µs | 1.3475–1.4244 µs |
| 100 declarations, no initializers | 11.918 µs | 11.723–12.141 µs |
| 100 declarations, initializers | 13.417 µs | 13.276–13.560 µs |
| 1,000 declarations, no initializers | 181.98 µs | 176.55–187.98 µs |
| 1,000 declarations, initializers | 162.97 µs | 161.67–164.33 µs |
| 10,000 declarations, no initializers | 5.9352 ms | 5.8688–6.0036 ms |
| 10,000 declarations, initializers | 6.4442 ms | 6.2820–6.6412 ms |
| Large program end-to-end frontend | 88.899 µs | 87.579–90.398 µs |

No pass/fail threshold is set. Compare the updated typed-analysis and end-to-end cases against these measurements after implementation.

## After Typed AST Generation

- Date: 2026-12-29
- OS, CPU, and Rust toolchain: same Windows 11 build 26300, AMD64 Family 25 Model 80 CPU, and `rustc 1.100.1` environment as the baseline above
- Benchmark: Criterion 0.8.2, 2,000 samples per case
- Build target: `%TEMP%\descar-typed-ast-target`

| Benchmark | Estimate | 99% confidence interval |
|---|---:|---:|
| Large program lexer | 72.592 µs | 71.633–73.600 µs |
| Large program parser | 24.998 µs | 24.837–25.170 µs |
| Large program legacy type checker | 10.400 µs | 10.370–10.432 µs |
| Large program typed type checker | 81.226 µs | 79.932–82.629 µs |
| 1 declaration, no initializer | 155.85 ns | 152.26–160.06 ns |
| 1 declaration, initializer | 170.10 ns | 166.19–174.90 ns |
| 10 declarations, no initializers | 1.2512 µs | 1.2313–1.2724 µs |
| 10 declarations, initializers | 1.3570 µs | 1.3410–1.3740 µs |
| 100 declarations, no initializers | 11.547 µs | 11.429–11.673 µs |
| 100 declarations, initializers | 12.975 µs | 12.842–13.121 µs |
| 1,000 declarations, no initializers | 150.98 µs | 148.91–153.22 µs |
| 1,000 declarations, initializers | 172.99 µs | 170.66–175.51 µs |
| 10,000 declarations, no initializers | 6.2783 ms | 6.1939–6.3660 ms |
| 10,000 declarations, initializers | 5.9071 ms | 5.8425–5.9744 ms |
| Nested-expression typed analysis | 11.304 µs | 11.198–11.416 µs |
| Large program typed end-to-end frontend | 145.99 µs | 145.60–146.41 µs |

This final run includes the boxed typed AST layout. Compared with the original baseline, the legacy checker stayed close (10.400 µs versus 12.062 µs), typed analysis measured about 7.8 times the legacy checker time, and typed end-to-end measured about 64% above the original end-to-end baseline. Several cases had many Criterion outliers (the lexer had 51 of 2,000, and declaration cases commonly had 10–18%), so treat small differences between runs as measurement noise. These measurements describe the added owned-tree generation cost; no pass/fail threshold is set.
