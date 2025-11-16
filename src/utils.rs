use indicatif::{ProgressBar, ProgressStyle, MultiProgress};
use std::sync::Arc;
use std::time::Duration;
use console::{style, Emoji};

// Flow-themed emojis and styling
static FLOWING: Emoji<'_, '_> = Emoji("🌊", "~");
static SPARKLE: Emoji<'_, '_> = Emoji("✨", "*");
static GEAR: Emoji<'_, '_> = Emoji("⚙️", ">");
static PACKAGE: Emoji<'_, '_> = Emoji("📦", "[]");
static ROCKET: Emoji<'_, '_> = Emoji("🚀", "^");

pub struct ProgressManager {
    multi_progress: Arc<MultiProgress>,
}

impl ProgressManager {
    pub fn new() -> Self {
        Self {
            multi_progress: Arc::new(MultiProgress::new()),
        }
    }

    pub fn create_progress_bar(&self, length: u64, message: &str) -> ProgressBar {
        let pb = self.multi_progress.add(ProgressBar::new(length));
        
        pb.set_style(
            ProgressStyle::default_bar()
                .template(&format!("{} {{spinner:.bright.blue}} [{{elapsed_precise}}] [{{bar:40.bright.cyan/blue}}] {{pos}}/{{len}} {{msg}}", FLOWING))
                .unwrap()
                .progress_chars("█▉▊▋▌▍▎▏ ")
        );
        
        pb.set_message(style(message).cyan().to_string());
        pb.enable_steady_tick(Duration::from_millis(120));
        
        pb
    }

    pub fn create_spinner(&self, message: &str) -> ProgressBar {
        let pb = self.multi_progress.add(ProgressBar::new_spinner());
        
        pb.set_style(
            ProgressStyle::default_spinner()
                .template(&format!("{} {{spinner:.bright.blue}} {{msg}}", GEAR))
                .unwrap()
                .tick_strings(&[
                    "◐ ", "◓ ", "◑ ", "◒ ", "◐ ", "◓ ", "◑ ", "◒ "
                ])
        );
        
        pb.set_message(style(message).cyan().to_string());
        pb.enable_steady_tick(Duration::from_millis(80));
        
        pb
    }

    pub fn create_byte_progress_bar(&self, length: u64, message: &str) -> ProgressBar {
        let pb = self.multi_progress.add(ProgressBar::new(length));
        
        pb.set_style(
            ProgressStyle::default_bar()
                .template(&format!("{} {{spinner:.bright.blue}} [{{elapsed_precise}}] [{{bar:40.bright.cyan/blue}}] {{bytes}}/{{total_bytes}} {{msg}}", PACKAGE))
                .unwrap()
                .progress_chars("█▉▊▋▌▍▎▏ ")
        );
        
        pb.set_message(style(message).cyan().to_string());
        pb.enable_steady_tick(Duration::from_millis(100));
        
        pb
    }

    pub fn create_compilation_spinner(&self, message: &str) -> ProgressBar {
        let pb = self.multi_progress.add(ProgressBar::new_spinner());
        
        pb.set_style(
            ProgressStyle::default_spinner()
                .template(&format!("{} {{spinner:.bright.yellow}} {{msg}}", SPARKLE))
                .unwrap()
                .tick_strings(&[
                    "⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"
                ])
        );
        
        pb.set_message(style(message).yellow().to_string());
        pb.enable_steady_tick(Duration::from_millis(80));
        
        pb
    }

    pub fn create_install_spinner(&self, message: &str) -> ProgressBar {
        let pb = self.multi_progress.add(ProgressBar::new_spinner());
        
        pb.set_style(
            ProgressStyle::default_spinner()
                .template(&format!("{} {{spinner:.bright.green}} {{msg}}", ROCKET))
                .unwrap()
                .tick_strings(&[
                    "▁▁▁", "▂▁▁", "▃▂▁", "▄▃▂", "▅▄▃", "▆▅▄", "▇▆▅", "█▇▆", "▇▆▅", "▆▅▄", "▅▄▃", "▄▃▂", "▃▂▁", "▂▁▁", "▁▁▁"
                ])
        );
        
        pb.set_message(style(message).green().to_string());
        pb.enable_steady_tick(Duration::from_millis(120));
        
        pb
    }

    pub fn println(&self, message: &str) {
        let styled_message = style(message).dim().to_string();
        self.multi_progress.println(styled_message).unwrap_or_else(|_| {
            println!("{}", message);
        });
    }

    pub fn println_info(&self, message: &str) {
        let styled_message = format!("{} {}", 
            style("info:").bright().blue().bold(), 
            style(message).bright()
        );
        self.multi_progress.println(styled_message).unwrap_or_else(|_| {
            println!("info: {}", message);
        });
    }

    pub fn println_success(&self, message: &str) {
        let styled_message = format!("{} {} {}", 
            SPARKLE,
            style("Finished").bright().green().bold(), 
            style(message).bright()
        );
        self.multi_progress.println(styled_message).unwrap_or_else(|_| {
            println!("Finished {}", message);
        });
    }

    pub fn println_error(&self, message: &str) {
        let styled_message = format!("{} {}", 
            style("error:").bright().red().bold(),
            style(message).bright().red()
        );
        self.multi_progress.println(styled_message).unwrap_or_else(|_| {
            println!("error: {}", message);
        });
    }

    pub fn println_warning(&self, message: &str) {
        let styled_message = format!("{} {}", 
            style("warning:").bright().yellow().bold(),
            style(message).bright().yellow()
        );
        self.multi_progress.println(styled_message).unwrap_or_else(|_| {
            println!("warning: {}", message);
        });
    }

    pub fn suspend<F, R>(&self, f: F) -> R
    where
        F: FnOnce() -> R,
    {
        self.multi_progress.suspend(f)
    }
}

pub mod cache {
    use arc_swap::ArcSwap;
    use std::collections::HashMap;
    use std::sync::Arc;
    use std::time::{Duration, SystemTime};

    #[derive(Clone)]
    pub struct CacheEntry<T> {
        pub value: T,
        pub timestamp: SystemTime,
        pub ttl: Duration,
    }

    pub struct Cache<T> {
        data: Arc<ArcSwap<HashMap<String, CacheEntry<T>>>>,
    }

    impl<T: Clone> Cache<T> {
        pub fn new() -> Self {
            Self {
                data: Arc::new(ArcSwap::from_pointee(HashMap::new())),
            }
        }

        pub fn get(&self, key: &str) -> Option<T> {
            let cache = self.data.load();
            
            if let Some(entry) = cache.get(key) {
                if entry.timestamp.elapsed().unwrap_or(Duration::MAX) < entry.ttl {
                    return Some(entry.value.clone());
                }
            }
            
            None
        }

        pub fn set(&self, key: String, value: T, ttl: Duration) {
            let mut cache = (**self.data.load()).clone();
            cache.insert(key, CacheEntry {
                value,
                timestamp: SystemTime::now(),
                ttl,
            });
            self.data.store(Arc::new(cache));
        }

        pub fn remove(&self, key: &str) {
            let mut cache = (**self.data.load()).clone();
            cache.remove(key);
            self.data.store(Arc::new(cache));
        }

        pub fn clear(&self) {
            self.data.store(Arc::new(HashMap::new()));
        }

        pub fn cleanup_expired(&self) {
            let mut cache = (**self.data.load()).clone();
            let now = SystemTime::now();
            
            cache.retain(|_, entry| {
                now.duration_since(entry.timestamp).unwrap_or(Duration::MAX) < entry.ttl
            });
            
            self.data.store(Arc::new(cache));
        }
    }
}

pub mod performance {
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    pub struct PerformanceTracker {
        metrics: Arc<dashmap::DashMap<String, Metric>>,
    }

    #[derive(Debug)]
    pub struct Metric {
        pub count: AtomicU64,
        pub total_duration: AtomicU64,
        pub min_duration: AtomicU64,
        pub max_duration: AtomicU64,
    }

    impl PerformanceTracker {
        pub fn new() -> Self {
            Self {
                metrics: Arc::new(dashmap::DashMap::new()),
            }
        }

        pub fn start_timer(&self, name: &str) -> Timer {
            Timer {
                name: name.to_string(),
                start: Instant::now(),
                tracker: self.metrics.clone(),
            }
        }

        pub fn get_metrics(&self) -> HashMap<String, MetricSummary> {
            let mut result = HashMap::new();
            
            for entry in self.metrics.iter() {
                let metric = entry.value();
                let count = metric.count.load(Ordering::Relaxed);
                
                if count > 0 {
                    let total = metric.total_duration.load(Ordering::Relaxed);
                    let min = metric.min_duration.load(Ordering::Relaxed);
                    let max = metric.max_duration.load(Ordering::Relaxed);
                    
                    result.insert(entry.key().clone(), MetricSummary {
                        count,
                        total_duration: Duration::from_nanos(total),
                        average_duration: Duration::from_nanos(total / count),
                        min_duration: Duration::from_nanos(min),
                        max_duration: Duration::from_nanos(max),
                    });
                }
            }
            
            result
        }

        pub fn print_metrics(&self) {
            let metrics = self.get_metrics();
            
            if metrics.is_empty() {
                println!("No performance metrics available");
                return;
            }
            
            println!("\nPerformance Metrics:");
            println!("==================");
            
            for (name, summary) in metrics {
                println!(
                    "{}: {} calls, avg: {:.2}ms, min: {:.2}ms, max: {:.2}ms, total: {:.2}ms",
                    name,
                    summary.count,
                    summary.average_duration.as_secs_f64() * 1000.0,
                    summary.min_duration.as_secs_f64() * 1000.0,
                    summary.max_duration.as_secs_f64() * 1000.0,
                    summary.total_duration.as_secs_f64() * 1000.0,
                );
            }
        }

        pub fn clear(&self) {
            self.metrics.clear();
        }
    }

    pub struct Timer {
        name: String,
        start: Instant,
        tracker: Arc<dashmap::DashMap<String, Metric>>,
    }

    impl Drop for Timer {
        fn drop(&mut self) {
            let duration = self.start.elapsed();
            let duration_nanos = duration.as_nanos() as u64;
            
            let metric = self.tracker.entry(self.name.clone()).or_insert_with(|| Metric {
                count: AtomicU64::new(0),
                total_duration: AtomicU64::new(0),
                min_duration: AtomicU64::new(u64::MAX),
                max_duration: AtomicU64::new(0),
            });
            
            metric.count.fetch_add(1, Ordering::Relaxed);
            metric.total_duration.fetch_add(duration_nanos, Ordering::Relaxed);
            
            // Update min
            let mut current_min = metric.min_duration.load(Ordering::Relaxed);
            while duration_nanos < current_min {
                match metric.min_duration.compare_exchange_weak(
                    current_min,
                    duration_nanos,
                    Ordering::Relaxed,
                    Ordering::Relaxed,
                ) {
                    Ok(_) => break,
                    Err(new_min) => current_min = new_min,
                }
            }
            
            // Update max
            let mut current_max = metric.max_duration.load(Ordering::Relaxed);
            while duration_nanos > current_max {
                match metric.max_duration.compare_exchange_weak(
                    current_max,
                    duration_nanos,
                    Ordering::Relaxed,
                    Ordering::Relaxed,
                ) {
                    Ok(_) => break,
                    Err(new_max) => current_max = new_max,
                }
            }
        }
    }

    #[derive(Debug)]
    pub struct MetricSummary {
        pub count: u64,
        pub total_duration: Duration,
        pub average_duration: Duration,
        pub min_duration: Duration,
        pub max_duration: Duration,
    }
}

pub mod config {
    use anyhow::Result;
    use serde::{Deserialize, Serialize};
    use std::path::Path;

    #[derive(Debug, Serialize, Deserialize)]
    pub struct RiverConfig {
        pub registry: RegistryConfig,
        pub build: BuildConfig,
        pub cache: CacheConfig,
        pub performance: PerformanceConfig,
    }

    #[derive(Debug, Serialize, Deserialize)]
    pub struct RegistryConfig {
        pub default_url: String,
        pub timeout: u64,
        pub retry_count: u32,
    }

    #[derive(Debug, Serialize, Deserialize)]
    pub struct BuildConfig {
        pub parallel_jobs: Option<usize>,
        pub optimization_level: String,
        pub debug_symbols: bool,
    }

    #[derive(Debug, Serialize, Deserialize)]
    pub struct CacheConfig {
        pub enabled: bool,
        pub max_size_mb: u64,
        pub ttl_seconds: u64,
    }

    #[derive(Debug, Serialize, Deserialize)]
    pub struct PerformanceConfig {
        pub enable_profiling: bool,
        pub memory_limit_mb: Option<u64>,
    }

    impl Default for RiverConfig {
        fn default() -> Self {
            Self {
                registry: RegistryConfig {
                    default_url: "https://registry.river-lang.org".to_string(),
                    timeout: 30,
                    retry_count: 3,
                },
                build: BuildConfig {
                    parallel_jobs: None,
                    optimization_level: "1".to_string(),
                    debug_symbols: true,
                },
                cache: CacheConfig {
                    enabled: true,
                    max_size_mb: 1024,
                    ttl_seconds: 3600,
                },
                performance: PerformanceConfig {
                    enable_profiling: false,
                    memory_limit_mb: None,
                },
            }
        }
    }

    impl RiverConfig {
        pub async fn load_from_file(path: &Path) -> Result<Self> {
            let content = tokio::fs::read_to_string(path).await?;
            let config: RiverConfig = serde_json::from_str(&content)?;
            Ok(config)
        }

        pub async fn save_to_file(&self, path: &Path) -> Result<()> {
            let content = serde_json::to_string_pretty(self)?;
            
            if let Some(parent) = path.parent() {
                tokio::fs::create_dir_all(parent).await?;
            }
            
            tokio::fs::write(path, content).await?;
            Ok(())
        }

        pub fn load_from_env() -> Self {
            let mut config = Self::default();
            
            if let Ok(url) = std::env::var("RIVER_REGISTRY_URL") {
                config.registry.default_url = url;
            }
            
            if let Ok(jobs) = std::env::var("RIVER_PARALLEL_JOBS") {
                if let Ok(n) = jobs.parse() {
                    config.build.parallel_jobs = Some(n);
                }
            }
            
            config
        }
    }
}