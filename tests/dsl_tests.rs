use river::dsl::{RiverDsl, ast::*};
use tempfile::NamedTempFile;
use std::io::Write;

#[tokio::test]
async fn test_parse_simple_project() {
    let content = r#"
project {
    name = "test-project"
    version = "1.0.0"
    language = "river"
}
"#;

    let mut temp_file = NamedTempFile::new().unwrap();
    temp_file.write_all(content.as_bytes()).unwrap();
    
    let dsl = RiverDsl::new();
    let spec = dsl.parse_build_file(temp_file.path()).await.unwrap();
    
    assert_eq!(spec.project.name, "test-project");
    assert_eq!(spec.project.version, "1.0.0");
    assert_eq!(spec.project.language, "river");
}

#[tokio::test]
async fn test_parse_dependencies() {
    let content = r#"
project {
    name = "test-project"
    version = "1.0.0"
    language = "river"
}

dependencies {
    "std" "1.0.0"
    "json" "2.1.0"
}
"#;

    let mut temp_file = NamedTempFile::new().unwrap();
    temp_file.write_all(content.as_bytes()).unwrap();
    
    let dsl = RiverDsl::new();
    let spec = dsl.parse_build_file(temp_file.path()).await.unwrap();
    
    assert_eq!(spec.dependencies.len(), 2);
    assert_eq!(spec.dependencies[0].name, "std");
    assert_eq!(spec.dependencies[0].version, "1.0.0");
    assert_eq!(spec.dependencies[1].name, "json");
    assert_eq!(spec.dependencies[1].version, "2.1.0");
}

#[tokio::test]
async fn test_parse_tasks() {
    let content = r#"
project {
    name = "test-project"
    version = "1.0.0"
    language = "river"
}

tasks {
    build {
    }
    
    test {
    }
}
"#;

    let mut temp_file = NamedTempFile::new().unwrap();
    temp_file.write_all(content.as_bytes()).unwrap();
    
    let dsl = RiverDsl::new();
    let spec = dsl.parse_build_file(temp_file.path()).await.unwrap();
    
    assert_eq!(spec.tasks.len(), 2);
    assert!(spec.tasks.contains_key("build"));
    assert!(spec.tasks.contains_key("test"));
}

#[tokio::test]
async fn test_parse_complex_project() {
    let content = r#"
project {
    name = "complex-project"
    version = "2.0.0"
    description = "A complex project"
    authors = ["Dev 1 <dev1@example.com>", "Dev 2 <dev2@example.com>"]
    language = "river"
    source_dirs = ["src", "lib"]
    output_dir = "build"
}

dependencies {
    "std" "1.0.0"
    "json" "2.1.0"
    "http" "3.0.0"
}

tasks {
    build {
    }
    
    test {
    }
    
    package {
    }
}

testing {
}

packaging {
}
"#;

    let mut temp_file = NamedTempFile::new().unwrap();
    temp_file.write_all(content.as_bytes()).unwrap();
    
    let dsl = RiverDsl::new();
    let spec = dsl.parse_build_file(temp_file.path()).await.unwrap();
    
    assert_eq!(spec.project.name, "complex-project");
    assert_eq!(spec.project.version, "2.0.0");
    assert_eq!(spec.project.description, Some("A complex project".to_string()));
    assert_eq!(spec.project.authors.len(), 2);
    assert_eq!(spec.project.source_dirs, vec!["src", "lib"]);
    assert_eq!(spec.project.output_dir, "build");
    
    assert_eq!(spec.dependencies.len(), 3);
    assert_eq!(spec.tasks.len(), 3);
}

#[test]
fn test_template_generation() {
    let generator = river::dsl::generator::TemplateGenerator::new();
    
    let basic_template = generator.generate("my-project", Some("basic")).unwrap();
    assert!(basic_template.contains("name = \"my-project\""));
    assert!(basic_template.contains("project {"));
    assert!(basic_template.contains("dependencies {"));
    assert!(basic_template.contains("tasks {"));
    
    let library_template = generator.generate("my-lib", Some("library")).unwrap();
    assert!(library_template.contains("name = \"my-lib\""));
    assert!(library_template.contains("lib/my-lib.so"));
    
    let app_template = generator.generate("my-app", Some("application")).unwrap();
    assert!(app_template.contains("name = \"my-app\""));
    assert!(app_template.contains("run {"));
    
    let web_template = generator.generate("my-web-app", Some("web")).unwrap();
    assert!(web_template.contains("name = \"my-web-app\""));
    assert!(web_template.contains("serve {"));
}

#[test]
fn test_ast_defaults() {
    let spec = BuildSpec::default();
    assert_eq!(spec.project.name, "unnamed");
    assert_eq!(spec.project.version, "0.1.0");
    assert_eq!(spec.project.language, "river");
    assert_eq!(spec.project.source_dirs, vec!["src"]);
    assert_eq!(spec.project.output_dir, "build");
    
    assert_eq!(spec.testing.framework, "river-test");
    assert_eq!(spec.testing.test_dirs, vec!["test"]);
    assert!(spec.testing.parallel);
    assert_eq!(spec.testing.timeout, Some(30));
    
    assert!(matches!(spec.packaging.format, PackageFormat::Tar));
}

#[test]
fn test_dependency_types() {
    let registry_dep = Dependency {
        name: "std".to_string(),
        version: "1.0.0".to_string(),
        source: DependencySource::Registry {
            url: "https://registry.river-lang.org".to_string(),
        },
        scope: DependencyScope::Runtime,
    };
    
    let git_dep = Dependency {
        name: "custom".to_string(),
        version: "main".to_string(),
        source: DependencySource::Git {
            url: "https://github.com/user/repo.git".to_string(),
            branch: Some("main".to_string()),
        },
        scope: DependencyScope::Build,
    };
    
    let local_dep = Dependency {
        name: "local".to_string(),
        version: "0.1.0".to_string(),
        source: DependencySource::Local {
            path: "../local-dep".to_string(),
        },
        scope: DependencyScope::Test,
    };
    
    assert_eq!(registry_dep.name, "std");
    assert!(matches!(registry_dep.source, DependencySource::Registry { .. }));
    assert!(matches!(registry_dep.scope, DependencyScope::Runtime));
    
    assert_eq!(git_dep.name, "custom");
    assert!(matches!(git_dep.source, DependencySource::Git { .. }));
    assert!(matches!(git_dep.scope, DependencyScope::Build));
    
    assert_eq!(local_dep.name, "local");
    assert!(matches!(local_dep.source, DependencySource::Local { .. }));
    assert!(matches!(local_dep.scope, DependencyScope::Test));
}

#[tokio::test]
async fn test_parse_real_generated_project() {
    let content = r#"project {
    name = "test-project"
    version = "0.1.0"
    description = "A River library"
    authors = ["Your Name <your.email@example.com>"]
    language = "river"
    source_dirs = ["src", "lib"]
    output_dir = "build"
}

dependencies {
    "std" "1.0.0"
}

tasks {
    build {
        description = "Build the library"
        commands = [
            { action = "compile", inputs = ["src/**", "lib/**"], outputs = ["lib/test-project.so"] }
        ]
        parallel = true
    }
    
    test {
        description = "Run library tests"
        depends_on = ["build"]
        commands = [
            { action = "execute", args = ["build/test_runner"] }
        ]
    }
    
    docs {
        description = "Generate documentation"
        commands = [
            { action = "custom", args = ["riverdoc", "src", "--output", "docs"] }
        ]
    }
}

testing {
    framework = "river-test"
    test_dirs = ["test", "integration"]
    parallel = true
    timeout = 60
    coverage = true
}

packaging {
    format = "tar"
    include = ["src/**", "lib/**", "docs/**", "README.*", "LICENSE"]
    exclude = ["**/*.tmp", "build/**", "**/.DS_Store"]
}"#;

    let mut temp_file = NamedTempFile::new().unwrap();
    temp_file.write_all(content.as_bytes()).unwrap();
    
    let dsl = river::dsl::RiverDsl::new();
    let spec = dsl.parse_build_file(temp_file.path()).await.unwrap();
    
    println!("Tasks found: {}", spec.tasks.len());
    for (name, task) in &spec.tasks {
        println!("  - {}: {} commands", name, task.commands.len());
    }
    
    assert_eq!(spec.tasks.len(), 3);
    assert!(spec.tasks.contains_key("build"));
    assert!(spec.tasks.contains_key("test"));
    assert!(spec.tasks.contains_key("docs"));
}