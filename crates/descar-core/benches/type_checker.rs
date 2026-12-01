//! Criterion benchmarks for variable declaration type checking.
//!
//! The AST is built before timing. A fresh TypeChecker is created for every sample
//! through iter_batched, so declarations never accumulate between iterations.

use std::sync::Arc;

use criterion::{
    BatchSize, BenchmarkId, Criterion, Throughput, black_box, criterion_group, criterion_main,
};
use descar_core::{
    location::{source_location::SourceLocation, source_span::SourceSpan},
    semantic::type_checker::TypeChecker,
    syntax::ast::{Expr, Stmt, TypeSyntax, stmt::VarBinding},
    tokens::number::Number,
};

const SIZES: [usize; 5] = [1, 10, 100, 1_000, 10_000];

fn source_span() -> SourceSpan {
    let start = SourceLocation::new(1, 1, 0, 0, 0, 0);
    let end = SourceLocation::new(1, 2, 1, 1, 1, 1);
    SourceSpan::new(Arc::from("benches/type_checker.dr"), start, end)
}

#[derive(Clone, Copy)]
enum Initializer {
    None,
    Compatible,
    Incompatible,
}

fn declaration(binding_count: usize, initializer: Initializer) -> Stmt {
    let bindings = (0..binding_count)
        .map(|index| {
            let span = source_span();
            let initializer = match initializer {
                Initializer::None => None,
                Initializer::Compatible => {
                    Some(Expr::new_number_literal(Number::I32(42), span.clone()))
                }
                Initializer::Incompatible => Some(Expr::new_bool_literal(true, span.clone())),
            };

            VarBinding {
                name: format!("variable_{index}"),
                initializer,
                span,
            }
        })
        .collect();

    Stmt::VarDeclaration {
        bindings,
        type_annotation: TypeSyntax::I32,
        is_mutable: true,
        span: source_span(),
    }
}

fn bench_declaration_case(
    group: &mut criterion::BenchmarkGroup<'_, criterion::measurement::WallTime>,
    case: &str,
    binding_count: usize,
    stmt: &Stmt,
) {
    group.bench_function(BenchmarkId::new(case, binding_count), |bencher| {
        bencher.iter_batched(
            TypeChecker::new,
            |mut checker| {
                let errors = checker.check(black_box(std::slice::from_ref(stmt)));
                black_box(errors);
            },
            BatchSize::SmallInput,
        );
    });
}

fn variable_declarations(c: &mut Criterion) {
    let mut group = c.benchmark_group("type_checker/variable_declaration");
    group.sample_size(30);

    for binding_count in SIZES {
        group.throughput(Throughput::Elements(binding_count as u64));

        let no_initializer = declaration(binding_count, Initializer::None);
        let compatible = declaration(binding_count, Initializer::Compatible);
        let incompatible = declaration(binding_count, Initializer::Incompatible);

        bench_declaration_case(&mut group, "no_initializer", binding_count, &no_initializer);
        bench_declaration_case(&mut group, "compatible_initializer", binding_count, &compatible);
        bench_declaration_case(&mut group, "incompatible_initializer", binding_count, &incompatible);
    }

    group.finish();
}

criterion_group!(benches, variable_declarations);
criterion_main!(benches);
