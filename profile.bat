@echo off
setlocal EnableExtensions

REM Run from the repository root even when this script is launched elsewhere.
cd /d "%~dp0" || exit /b 1

if not defined INPUT_FILE set "INPUT_FILE=dr_files\large_toy_program.dr"
if not defined FREQUENCY set "FREQUENCY=9999"

echo.
echo ============================================
echo   Descar Profiling
echo ============================================
echo Input file:     %INPUT_FILE%
echo Sample freq:    %FREQUENCY% Hz
echo Started:        %DATE% %TIME%
echo ============================================
echo.

if not exist "%INPUT_FILE%" (
    echo [ERROR] Input file not found: %INPUT_FILE%
    exit /b 2
)

cargo --version >nul 2>&1
if errorlevel 1 (
    echo [ERROR] Cargo not found. Install Rust from https://rustup.rs/
    exit /b 3
)

REM Remove the previous report so a failed startup cannot leave a stale profile.
if exist "dhat-heap.json" del /q "dhat-heap.json" >nul 2>&1
if exist "dhat-heap.json" (
    echo [ERROR] Could not remove the previous dhat-heap.json.
    exit /b 4
)

echo [%TIME%] Running Descar with the dhat-heap feature...
echo Command: cargo run --release -p descar --features dhat-heap -- compile "%INPUT_FILE%"
echo.

cargo run --release -p descar --features dhat-heap -- compile "%INPUT_FILE%"
set "HEAP_EXIT_CODE=%ERRORLEVEL%"

if exist "dhat-heap.json" (
    echo [OK] Heap profile written to dhat-heap.json
) else (
    echo [ERROR] DHAT did not write dhat-heap.json.
    if not "%HEAP_EXIT_CODE%"=="0" exit /b %HEAP_EXIT_CODE%
    exit /b 5
)

if not "%HEAP_EXIT_CODE%"=="0" (
    echo [ERROR] Descar exited with code %HEAP_EXIT_CODE%; the heap profile was saved.
    exit /b %HEAP_EXIT_CODE%
)

echo [SUCCESS] Heap profiling completed.

where cargo-flamegraph >nul 2>&1
if errorlevel 1 (
    echo [INFO] cargo-flamegraph is not installed; skipping flamegraph generation.
    echo Install it with: cargo install flamegraph
    exit /b 0
)

echo.
echo [%TIME%] Generating flamegraph...
echo Command: cargo flamegraph --release --freq %FREQUENCY% --bin descar -- compile "%INPUT_FILE%"
echo.

cargo flamegraph --release --freq %FREQUENCY% --bin descar -- compile "%INPUT_FILE%"
set "FLAMEGRAPH_EXIT_CODE=%ERRORLEVEL%"
if not "%FLAMEGRAPH_EXIT_CODE%"=="0" (
    echo [ERROR] Flamegraph generation failed with code %FLAMEGRAPH_EXIT_CODE%.
    exit /b %FLAMEGRAPH_EXIT_CODE%
)

echo [SUCCESS] Flamegraph generated as flamegraph.svg.
exit /b 0
