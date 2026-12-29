//! Command-line entry point for the Descar compiler.
//!
//! This binary parses CLI arguments, invokes the core compiler, and reports
//! diagnostics to the terminal.

mod logging;

use console::style;
use descar_core::error::compile_error::CompileError;
use descar_core::lex::lexer::{Lexer, lexer_tokenize_with_errors};
use descar_core::semantic::type_checker::{TypeCheckOutcome, TypeChecker};
use descar_core::semantic::typed_ast::statements::TypedCompilationUnit;
use std::path::Path;
use std::time::Instant;
use std::{fs, process::ExitCode};

use clap::{CommandFactory, Parser};
use descar_cli::cli::{Args, Command, CompileArgs, OptimizationLevel};
use descar_core::error::error_reporter::ErrorReporter;
use descar_core::syntax::parser::JsavParser;
use tracing::{debug, error_span, info, trace, warn};

use descar_core::file::{FileSizeInfo, SizeSystems};

#[cfg(feature = "dhat-heap")]
#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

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

/// Reads a source file, reporting an I/O error if the read fails.
fn read_input(path: &Path) -> Result<String, ()> {
    trace!("reading source file");

    let input = match fs::read_to_string(path) {
        Ok(input) => input,
        Err(error) => {
            handle_io_error("I/O", format_args!("failed to read '{}': {error}", path.display()));
            return Err(());
        }
    };

    log_source_size(input.len());
    Ok(input)
}
/// Returns the path as UTF-8, reporting an I/O error if conversion fails.
fn path_to_str(path: &Path) -> Result<&str, ()> {
    path.to_str().ok_or_else(|| {
        handle_io_error("I/O", format!("invalid file path '{}'", path.to_string_lossy()));
    })
}

/// Prints the diagnostics of a failed stage to stderr.
///
/// The diagnostics are the output of the compiler, not log events, so `-q` does not hide them.
fn stop_frontend(stage: &'static str, error_reporter: &ErrorReporter, errors: Vec<CompileError>) {
    debug!(stage, errors = errors.len(), "frontend stopped");
    eprintln!("{}", error_reporter.report_errors(errors));
}

/// Lexes, parses, and type-checks source input.
///
/// Returns the typed unit when all frontend stages succeed, or reports diagnostics and returns an error.
fn run_frontend(file_path: &str, input: &str) -> Result<TypedCompilationUnit, ()> {
    trace!(source_len = input.len(), "lexing started");
    let mut lexer = Lexer::new(file_path, input);
    let (tokens, lexer_errors) = lexer_tokenize_with_errors(&mut lexer);
    debug!(tokens = tokens.len(), errors = lexer_errors.len(), "lexing finished");
    let error_reporter = ErrorReporter::new(lexer.get_line_tracker().clone());

    if !lexer_errors.is_empty() {
        stop_frontend("lexing", &error_reporter, lexer_errors);
        return Err(());
    }

    trace!(tokens = tokens.len(), "parsing started");
    let parsed = JsavParser::new(&tokens).parse_with_recovery();
    drop(tokens); // Release token vector before semantic analysis
    debug!(statements = parsed.unit.len(), errors = parsed.diagnostics.len(), "parsing finished");

    trace!(statements = parsed.unit.len(), "type checking started");
    let mut type_checker = TypeChecker::new();
    let outcome = type_checker.analyze(&parsed);
    let (typed_unit, semantic_errors) = match outcome {
        TypeCheckOutcome::Success(unit) => (Some(unit), Vec::new()),
        TypeCheckOutcome::Failure { diagnostics } => (None, diagnostics),
    };
    debug!(errors = semantic_errors.len(), "type checking finished");
    let mut diagnostics = parsed.diagnostics;
    diagnostics.extend(semantic_errors);
    if !diagnostics.is_empty() {
        stop_frontend("frontend", &error_reporter, diagnostics);
        return Err(());
    }

    typed_unit.ok_or(())
}

/// Reads a source file and runs the frontend on it.
fn analyze(path: &Path) -> Result<TypedCompilationUnit, ()> {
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

fn main() -> ExitCode {
    #[cfg(feature = "dhat-heap")]
    let _profiler = dhat::Profiler::new_heap();

    let args = Args::parse();

    if let Some(Err(error)) = args.logging().map(logging::init) {
        eprintln!("{} logging is disabled: {error}", style("WARNING:").yellow().bold());
    }

    let result = (|| -> Result<(), ()> {
        match args.command {
            None => {
                Args::command().print_help().map_err(|e| handle_io_error("I/O", format!("failed to print help: {e}")))
            }
            Some(Command::Compile(args)) => {
                let _command = error_span!("compile").entered();
                debug!(optimize = ?args.optimize, emit_ir = args.emit_ir, diagnostics = args.diagnostics, output = ?args.output, file = ?args.input, "command started");
                warn_ignored_options(&args);
                let compilation_start = Instant::now();
                let _compilation_unit = analyze(args.input.as_path())?;
                info!(elapsed = ?compilation_start.elapsed(), "compilation succeeded");
                Ok(())
            }
            Some(Command::Check(args)) => {
                let _command = error_span!("check").entered();
                debug!(file = ?args.input, "command started");
                let check_start = Instant::now();
                let _compilation_unit = analyze(args.input.as_path())?;
                info!(elapsed = ?check_start.elapsed(), "check succeeded");
                Ok(())
            }
        }
    })();

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(()) => ExitCode::FAILURE,
    }
}
