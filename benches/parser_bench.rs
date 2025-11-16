use criterion::{criterion_group, criterion_main, Criterion};
use river::dsl::parser::parse_build_spec;

fn parse_simple_build_file(c: &mut Criterion) {
    let simple_content = r#"
project {
    name = "test-project"
    version = "1.0.0"
    language = "river"
}

dependencies {
    "std" "1.0.0"
    "json" "2.1.0"
}

tasks {
    build {
        parallel = true
    }
    test {
        parallel = false
    }
}
"#;

    c.bench_function("parse_simple_build_file", |b| {
        b.iter(|| {
            std::hint::black_box(parse_build_spec(simple_content));
        })
    });
}

fn parse_complex_build_file(c: &mut Criterion) {
    let complex_content = r#"
project {
    name = "complex-project"
    version = "2.0.0"
    description = "A complex River project with many features"
    authors = ["Dev 1 <dev1@example.com>", "Dev 2 <dev2@example.com>"]
    language = "river"
    source_dirs = ["src", "lib", "modules"]
    output_dir = "build/artifacts"
}

dependencies {
    "std" "1.0.0"
    "json" "2.1.0"
    "http" "3.0.0"
    "database" "1.5.4"
    "crypto" "2.8.1"
    "async" "1.2.0"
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
        parallel = true
    }
    
    lint {
        description = "Run linter"
        commands = [
            { action = "custom", args = ["riverlint", "src/**"] }
        ]
        parallel = false
    }
    
    package {
        description = "Package the application"
        depends_on = ["build", "test"]
        commands = [
            { action = "custom", args = ["tar", "-czf", "dist/app.tar.gz", "build/"] }
        ]
        parallel = false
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

    c.bench_function("parse_complex_build_file", |b| {
        b.iter(|| {
            std::hint::black_box(parse_build_spec(complex_content));
        })
    });
}

criterion_group!(
    parser_benches,
    parse_simple_build_file,
    parse_complex_build_file
);

criterion_main!(parser_benches);