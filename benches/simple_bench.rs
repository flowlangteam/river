use criterion::{criterion_group, criterion_main, Criterion, BenchmarkId};
use river::dsl::parser::parse_build_spec;
use river::dsl::ast::BuildSpec;
use river::utils::ProgressManager;

fn parse_simple_project(c: &mut Criterion) {
    let content = r#"
project {
    name = "test-project"
    version = "1.0.0"
    description = "A test project"
    authors = ["Test <test@example.com>"]
    language = "river"
    source_dirs = ["src"]
    output_dir = "build"
}

dependencies {
    "std" "1.0.0"
    "test-lib" "2.1.0"
}

tasks {
    build {
        description = "Build the project"
        commands = [
            { action = "compile", inputs = ["src/**"], outputs = ["build/main"] }
        ]
        parallel = true
    }
}
"#;

    c.bench_function("parse_simple_project", |b| {
        b.iter(|| {
            std::hint::black_box(parse_build_spec(content).unwrap());
        })
    });
}

fn parse_complex_project(c: &mut Criterion) {
    let content = r#"
project {
    name = "complex-project"
    version = "2.0.0"
    description = "A complex project with many features"
    authors = ["Dev1 <dev1@example.com>", "Dev2 <dev2@example.com>"]
    language = "river"
    source_dirs = ["src", "lib", "tests"]
    output_dir = "build"
}

dependencies {
    "std" "1.0.0"
    "json" "3.2.1"
    "http" "2.0.0"
    "async" "1.5.0"
    "test-framework" "4.1.0"
}

tasks {
    build {
        description = "Build the main project"
        commands = [
            { action = "compile", inputs = ["src/**"], outputs = ["build/main"] }
        ]
        parallel = true
    }
    
    test {
        description = "Run all tests"
        depends_on = ["build"]
        commands = [
            { action = "execute", args = ["build/test_runner"] }
        ]
    }
    
    package {
        description = "Package the application"
        depends_on = ["test"]
        commands = [
            { action = "custom", args = ["tar", "-czf", "dist/app.tar.gz", "build/"] }
        ]
    }
}

testing {
    framework = "river-test"
    test_dirs = ["test", "integration"]
    parallel = true
    timeout = 30
    coverage = true
}

packaging {
    format = "tar"
    include = ["src/**", "README.*", "LICENSE"]
    exclude = ["**/*.tmp", "build/**"]
}
"#;

    c.bench_function("parse_complex_project", |b| {
        b.iter(|| {
            std::hint::black_box(parse_build_spec(content).unwrap());
        })
    });
}

fn create_progress_manager(c: &mut Criterion) {
    c.bench_function("create_progress_manager", |b| {
        b.iter(|| {
            std::hint::black_box(ProgressManager::new());
        })
    });
}

fn build_spec_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("build_spec_operations");
    
    for task_count in [1, 10, 50, 100].iter() {
        group.bench_with_input(
            BenchmarkId::new("create_spec", task_count),
            task_count,
            |b, &task_count| {
                b.iter(|| {
                    let mut spec = BuildSpec::default();
                    
                    for i in 0..task_count {
                        spec.tasks.insert(
                            format!("task_{}", i),
                            river::dsl::ast::Task {
                                name: format!("task_{}", i),
                                description: Some(format!("Task {}", i)),
                                depends_on: vec![],
                                commands: vec![],
                                inputs: vec![],
                                outputs: vec![],
                                parallel: false,
                            }
                        );
                    }
                    
                    std::hint::black_box(spec);
                })
            },
        );
    }
    
    group.finish();
}

criterion_group!(
    simple_benches,
    parse_simple_project,
    parse_complex_project,
    create_progress_manager,
    build_spec_operations
);

criterion_main!(simple_benches);