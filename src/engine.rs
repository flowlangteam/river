use anyhow::{Context, Result};
use rayon::prelude::*;
use std::path::Path;
use std::sync::Arc;
use tokio::process::Command;
use tracing::{info, debug, warn};

use crate::dsl::ast::BuildSpec;
use crate::utils::ProgressManager;

pub struct BuildEngine {
    cache: Arc<dashmap::DashMap<String, String>>,
}

impl BuildEngine {
    pub fn new() -> Self {
        Self {
            cache: Arc::new(dashmap::DashMap::new()),
        }
    }

    pub async fn build(
        &self,
        spec: &BuildSpec,
        config: &str,
        parallel: bool,
        progress: &ProgressManager,
    ) -> Result<()> {
        info!("Starting build with config: {}", config);
        
        let pb = progress.create_progress_bar(spec.tasks.len() as u64, "Building");
        
        if parallel {
            self.build_parallel(spec, config, &pb).await
        } else {
            self.build_sequential(spec, config, &pb).await
        }?;
        
        pb.finish_with_message("Build completed successfully");
        Ok(())
    }

    async fn build_parallel(
        &self,
        spec: &BuildSpec,
        config: &str,
        pb: &indicatif::ProgressBar,
    ) -> Result<()> {
        let tasks: Vec<_> = spec.tasks.values().collect();
        
        // Use rayon for CPU-bound compilation tasks
        let results: Result<Vec<_>, _> = tasks
            .par_iter()
            .map(|task| {
                pb.inc(1);
                self.execute_task_sync(task, config)
            })
            .collect();
        
        results?;
        Ok(())
    }

    async fn build_sequential(
        &self,
        spec: &BuildSpec,
        config: &str,
        pb: &indicatif::ProgressBar,
    ) -> Result<()> {
        for task in spec.tasks.values() {
            self.execute_task(task, config).await?;
            pb.inc(1);
        }
        Ok(())
    }

    async fn execute_task(
        &self,
        task: &crate::dsl::ast::Task,
        config: &str,
    ) -> Result<()> {
        debug!("Executing task: {}", task.name);
        
        for command in &task.commands {
            match &command.action {
                crate::dsl::ast::CommandAction::Compile => {
                    self.compile_sources(&command.args, config).await?;
                }
                crate::dsl::ast::CommandAction::Copy => {
                    self.copy_files(&command.args).await?;
                }
                crate::dsl::ast::CommandAction::Execute => {
                    self.execute_command(&command.args, &command.env).await?;
                }
                crate::dsl::ast::CommandAction::Custom(cmd) => {
                    self.execute_custom_command(cmd, &command.args, &command.env).await?;
                }
            }
        }
        
        Ok(())
    }

    fn execute_task_sync(
        &self,
        task: &crate::dsl::ast::Task,
        _config: &str,
    ) -> Result<()> {
        // Synchronous version for parallel execution
        debug!("Executing task (sync): {}", task.name);
        
        for command in &task.commands {
            match &command.action {
                crate::dsl::ast::CommandAction::Compile => {
                    // For demo purposes, simulate compilation
                    std::thread::sleep(std::time::Duration::from_millis(100));
                }
                _ => {
                    // Other commands would need async->sync wrappers or different implementation
                }
            }
        }
        
        Ok(())
    }

    async fn compile_sources(&self, args: &[String], config: &str) -> Result<()> {
        info!("Compiling sources with config: {}", config);
        
        // Check cache first
        let cache_key = format!("compile_{}", args.join("_"));
        if let Some(cached) = self.cache.get(&cache_key) {
            debug!("Using cached compilation result: {}", cached.value());
            return Ok(());
        }
        
        // Simulate compilation
        let mut cmd = Command::new("riverc");
        cmd.args(args);
        
        if config == "release" {
            cmd.arg("--optimize");
        }
        
        let output = cmd.output().await
            .context("Failed to execute compiler")?;
        
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Compilation failed: {}", stderr);
        }
        
        // Cache the result
        self.cache.insert(cache_key, "success".to_string());
        
        Ok(())
    }

    async fn copy_files(&self, args: &[String]) -> Result<()> {
        if args.len() < 2 {
            anyhow::bail!("Copy command requires at least source and destination");
        }
        
        let src = &args[0];
        let dst = &args[1];
        
        info!("Copying {} to {}", src, dst);
        
        let mut cmd = Command::new("cp");
        cmd.args(["-r", src, dst]);
        
        let output = cmd.output().await
            .context("Failed to copy files")?;
        
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Copy failed: {}", stderr);
        }
        
        Ok(())
    }

    async fn execute_command(
        &self,
        args: &[String],
        env: &std::collections::HashMap<String, String>,
    ) -> Result<()> {
        if args.is_empty() {
            anyhow::bail!("Execute command requires at least one argument");
        }
        
        let mut cmd = Command::new(&args[0]);
        if args.len() > 1 {
            cmd.args(&args[1..]);
        }
        
        for (key, value) in env {
            cmd.env(key, value);
        }
        
        info!("Executing: {}", args.join(" "));
        
        let output = cmd.output().await
            .context("Failed to execute command")?;
        
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            warn!("Command failed: {}", stderr);
        }
        
        Ok(())
    }

    async fn execute_custom_command(
        &self,
        command: &str,
        args: &[String],
        env: &std::collections::HashMap<String, String>,
    ) -> Result<()> {
        let mut cmd = Command::new(command);
        cmd.args(args);
        
        for (key, value) in env {
            cmd.env(key, value);
        }
        
        info!("Executing custom command: {} {}", command, args.join(" "));
        
        let output = cmd.output().await
            .context("Failed to execute custom command")?;
        
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            warn!("Custom command failed: {}", stderr);
        }
        
        Ok(())
    }

    pub async fn install_dependencies(
        &self,
        spec: &BuildSpec,
        package: Option<&str>,
        force: bool,
        progress: &ProgressManager,
    ) -> Result<()> {
        info!("Installing dependencies");
        
        let deps = if let Some(pkg) = package {
            vec![spec.dependencies.iter().find(|d| d.name == pkg)
                .context("Package not found in dependencies")?]
        } else {
            spec.dependencies.iter().collect()
        };
        
        let pb = progress.create_progress_bar(deps.len() as u64, "Installing dependencies");
        
        for dep in deps {
            self.install_dependency(dep, force).await?;
            pb.inc(1);
        }
        
        pb.finish_with_message("Dependencies installed successfully");
        Ok(())
    }

    async fn install_dependency(
        &self,
        dep: &crate::dsl::ast::Dependency,
        force: bool,
    ) -> Result<()> {
        info!("Installing dependency: {} v{}", dep.name, dep.version);
        
        let mut cmd = Command::new("river-pkg");
        cmd.args(["install", &dep.name, &dep.version]);
        
        if force {
            cmd.arg("--force");
        }
        
        let output = cmd.output().await
            .context("Failed to install dependency")?;
        
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Failed to install {}: {}", dep.name, stderr);
        }
        
        Ok(())
    }

    pub async fn clean(&self, all: bool, progress: &ProgressManager) -> Result<()> {
        info!("Cleaning build artifacts");
        
        let pb = progress.create_spinner("Cleaning");
        
        if all {
            self.cache.clear();
        }
        
        let mut cmd = Command::new("rm");
        cmd.args(["-rf", "build", "dist"]);
        
        if all {
            cmd.arg(".river-cache");
        }
        
        let output = cmd.output().await
            .context("Failed to clean artifacts")?;
        
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            warn!("Clean failed: {}", stderr);
        }
        
        pb.finish_with_message("Clean completed");
        Ok(())
    }

    pub async fn package(
        &self,
        spec: &BuildSpec,
        output: Option<&Path>,
        progress: &ProgressManager,
    ) -> Result<()> {
        info!("Packaging project");
        
        let pb = progress.create_spinner("Packaging");
        
        let output_path = output
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| std::path::PathBuf::from(format!("{}.tar.gz", spec.project.name)));
        
        // Create package based on configuration
        match spec.packaging.format {
            crate::dsl::ast::PackageFormat::Tar => {
                self.create_tar_package(&spec.packaging, &output_path).await?;
            }
            crate::dsl::ast::PackageFormat::Zip => {
                self.create_zip_package(&spec.packaging, &output_path).await?;
            }
            crate::dsl::ast::PackageFormat::Native => {
                self.create_native_package(&spec.packaging, &output_path).await?;
            }
        }
        
        pb.finish_with_message("Package created successfully");
        Ok(())
    }

    async fn create_tar_package(
        &self,
        config: &crate::dsl::ast::PackageConfig,
        output: &Path,
    ) -> Result<()> {
        let mut cmd = Command::new("tar");
        cmd.args(["-czf", &output.to_string_lossy()]);
        
        for include in &config.include {
            cmd.arg(include);
        }
        
        for exclude in &config.exclude {
            cmd.args(["--exclude", exclude]);
        }
        
        let output = cmd.output().await
            .context("Failed to create tar package")?;
        
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Tar packaging failed: {}", stderr);
        }
        
        Ok(())
    }

    async fn create_zip_package(
        &self,
        config: &crate::dsl::ast::PackageConfig,
        output: &Path,
    ) -> Result<()> {
        let mut cmd = Command::new("zip");
        cmd.args(["-r", &output.to_string_lossy()]);
        
        for include in &config.include {
            cmd.arg(include);
        }
        
        for exclude in &config.exclude {
            cmd.args(["-x", exclude]);
        }
        
        let output = cmd.output().await
            .context("Failed to create zip package")?;
        
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Zip packaging failed: {}", stderr);
        }
        
        Ok(())
    }

    async fn create_native_package(
        &self,
        config: &crate::dsl::ast::PackageConfig,
        output: &Path,
    ) -> Result<()> {
        // Native packaging would create platform-specific packages
        info!("Creating native package at {}", output.display());
        
        // Use the config for actual implementation
        for include in &config.include {
            debug!("Including: {}", include);
        }
        
        // This would involve platform-specific logic
        // For now, we'll just copy the build artifacts
        let mut cmd = Command::new("cp");
        cmd.args(["-r", "build", &output.to_string_lossy()]);
        
        let output_result = cmd.output().await
            .context("Failed to create native package")?;
        
        if !output_result.status.success() {
            let stderr = String::from_utf8_lossy(&output_result.stderr);
            anyhow::bail!("Native packaging failed: {}", stderr);
        }
        
        Ok(())
    }

    pub async fn publish(
        &self,
        spec: &BuildSpec,
        registry: Option<&str>,
        progress: &ProgressManager,
    ) -> Result<()> {
        info!("Publishing package: {}", spec.project.name);
        
        let pb = progress.create_spinner("Publishing");
        
        let registry_url = registry.unwrap_or("https://registry.river-lang.org");
        
        let mut cmd = Command::new("river-pkg");
        cmd.args(["publish", "--registry", registry_url]);
        
        let output = cmd.output().await
            .context("Failed to publish package")?;
        
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Publishing failed: {}", stderr);
        }
        
        pb.finish_with_message("Package published successfully");
        Ok(())
    }
}