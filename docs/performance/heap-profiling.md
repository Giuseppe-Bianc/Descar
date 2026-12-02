# Heap profiling with dhat-rs

Descar includes an opt-in heap profiler for the `descar` executable. The integration uses [dhat 0.3.3](https://docs.rs/dhat/0.3.3/dhat/), and is isolated behind the `dhat-heap` Cargo feature.

## Run a profile

Use a release build. Debug builds are intentionally excluded because the instrumented allocator and backtrace collection add substantial overhead.

```sh
cargo run --release -p descar --features dhat-heap -- compile dr_files/large_toy_program.dr
```

The profiler starts at the beginning of the executable's `main` function and stops when `main` returns. It writes `dhat-heap.json` to the current working directory. The generated file is ignored by Git.

To profile the syntax-check path instead:

```sh
cargo run --release -p descar --features dhat-heap -- check dr_files/input.dr
```

The feature is attached to the binary package only. Normal workspace builds and downstream users of `descar-core` do not install DHAT's global allocator.

## Inspect the profile

Open the DHAT viewer and load `dhat-heap.json`. The viewer presents allocation call trees and metrics including total allocated bytes, allocation count, peak live heap, and allocation lifetimes.

The official crate documentation describes the [profiling setup and viewer workflow](https://docs.rs/dhat/0.3.3/dhat/).

## Interpreting results

- Profile the same input, flags, toolchain, and operating system when comparing runs.
- Use the profile to locate allocation-heavy call paths and long-lived allocations. Do not use the profiled wall-clock time as a performance benchmark.
- DHAT instruments heap allocations. It does not measure memory reads or writes.
- Collection covers the lifetime of the profiler inside `main`. Runtime allocations before `main` and after it returns are outside the profiling window.
- Compiler error paths return an exit code instead of terminating with `process::exit`, allowing the profiler to drop and flush its output. Invalid CLI syntax is handled by Clap after the profiler starts, but Clap may call `process::exit`, which bypasses the profiler destructor. Use a valid command when collecting a profile.

## Dependency status

The upstream `dhat` documentation describes the crate as experimental and notes that maintenance is not a high priority. Keep this integration opt-in and use it as a development diagnostic, not as a runtime dependency or a production monitoring component.

