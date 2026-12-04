use std::{hint::black_box, sync::Arc, time::Duration};

use criterion::measurement::WallTime;
use criterion::{BatchSize, BenchmarkGroup, BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use descar_core::{
    lex::lexer::{Lexer, lexer_tokenize_with_errors},
    location::{source_location::SourceLocation, source_span::SourceSpan},
    semantic::type_checker::TypeChecker,
    syntax::{
        ast::{Expr, Stmt, TypeSyntax, stmt::VarBinding},
        parser::JsavParser,
    },
    tokens::number::Number,
};

const SOURCE: &str = include_str!("../../../dr_files/large_toy_program.dr");
const DECLARATION_COUNTS: [usize; 5] = [1, 10, 100, 1_000, 10_000];

fn configure_benchmark_group(group: &mut BenchmarkGroup<'_, WallTime>, warm_up: u64, measurement: u64) {
    group
        .significance_level(0.005)
        .sample_size(2000)
        .confidence_level(0.99)
        .warm_up_time(Duration::from_secs(warm_up))
        .measurement_time(Duration::from_secs(measurement))
        .nresamples(500_000);
}

fn frontend_benchmarks(c: &mut Criterion) {
    let mut lexer = Lexer::new("large_toy_program.dr", SOURCE);
    let (tokens, _) = lexer_tokenize_with_errors(&mut lexer);
    let (unit, _) = JsavParser::new(&tokens).parse();
    let mut group = c.benchmark_group("frontend/large_toy_program");
    configure_benchmark_group(&mut group, 5, 10);

    group.bench_function("lexer", |b| {
        b.iter(|| {
            let mut lexer = Lexer::new("large_toy_program.dr", black_box(SOURCE));
            black_box(lexer_tokenize_with_errors(&mut lexer));
        });
    });

    group.bench_function("parser", |b| {
        b.iter(|| black_box(JsavParser::new(black_box(&tokens)).parse()));
    });

    group.bench_function("type_checker", |b| {
        b.iter(|| {
            let mut checker = TypeChecker::new();
            black_box(checker.check(black_box(&unit.declarations)));
        });
    });

    group.finish();
}

fn benchmark_span() -> SourceSpan {
    let location = SourceLocation::new(1, 1, 0, 0, 0, 0);
    SourceSpan::new(Arc::from("semantic_declarations_benchmark.dr"), location, location)
}

fn variable_declaration(binding_count: usize, with_initializer: bool) -> Vec<Stmt> {
    let span = benchmark_span();

    let bindings = (0..binding_count)
        .map(|index| VarBinding {
            name: format!("variable_{index:05}").into(),
            initializer: with_initializer.then(|| Expr::new_number_literal(Number::I32(42), span.clone())),
            span: span.clone(),
        })
        .collect();

    vec![Stmt::VarDeclaration { bindings, type_annotation: TypeSyntax::I32, is_mutable: true, span }]
}

fn semantic_declaration_benchmarks(c: &mut Criterion) {
    let mut group = c.benchmark_group("semantic/visit_var_declaration");
    configure_benchmark_group(&mut group, 5, 10);

    for binding_count in DECLARATION_COUNTS {
        group.throughput(Throughput::Elements(binding_count as u64));

        let without_initializer = variable_declaration(binding_count, false);
        group.bench_with_input(
            BenchmarkId::new("without_initializer", binding_count),
            &without_initializer,
            |bencher, statements| {
                bencher.iter_batched_ref(
                    TypeChecker::new,
                    |checker| {
                        black_box(checker.check(black_box(statements.as_slice())));
                    },
                    BatchSize::SmallInput,
                );
            },
        );

        let with_initializer = variable_declaration(binding_count, true);
        group.bench_with_input(
            BenchmarkId::new("with_initializer", binding_count),
            &with_initializer,
            |bencher, statements| {
                bencher.iter_batched_ref(
                    TypeChecker::new,
                    |checker| {
                        black_box(checker.check(black_box(statements.as_slice())));
                    },
                    BatchSize::SmallInput,
                );
            },
        );
    }

    group.finish();
}

fn frontend_end_to_end_benchmarks(c: &mut Criterion) {
    let mut group = c.benchmark_group("frontend/end_to_end");

    configure_benchmark_group(&mut group, 5, 10);

    group.throughput(Throughput::Bytes(SOURCE.len() as u64));

    group.bench_function("large_toy_program", |b| {
        b.iter(|| {
            // 1. Lexer
            let mut lexer = Lexer::new("large_toy_program.dr", black_box(SOURCE));

            let (tokens, lexer_errors) = lexer_tokenize_with_errors(&mut lexer);

            black_box(&lexer_errors);

            // 2. Parser
            let (unit, parser_errors) = JsavParser::new(black_box(&tokens)).parse();

            black_box(&parser_errors);

            // 3. TypeChecker
            let mut checker = TypeChecker::new();

            let type_errors = checker.check(black_box(&unit.declarations));

            black_box(type_errors);
            black_box(unit);
        });
    });

    group.finish();
}

criterion_group!(benches, frontend_benchmarks, semantic_declaration_benchmarks, frontend_end_to_end_benchmarks);
criterion_main!(benches);
