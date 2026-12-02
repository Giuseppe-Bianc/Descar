//! Command-line entry point for the Descar compiler.
//!
//! This binary parses CLI arguments, invokes the core compiler, and reports
//! diagnostics to the terminal.

#[cfg(all(feature = "dhat-heap", not(debug_assertions), not(test)))]
#[global_allocator]
static DHAT_ALLOCATOR: dhat::Alloc = dhat::Alloc;

mod logging;

use console::style;
use descar_core::error::compile_error::CompileError;
use descar_core::lex::lexer::{Lexer, lexer_tokenize_with_errors};
use descar_core::semantic::type_checker::TypeChecker;
use std::path::Path;
use std::time::Instant;
use std::{fs, process};

use clap::{CommandFactory, Parser};
use descar_cli::cli::{Args, Command, CompileArgs, OptimizationLevel};
use descar_core::error::error_reporter::ErrorReporter;
use descar_core::syntax::ast::CompilationUnit;
use descar_core::syntax::parser::JsavParser;
use tracing::{debug, error_span, info, trace, warn};

use descar_core::file::{FileSizeInfo, SizeSystems};

/// Reports an I/O error using the CLI error formatting.
///
/// The error category and underlying error value are printed to standard error.
/// This message is a user-facing error, not a log event, so `-q` does not hide it.
fn handle_io_error<T: std::fmt::Display>(error_type: &str, e: T) {
    let mut message = String::new();
    for c in e.to_string().chars() {
        if c.is_control() {
            message.extend(c.escape_default());
        } else {
            message.push(c);
        }
    }
    eprintln!("{} {}: {}\n", style("ERROR:").red().bold(), style(error_type).red(), style(message).yellow());
}

/// Logs the size of the source text at debug level.
///
/// The values are formatted only when the debug level is enabled.
fn log_source_size(bytes: usize) {
    let size = FileSizeInfo::new(u64::try_from(bytes).unwrap_or(u64::MAX));
    debug!(
        bytes = size.bytes,
        si = %size.format(&SizeSystems::SI_SYSTEM),
        iec = %size.format(&SizeSystems::IEC),
        "source file size"
    );
}

/// Reads a source file, reporting an I/O error and returning a failure exit code if the read fails.
fn read_input(path: &Path) -> Result<String, process::ExitCode> {
    trace!("reading source file");
    let input = fs::read_to_string(path).map_err(|e| {
        handle_io_error("I/O", format!("failed to read '{}': {}", path.to_string_lossy(), e));
        process::ExitCode::FAILURE
    })?;
    log_source_size(input.len());
    Ok(input)
}
/// Returns the path as UTF-8, reporting an I/O error and returning a failure exit code if conversion fails.
fn path_to_str(path: &Path) -> Result<&str, process::ExitCode> {
    path.to_str().ok_or_else(|| {
        handle_io_error("I/O", format!("invalid file path '{}'", path.to_string_lossy()));
        process::ExitCode::FAILURE
    })
}

/// Prints diagnostics for a failed stage to stderr and returns a failure exit code.
///
/// The diagnostics are the output of the compiler, not log events, so `-q` does not hide them.
fn stop_frontend(
    stage: &'static str,
    error_reporter: &ErrorReporter,
    errors: Vec<CompileError>,
) -> process::ExitCode {
    debug!(stage, errors = errors.len(), "frontend stopped");
    eprintln!("{}", error_reporter.report_errors(errors));
    process::ExitCode::FAILURE
}

/// Lexes, parses, and type-checks source input.
///
/// Returns the parsed statements when all stages succeed. If any stage reports
/// diagnostics, prints them and returns a failure exit code.
fn run_frontend(file_path: &str, input: &str) -> Result<CompilationUnit, process::ExitCode> {
    trace!(source_len = input.len(), "lexing started");
    let mut lexer = Lexer::new(file_path, input);
    let (tokens, lexer_errors) = lexer_tokenize_with_errors(&mut lexer);
    debug!(tokens = tokens.len(), errors = lexer_errors.len(), "lexing finished");
    let error_reporter = ErrorReporter::new(lexer.get_line_tracker().clone());

    if !lexer_errors.is_empty() {
        return Err(stop_frontend("lexing", &error_reporter, lexer_errors));
    }

    trace!(tokens = tokens.len(), "parsing started");
    let (statements, parser_errors) = JsavParser::new(&tokens).parse();
    debug!(statements = statements.len(), errors = parser_errors.len(), "parsing finished");
    if !parser_errors.is_empty() {
        return Err(stop_frontend("parsing", &error_reporter, parser_errors));
    }

    trace!(statements = statements.len(), "type checking started");
    let mut type_checker = TypeChecker::new();
    let type_checker_errors = type_checker.check(&statements.declarations);
    debug!(errors = type_checker_errors.len(), "type checking finished");
    if !type_checker_errors.is_empty() {
        return Err(stop_frontend("type checking", &error_reporter, type_checker_errors));
    }

    Ok(statements)
}

/// Reads a source file and runs the frontend on it.
fn analyze(path: &Path) -> Result<CompilationUnit, process::ExitCode> {
    let input = read_input(path)?;
    let file_path_str = path_to_str(path)?;
    run_frontend(file_path_str, &input)
}

/// Warns about options that the parser accepts but the compiler does not use yet.
///
/// Remove an entry when the matching option is implemented.
fn warn_ignored_options(args: &CompileArgs) {
    let options = [
        ("--output", args.output.is_some()),
        ("--optimize", args.optimize != OptimizationLevel::None),
        ("--emit-ir", args.emit_ir),
        ("--diagnostics", args.diagnostics),
    ];

    for (option, _) in options.into_iter().filter(|&(_, is_set)| is_set) {
        warn!(option, "option is accepted but has no effect yet");
    }
}

fn run() -> process::ExitCode {
    let args = Args::parse();

    if let Some(Err(error)) = args.logging().map(logging::init) {
        eprintln!("{} logging is disabled: {error}", style("WARNING:").yellow().bold());
    }

    match args.command {
        None => {
            Args::command().print_help().expect("failed to print help");
            process::ExitCode::SUCCESS
        }
        Some(Command::Compile(args)) => {
            let _command = error_span!("compile", file = ?args.input).entered();
            debug!(optimize = ?args.optimize, emit_ir = args.emit_ir, diagnostics = args.diagnostics, output = ?args.output, "command started");
            warn_ignored_options(&args);
            let compilation_start = Instant::now();

            match analyze(args.input.as_path()) {
                Ok(_compilation_unit) => {
                    info!(elapsed = ?compilation_start.elapsed(), "compilation succeeded");
                    process::ExitCode::SUCCESS
                }
                Err(exit_code) => exit_code,
            }
        }
        Some(Command::Check(args)) => {
            let _command = error_span!("check", file = ?args.input).entered();
            debug!("command started");
            let check_start = Instant::now();

            match analyze(args.input.as_path()) {
                Ok(_compilation_unit) => {
                    info!(elapsed = ?check_start.elapsed(), "check succeeded");
                    process::ExitCode::SUCCESS
                }
                Err(exit_code) => exit_code,
            }
        }
    }
}

fn main() -> process::ExitCode {
    // Drop the profiler on every normal return path so DHAT flushes its JSON output.
    #[cfg(all(feature = "dhat-heap", not(debug_assertions), not(test)))]
    let _profiler = dhat::Profiler::new_heap();

    run()
}
