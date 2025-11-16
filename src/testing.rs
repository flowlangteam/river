use anyhow::{Context, Result};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::process::Command;
use tokio::time::timeout;
use tracing::{debug, info, warn};

use crate::dsl::ast::{BuildSpec, TestConfig};
use crate::utils::ProgressManager;

#[derive(Debug, Clone)]
pub struct TestResult {
    pub name: String,
    pub status: TestStatus,
    pub duration: Duration,
    pub output: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub enum TestStatus {
    Passed,
    Failed,
    Skipped,
    Timeout,
}

pub struct TestRunner {
    results: Arc<dashmap::DashMap<String, TestResult>>,
}

impl TestRunner {
    pub fn new() -> Self {
        Self {
            results: Arc::new(dashmap::DashMap::new()),
        }
    }

    pub async fn run_tests(
        &self,
        spec: &BuildSpec,
        pattern: Option<&str>,
        jobs: Option<usize>,
        progress: &ProgressManager,
    ) -> Result<()> {
        info!("Running tests");
        
        let test_files = self.discover_tests(&spec.testing, pattern).await?;
        
        if test_files.is_empty() {
            info!("No tests found");
            return Ok(());
        }
        
        let pb = progress.create_progress_bar(test_files.len() as u64, "Running tests");
        
        let job_count = jobs.unwrap_or_else(|| {
            if spec.testing.parallel {
                num_cpus::get()
            } else {
                1
            }
        });
        
        if job_count == 1 {
            self.run_tests_sequential(&test_files, &spec.testing, &pb).await?;
        } else {
            self.run_tests_parallel(&test_files, &spec.testing, job_count, &pb).await?;
        }
        
        let summary = self.generate_test_summary();
        info!("Test summary: {}", summary);
        pb.finish_with_message("Tests completed");
        
        self.print_test_results();
        
        Ok(())
    }

    async fn discover_tests(&self, config: &TestConfig, pattern: Option<&str>) -> Result<Vec<std::path::PathBuf>> {
        let mut test_files = Vec::new();
        
        for test_dir in &config.test_dirs {
            let dir_path = Path::new(test_dir);
            if !dir_path.exists() {
                warn!("Test directory does not exist: {}", test_dir);
                continue;
            }
            
            let files = self.find_test_files(dir_path, pattern).await?;
            test_files.extend(files);
        }
        
        debug!("Discovered {} test files", test_files.len());
        Ok(test_files)
    }

    async fn find_test_files(&self, dir: &Path, pattern: Option<&str>) -> Result<Vec<std::path::PathBuf>> {
        let mut test_files = Vec::new();
        
        for entry in walkdir::WalkDir::new(dir) {
            let entry = entry
                .with_context(|| format!("Failed to read test directory: {}", dir.display()))?;
            
            if entry.file_type().is_file() {
                let path = entry.path();
                if let Some(file_name) = path.file_name().and_then(|n| n.to_str()) {
                    // Check if it's a test file
                    if self.is_test_file(file_name) {
                        // Apply pattern filter if specified
                        if let Some(p) = pattern {
                            if !file_name.contains(p) {
                                continue;
                            }
                        }
                        test_files.push(path.to_path_buf());
                    }
                }
            }
        }
        
        Ok(test_files)
    }

    fn is_test_file(&self, filename: &str) -> bool {
        filename.starts_with("test_") || 
        filename.ends_with("_test.river") || 
        filename.ends_with(".test.river") ||
        filename.contains("test")
    }

    async fn run_tests_sequential(
        &self,
        test_files: &[std::path::PathBuf],
        config: &TestConfig,
        pb: &indicatif::ProgressBar,
    ) -> Result<()> {
        for test_file in test_files {
            let result = self.run_single_test(test_file, config).await;
            match result {
                Ok(test_result) => {
                    self.results.insert(test_result.name.clone(), test_result);
                }
                Err(e) => {
                    warn!("Failed to run test {}: {}", test_file.display(), e);
                    self.results.insert(
                        test_file.display().to_string(),
                        TestResult {
                            name: test_file.display().to_string(),
                            status: TestStatus::Failed,
                            duration: Duration::from_secs(0),
                            output: String::new(),
                            error: Some(e.to_string()),
                        },
                    );
                }
            }
            pb.inc(1);
        }
        
        Ok(())
    }

    async fn run_tests_parallel(
        &self,
        test_files: &[std::path::PathBuf],
        config: &TestConfig,
        job_count: usize,
        pb: &indicatif::ProgressBar,
    ) -> Result<()> {
        let semaphore = Arc::new(tokio::sync::Semaphore::new(job_count));
        let mut handles = Vec::new();
        
        for test_file in test_files {
            let test_file = test_file.clone();
            let config = config.clone();
            let results = self.results.clone();
            let semaphore = semaphore.clone();
            let pb = pb.clone();
            
            let handle = tokio::spawn(async move {
                let _permit = semaphore.acquire().await.unwrap();
                
                let result = Self::run_single_test_static(&test_file, &config).await;
                match result {
                    Ok(test_result) => {
                        results.insert(test_result.name.clone(), test_result);
                    }
                    Err(e) => {
                        warn!("Failed to run test {}: {}", test_file.display(), e);
                        results.insert(
                            test_file.display().to_string(),
                            TestResult {
                                name: test_file.display().to_string(),
                                status: TestStatus::Failed,
                                duration: Duration::from_secs(0),
                                output: String::new(),
                                error: Some(e.to_string()),
                            },
                        );
                    }
                }
                pb.inc(1);
            });
            
            handles.push(handle);
        }
        
        // Wait for all tests to complete
        for handle in handles {
            handle.await?;
        }
        
        Ok(())
    }

    async fn run_single_test(&self, test_file: &Path, config: &TestConfig) -> Result<TestResult> {
        Self::run_single_test_static(test_file, config).await
    }

    async fn run_single_test_static(test_file: &Path, config: &TestConfig) -> Result<TestResult> {
        debug!("Running test: {}", test_file.display());
        
        let start = Instant::now();
        let test_name = test_file.display().to_string();
        
        let mut cmd = Command::new("river-test");
        cmd.arg(test_file);
        
        // Set up test environment
        cmd.env("RIVER_TEST_MODE", "1");
        
        let output_result = if let Some(timeout_duration) = config.timeout {
            timeout(Duration::from_secs(timeout_duration), cmd.output()).await
        } else {
            Ok(cmd.output().await)
        };
        
        let duration = start.elapsed();
        
        match output_result {
            Ok(Ok(output)) => {
                let stdout = String::from_utf8_lossy(&output.stdout).to_string();
                let stderr = String::from_utf8_lossy(&output.stderr).to_string();
                
                let status = if output.status.success() {
                    TestStatus::Passed
                } else {
                    TestStatus::Failed
                };
                
                Ok(TestResult {
                    name: test_name,
                    status,
                    duration,
                    output: stdout,
                    error: if stderr.is_empty() { None } else { Some(stderr) },
                })
            }
            Ok(Err(e)) => {
                Ok(TestResult {
                    name: test_name,
                    status: TestStatus::Failed,
                    duration,
                    output: String::new(),
                    error: Some(format!("Failed to execute test: {}", e)),
                })
            }
            Err(_) => {
                Ok(TestResult {
                    name: test_name,
                    status: TestStatus::Timeout,
                    duration,
                    output: String::new(),
                    error: Some("Test timed out".to_string()),
                })
            }
        }
    }

    fn generate_test_summary(&self) -> String {
        let mut passed = 0;
        let mut failed = 0;
        let mut skipped = 0;
        let mut timeout = 0;
        
        for result in self.results.iter() {
            match result.status {
                TestStatus::Passed => passed += 1,
                TestStatus::Failed => failed += 1,
                TestStatus::Skipped => skipped += 1,
                TestStatus::Timeout => timeout += 1,
            }
        }
        
        let total = passed + failed + skipped + timeout;
        
        format!(
            "{} total, {} passed, {} failed, {} skipped, {} timeout",
            total, passed, failed, skipped, timeout
        )
    }

    fn print_test_results(&self) {
        let mut results: Vec<_> = self.results.iter().map(|r| r.value().clone()).collect();
        results.sort_by(|a, b| a.name.cmp(&b.name));
        
        println!("\nTest Results:");
        println!("=============");
        
        for result in results {
            let status_symbol = match result.status {
                TestStatus::Passed => "✓",
                TestStatus::Failed => "✗",
                TestStatus::Skipped => "⊝",
                TestStatus::Timeout => "⏱",
            };
            
            let status_color = match result.status {
                TestStatus::Passed => console::Color::Green,
                TestStatus::Failed => console::Color::Red,
                TestStatus::Skipped => console::Color::Yellow,
                TestStatus::Timeout => console::Color::Magenta,
            };
            
            let styled_status = console::style(status_symbol).fg(status_color);
            
            println!(
                "{} {} ({:.2}s)",
                styled_status,
                result.name,
                result.duration.as_secs_f64()
            );
            
            if let Some(error) = &result.error {
                println!("  Error: {}", console::style(error).fg(console::Color::Red));
            }
        }
    }

    pub async fn run_coverage_analysis(&self, spec: &BuildSpec) -> Result<CoverageReport> {
        info!("Running coverage analysis");
        
        let mut cmd = Command::new("river-coverage");
        cmd.args(["--source-dirs"]);
        
        for dir in &spec.project.source_dirs {
            cmd.arg(dir);
        }
        
        cmd.args(["--test-dirs"]);
        for dir in &spec.testing.test_dirs {
            cmd.arg(dir);
        }
        
        let output = cmd.output().await
            .context("Failed to run coverage analysis")?;
        
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Coverage analysis failed: {}", stderr);
        }
        
        let coverage_data = String::from_utf8_lossy(&output.stdout);
        
        // Parse coverage data (simplified)
        let coverage_percentage = self.parse_coverage_percentage(&coverage_data)?;
        
        Ok(CoverageReport {
            percentage: coverage_percentage,
            files: HashMap::new(), // Would be populated with real coverage data
        })
    }

    fn parse_coverage_percentage(&self, coverage_data: &str) -> Result<f64> {
        // Simplified coverage parsing
        for line in coverage_data.lines() {
            if line.contains("Total coverage:") {
                if let Some(percentage_str) = line.split(':').nth(1) {
                    let percentage_str = percentage_str.trim().trim_end_matches('%');
                    return percentage_str.parse()
                        .context("Failed to parse coverage percentage");
                }
            }
        }
        
        Ok(0.0)
    }

    pub fn get_results(&self) -> Vec<TestResult> {
        self.results.iter().map(|r| r.value().clone()).collect()
    }

    pub fn clear_results(&self) {
        self.results.clear();
    }
}

#[derive(Debug)]
pub struct CoverageReport {
    pub percentage: f64,
    pub files: HashMap<String, FileCoverage>,
}

#[derive(Debug)]
pub struct FileCoverage {
    pub lines_covered: usize,
    pub lines_total: usize,
    pub percentage: f64,
}