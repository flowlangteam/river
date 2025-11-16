use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildSpec {
    pub project: ProjectConfig,
    pub dependencies: Vec<Dependency>,
    pub tasks: HashMap<String, Task>,
    pub testing: TestConfig,
    pub packaging: PackageConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectConfig {
    pub name: String,
    pub version: String,
    pub description: Option<String>,
    pub authors: Vec<String>,
    pub language: String,
    pub source_dirs: Vec<String>,
    pub output_dir: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dependency {
    pub name: String,
    pub version: String,
    pub source: DependencySource,
    pub scope: DependencyScope,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DependencySource {
    Registry { url: String },
    Git { url: String, branch: Option<String> },
    Local { path: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DependencyScope {
    Runtime,
    Build,
    Test,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub name: String,
    pub description: Option<String>,
    pub commands: Vec<Command>,
    pub depends_on: Vec<String>,
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
    pub parallel: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Command {
    pub action: CommandAction,
    pub args: Vec<String>,
    pub env: HashMap<String, String>,
    pub working_dir: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CommandAction {
    Compile,
    Copy,
    Execute,
    Custom(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestConfig {
    pub framework: String,
    pub test_dirs: Vec<String>,
    pub parallel: bool,
    pub timeout: Option<u64>,
    pub coverage: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageConfig {
    pub format: PackageFormat,
    pub include: Vec<String>,
    pub exclude: Vec<String>,
    pub metadata: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PackageFormat {
    Tar,
    Zip,
    Native,
}

impl Default for BuildSpec {
    fn default() -> Self {
        Self {
            project: ProjectConfig::default(),
            dependencies: Vec::new(),
            tasks: HashMap::new(),
            testing: TestConfig::default(),
            packaging: PackageConfig::default(),
        }
    }
}

impl Default for ProjectConfig {
    fn default() -> Self {
        Self {
            name: "unnamed".to_string(),
            version: "0.1.0".to_string(),
            description: None,
            authors: Vec::new(),
            language: "flow".to_string(),
            source_dirs: vec!["src".to_string()],
            output_dir: "build".to_string(),
        }
    }
}

impl Default for TestConfig {
    fn default() -> Self {
        Self {
            framework: "flow-test".to_string(),
            test_dirs: vec!["tests".to_string()],
            parallel: true,
            timeout: Some(30),
            coverage: false,
        }
    }
}

impl Default for PackageConfig {
    fn default() -> Self {
        Self {
            format: PackageFormat::Tar,
            include: vec!["src/**".to_string(), "README.*".to_string()],
            exclude: vec!["**/*.tmp".to_string(), "build/**".to_string()],
            metadata: HashMap::new(),
        }
    }
}