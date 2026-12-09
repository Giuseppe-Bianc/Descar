#!/usr/bin/env python3
"""Run DHAT heap profiling and generate a flamegraph when available."""

from __future__ import annotations

import os
import shlex
import shutil
import subprocess
import sys
from datetime import datetime
from pathlib import Path


ROOT = Path(__file__).resolve().parent
DHAT_REPORT = ROOT / "dhat-heap.json"
FLAMEGRAPH_REPORT = ROOT / "flamegraph.svg"


def format_command(command: list[str], executable_name: str | None = None) -> str:
    """Format a command for display without exposing the executable path."""
    display_command = command.copy()
    if executable_name is not None:
        display_command[0] = executable_name

    if os.name == "nt":
        return subprocess.list2cmdline(display_command)
    return shlex.join(display_command)


def fail(message: str, exit_code: int) -> int:
    print(f"[ERROR] {message}", file=sys.stderr)
    return exit_code


def remove_old_report(path: Path) -> bool:
    """Remove an earlier report so it cannot be mistaken for a new one."""
    try:
        path.unlink(missing_ok=True)
    except OSError as exc:
        print(f"[ERROR] Could not remove {path.name}: {exc}", file=sys.stderr)
        return False

    if path.exists():
        print(f"[ERROR] Could not remove the previous {path.name} file.", file=sys.stderr)
        return False
    return True


def main() -> int:
    # As in the original batch script, resolve relative paths from the
    # directory containing this script, regardless of the launch directory.
    os.chdir(ROOT)

    input_file = os.environ.get("INPUT_FILE") or "dr_files/large_toy_program.dr"
    frequency_text = os.environ.get("FREQUENCY") or "9999"

    try:
        frequency = int(frequency_text)
        if frequency <= 0:
            raise ValueError
    except ValueError:
        return fail("FREQUENCY must be a positive integer expressed in Hz.", 6)

    input_path = Path(input_file).expanduser()
    if not input_path.is_absolute():
        input_path = ROOT / input_path

    print()
    print("============================================")
    print("  Descar Profiling")
    print("============================================")
    print(f"Operating system: {sys.platform}")
    print(f"Input file:        {input_path}")
    print(f"Sample frequency:  {frequency} Hz")
    print(f"Started:           {datetime.now().astimezone().isoformat(timespec='seconds')}")
    print("============================================")
    print()

    if not input_path.is_file():
        return fail(f"Input file not found: {input_path}", 2)

    cargo = shutil.which("cargo")
    if cargo is None:
        print(
            "[ERROR] Cargo was not found. Install Rust from https://rustup.rs/",
            file=sys.stderr,
        )
        return 3

    cargo_check = subprocess.run(
        [cargo, "--version"],
        cwd=ROOT,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        check=False,
    )
    if cargo_check.returncode != 0:
        return fail("Cargo was found but could not be executed successfully.", 3)

    if not remove_old_report(DHAT_REPORT):
        return 4

    # Keep paths relative when the input file is inside the repository.
    # Use an absolute path for input files located outside the repository.
    try:
        input_arg = str(input_path.relative_to(ROOT))
    except ValueError:
        input_arg = str(input_path)

    heap_command = [
        cargo,
        "run",
        "--release",
        "-p",
        "descar",
        "--features",
        "dhat-heap",
        "--",
        "compile",
        input_arg,
        "--quiet",
    ]

    print(f"[{datetime.now().strftime('%H:%M:%S')}] Starting DHAT profiling...")
    print("Command: " + format_command(heap_command, "cargo"))
    print()

    try:
        heap_result = subprocess.run(heap_command, cwd=ROOT, check=False)
    except OSError as exc:
        return fail(f"Could not start Cargo: {exc}", 3)

    heap_exit_code = heap_result.returncode

    if DHAT_REPORT.is_file():
        print(f"[OK] Heap profile saved to {DHAT_REPORT.name}")
    else:
        print("[ERROR] DHAT did not generate dhat-heap.json.", file=sys.stderr)
        if heap_exit_code != 0:
            return heap_exit_code
        return 5

    if heap_exit_code != 0:
        return fail(
            f"Descar exited with code {heap_exit_code}; the heap profile was saved.",
            heap_exit_code,
        )

    print("[SUCCESS] Heap profiling completed.")

    if shutil.which("cargo-flamegraph") is None:
        print("[INFO] cargo-flamegraph is not installed. Skipping flamegraph generation.")
        print("       Install it with: cargo install flamegraph")
        return 0

    if not remove_old_report(FLAMEGRAPH_REPORT):
        return 7

    flamegraph_command = [
        cargo,
        "flamegraph",
        "--release",
        "--bin",
        "descar",
    ]

    # On macOS, the xctrace backend does not allow a custom sampling
    # frequency, so the tool's default frequency is used. On Windows and
    # Linux, pass the requested frequency.
    if sys.platform == "darwin":
        print(
            "[INFO] macOS uses xctrace, which does not support a custom sampling "
            "frequency. The default frequency will be used."
        )
    else:
        flamegraph_command.extend(["--freq", str(frequency)])

    flamegraph_command.extend(["--", "compile", input_arg, "--quiet"])

    print()
    print(f"[{datetime.now().strftime('%H:%M:%S')}] Generating flamegraph...")
    print("Command: " + format_command(flamegraph_command, "cargo"))
    print()

    try:
        flamegraph_result = subprocess.run(flamegraph_command, cwd=ROOT, check=False)
    except OSError as exc:
        return fail(f"Could not start cargo-flamegraph: {exc}", 8)

    if flamegraph_result.returncode != 0:
        return fail(
            f"Flamegraph generation failed with exit code {flamegraph_result.returncode}.",
            flamegraph_result.returncode,
        )

    if not FLAMEGRAPH_REPORT.is_file():
        return fail("The command completed successfully, but flamegraph.svg was not created.", 9)

    print("[SUCCESS] Flamegraph generated as flamegraph.svg.")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except KeyboardInterrupt:
        print("\n[INFO] Operation interrupted by the user.", file=sys.stderr)
        raise SystemExit(130)
