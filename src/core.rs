use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

use crate::dsl::RiverDsl;
use crate::engine::BuildEngine;
use crate::io::FileManager;
use crate::testing::TestRunner;
use crate::utils::ProgressManager;

pub struct RiverCore {
    pub dsl: RiverDsl,
    pub build_engine: BuildEngine,
    pub file_manager: FileManager,
    pub test_runner: TestRunner,
    pub progress: ProgressManager,
    pub working_dir: PathBuf,
}

impl RiverCore {
    pub async fn new() -> Result<Self> {
        let working_dir = std::env::current_dir()
            .context("Failed to get current working directory")?;
        
        Ok(Self {
            dsl: RiverDsl::new(),
            build_engine: BuildEngine::new(),
            file_manager: FileManager::new(),
            test_runner: TestRunner::new(),
            progress: ProgressManager::new(),
            working_dir,
        })
    }

    pub async fn init_project(&mut self, name: &str, template: Option<&str>) -> Result<()> {
        self.progress.println_info(&format!("Initializing Flow project: {}", name));
        
        let project_dir = self.working_dir.join(name);
        self.file_manager.create_directory(&project_dir).await?;
        
        // Create default build file
        let build_file_content = self.dsl.generate_template(name, template)?;
        let build_file_path = project_dir.join("Flow.toml");
        
        self.file_manager
            .write_file(&build_file_path, &build_file_content)
            .await?;
        
        // Create basic project structure
        self.create_project_structure(&project_dir).await?;
        
        self.progress.println_success(&format!("Flow project '{}' initialized", name));
        Ok(())
    }

    pub async fn build_project(&mut self, config: &str, parallel: bool) -> Result<()> {
        let spinner = self.progress.create_compilation_spinner(&format!("Building Flow project [{}]", config));
        
        let build_file = self.find_build_file().await?;
        let build_spec = self.dsl.parse_build_file(&build_file).await?;
        
        let result = self.build_engine
            .build(&build_spec, config, parallel, &self.progress)
            .await;
            
        spinner.finish_and_clear();
        
        match result {
            Ok(_) => {
                self.progress.println_success("build completed");
                Ok(())
            }
            Err(e) => {
                self.progress.println_error("build failed");
                Err(e)
            }
        }
    }

    pub async fn run_tests(&mut self, pattern: Option<&str>, jobs: Option<usize>) -> Result<()> {
        let spinner = self.progress.create_spinner("Running Flow tests");
        
        let build_file = self.find_build_file().await?;
        let build_spec = self.dsl.parse_build_file(&build_file).await?;
        
        let result = self.test_runner
            .run_tests(&build_spec, pattern, jobs, &self.progress)
            .await;
            
        spinner.finish_and_clear();
        
        match result {
            Ok(_) => {
                self.progress.println_success("tests completed");
                Ok(())
            }
            Err(e) => {
                self.progress.println_error("tests failed");
                Err(e)
            }
        }
    }

    pub async fn install_dependencies(&mut self, package: Option<&str>, force: bool) -> Result<()> {
        let message = match package {
            Some(pkg) => format!("Installing Flow package: {}", pkg),
            None => "Installing Flow dependencies".to_string(),
        };
        let spinner = self.progress.create_install_spinner(&message);
        
        let build_file = self.find_build_file().await?;
        let build_spec = self.dsl.parse_build_file(&build_file).await?;
        
        let result = self.build_engine
            .install_dependencies(&build_spec, package, force, &self.progress)
            .await;
            
        spinner.finish_and_clear();
        
        match result {
            Ok(_) => {
                self.progress.println_success("dependencies installed");
                Ok(())
            }
            Err(e) => {
                self.progress.println_error("dependency installation failed");
                Err(e)
            }
        }
    }

    pub async fn clean_artifacts(&mut self, all: bool) -> Result<()> {
        let message = if all { "Cleaning all artifacts" } else { "Cleaning build artifacts" };
        let spinner = self.progress.create_spinner(message);
        
        let result = self.build_engine.clean(all, &self.progress).await;
        
        spinner.finish_and_clear();
        
        match result {
            Ok(_) => {
                self.progress.println_success("artifacts cleaned");
                Ok(())
            }
            Err(e) => {
                self.progress.println_error("cleaning failed");
                Err(e)
            }
        }
    }

    pub async fn package_project(&mut self, output: Option<&Path>) -> Result<()> {
        let spinner = self.progress.create_spinner("Packaging Flow project");
        
        let build_file = self.find_build_file().await?;
        let build_spec = self.dsl.parse_build_file(&build_file).await?;
        
        let result = self.build_engine
            .package(&build_spec, output, &self.progress)
            .await;
            
        spinner.finish_and_clear();
        
        match result {
            Ok(_) => {
                self.progress.println_success("project packaged");
                Ok(())
            }
            Err(e) => {
                self.progress.println_error("packaging failed");
                Err(e)
            }
        }
    }

    pub async fn publish_package(&mut self, registry: Option<&str>) -> Result<()> {
        let spinner = self.progress.create_spinner("Publishing Flow package");
        
        let build_file = self.find_build_file().await?;
        let build_spec = self.dsl.parse_build_file(&build_file).await?;
        
        let result = self.build_engine
            .publish(&build_spec, registry, &self.progress)
            .await;
            
        spinner.finish_and_clear();
        
        match result {
            Ok(_) => {
                self.progress.println_success("package published");
                Ok(())
            }
            Err(e) => {
                self.progress.println_error("publishing failed");
                Err(e)
            }
        }
    }

    async fn find_build_file(&self) -> Result<PathBuf> {
        let candidates = ["Flow.toml", "flow.toml", "river.build", "River.build", "build.river"];
        
        for candidate in candidates {
            let path = self.working_dir.join(candidate);
            if self.file_manager.file_exists(&path).await? {
                return Ok(path);
            }
        }
        
        Err(anyhow::anyhow!(
            "No Flow build file found. Expected one of: {}",
            candidates.join(", ")
        ))
    }

    async fn create_project_structure(&self, project_dir: &Path) -> Result<()> {
        let dirs = ["src", "tests", "docs", "examples"];
        
        for dir in dirs {
            let dir_path = project_dir.join(dir);
            self.file_manager.create_directory(&dir_path).await?;
        }
        
        // Create a sample Flow main file
        let main_file = project_dir.join("src/main.flow");
        let main_content = r#"// Welcome to your new Flow project!

func main() -> i64 {
    println("Hello, Flow!")
    0
}
"#;
        self.file_manager
            .write_file(&main_file, main_content)
            .await?;
        
        // Create a basic README
        let readme_file = project_dir.join("README.md");
        let readme_content = format!(r#"# {}

A Flow project.

## Building

```bash
river build
```

## Running

```bash
river run
```

## Testing

```bash
river test
```
"#, project_dir.file_name().unwrap().to_string_lossy());
        
        self.file_manager
            .write_file(&readme_file, &readme_content)
            .await?;
        
        Ok(())
    }
}