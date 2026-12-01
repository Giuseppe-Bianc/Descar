use std::hint::black_box;
use std::time::Duration;

use criterion::measurement::WallTime;
use criterion::{BenchmarkGroup, Criterion, criterion_group, criterion_main};
use descar_core::lex::lexer::{Lexer, lexer_tokenize_with_errors};
use descar_core::semantic::type_checker::TypeChecker;
use descar_core::syntax::parser::JsavParser;

const SOURCE: &str = include_str!("../../../dr_files/large_toy_program.dr");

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

criterion_group!(benches, frontend_benchmarks);
criterion_main!(benches);
