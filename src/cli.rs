use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

use crate::core::RiverCore;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
pub struct RiverCli {
    #[command(subcommand)]
    pub command: Commands,
    
    /// Verbose output
    #[arg(short, long)]
    pub verbose: bool,
    
    /// Working directory
    #[arg(short, long)]
    pub directory: Option<PathBuf>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Initialize a new project
    Init {
        /// Project name
        name: String,
        /// Project template
        #[arg(short, long)]
        template: Option<String>,
    },
    /// Build the project
    Build {
        /// Build configuration
        #[arg(short, long, default_value = "debug")]
        config: String,
        /// Enable parallel building
        #[arg(short, long)]
        parallel: bool,
    },
    /// Run tests
    Test {
        /// Test pattern to match
        #[arg(short, long)]
        pattern: Option<String>,
        /// Number of parallel test threads
        #[arg(short, long)]
        jobs: Option<usize>,
    },
    /// Install dependencies
    Install {
        /// Package name
        package: Option<String>,
        /// Force reinstall
        #[arg(short, long)]
        force: bool,
    },
    /// Clean build artifacts
    Clean {
        /// Remove all artifacts including cache
        #[arg(short, long)]
        all: bool,
    },
    /// Package the project
    Package {
        /// Output directory
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Publish the package
    Publish {
        /// Registry URL
        #[arg(short, long)]
        registry: Option<String>,
    },
}

impl RiverCli {
    pub async fn run(&self, core: &mut RiverCore) -> Result<()> {
        if let Some(dir) = &self.directory {
            std::env::set_current_dir(dir)?;
        }

        match &self.command {
            Commands::Init { name, template } => {
                core.init_project(name, template.as_deref()).await
            }
            Commands::Build { config, parallel } => {
                core.build_project(config, *parallel).await
            }
            Commands::Test { pattern, jobs } => {
                core.run_tests(pattern.as_deref(), *jobs).await
            }
            Commands::Install { package, force } => {
                core.install_dependencies(package.as_deref(), *force).await
            }
            Commands::Clean { all } => {
                core.clean_artifacts(*all).await
            }
            Commands::Package { output } => {
                core.package_project(output.as_deref()).await
            }
            Commands::Publish { registry } => {
                core.publish_package(registry.as_deref()).await
            }
        }
    }
}