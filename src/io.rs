use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::path::Path;
use tokio::fs;
use tokio::io::AsyncReadExt;
use tracing::{debug, info};
use walkdir::WalkDir;

pub struct FileManager {
    cache: dashmap::DashMap<String, String>,
}

impl FileManager {
    pub fn new() -> Self {
        Self {
            cache: dashmap::DashMap::new(),
        }
    }

    pub async fn read_file(&self, path: &Path) -> Result<String> {
        debug!("Reading file: {}", path.display());
        
        let content = fs::read_to_string(path)
            .await
            .with_context(|| format!("Failed to read file: {}", path.display()))?;
        
        Ok(content)
    }

    pub async fn write_file(&self, path: &Path, content: &str) -> Result<()> {
        debug!("Writing file: {}", path.display());
        
        // Create parent directories if they don't exist
        if let Some(parent) = path.parent() {
            self.create_directory(parent).await?;
        }
        
        fs::write(path, content)
            .await
            .with_context(|| format!("Failed to write file: {}", path.display()))?;
        
        Ok(())
    }

    pub async fn copy_file(&self, src: &Path, dst: &Path) -> Result<()> {
        debug!("Copying file: {} -> {}", src.display(), dst.display());
        
        // Create parent directories if they don't exist
        if let Some(parent) = dst.parent() {
            self.create_directory(parent).await?;
        }
        
        fs::copy(src, dst)
            .await
            .with_context(|| format!("Failed to copy file: {} -> {}", src.display(), dst.display()))?;
        
        Ok(())
    }

    pub async fn create_directory(&self, path: &Path) -> Result<()> {
        debug!("Creating directory: {}", path.display());
        
        fs::create_dir_all(path)
            .await
            .with_context(|| format!("Failed to create directory: {}", path.display()))?;
        
        Ok(())
    }

    pub async fn file_exists(&self, path: &Path) -> Result<bool> {
        Ok(fs::metadata(path).await.is_ok())
    }

    pub async fn directory_exists(&self, path: &Path) -> Result<bool> {
        match fs::metadata(path).await {
            Ok(metadata) => Ok(metadata.is_dir()),
            Err(_) => Ok(false),
        }
    }

    pub async fn remove_file(&self, path: &Path) -> Result<()> {
        debug!("Removing file: {}", path.display());
        
        fs::remove_file(path)
            .await
            .with_context(|| format!("Failed to remove file: {}", path.display()))?;
        
        Ok(())
    }

    pub async fn remove_directory(&self, path: &Path) -> Result<()> {
        debug!("Removing directory: {}", path.display());
        
        fs::remove_dir_all(path)
            .await
            .with_context(|| format!("Failed to remove directory: {}", path.display()))?;
        
        Ok(())
    }

    pub async fn list_files(&self, dir: &Path, recursive: bool) -> Result<Vec<std::path::PathBuf>> {
        debug!("Listing files in: {} (recursive: {})", dir.display(), recursive);
        
        let mut files = Vec::new();
        
        if recursive {
            for entry in WalkDir::new(dir) {
                let entry = entry
                    .with_context(|| format!("Failed to read directory entry in: {}", dir.display()))?;
                
                if entry.file_type().is_file() {
                    files.push(entry.path().to_path_buf());
                }
            }
        } else {
            let mut entries = fs::read_dir(dir)
                .await
                .with_context(|| format!("Failed to read directory: {}", dir.display()))?;
            
            while let Some(entry) = entries.next_entry().await? {
                let metadata = entry.metadata().await?;
                if metadata.is_file() {
                    files.push(entry.path());
                }
            }
        }
        
        Ok(files)
    }

    pub async fn calculate_file_hash(&self, path: &Path) -> Result<String> {
        let cache_key = format!("hash_{}", path.display());
        
        // Check cache first
        if let Some(cached_hash) = self.cache.get(&cache_key) {
            return Ok(cached_hash.clone());
        }
        
        debug!("Calculating hash for: {}", path.display());
        
        let mut file = fs::File::open(path)
            .await
            .with_context(|| format!("Failed to open file for hashing: {}", path.display()))?;
        
        let mut hasher = Sha256::new();
        let mut buffer = vec![0; 8192]; // 8KB buffer
        
        loop {
            let bytes_read = file.read(&mut buffer).await?;
            if bytes_read == 0 {
                break;
            }
            hasher.update(&buffer[..bytes_read]);
        }
        
        let hash = format!("{:x}", hasher.finalize());
        
        // Cache the result
        self.cache.insert(cache_key, hash.clone());
        
        Ok(hash)
    }

    pub async fn get_file_size(&self, path: &Path) -> Result<u64> {
        let metadata = fs::metadata(path)
            .await
            .with_context(|| format!("Failed to get metadata for: {}", path.display()))?;
        
        Ok(metadata.len())
    }

    pub async fn get_file_modified_time(&self, path: &Path) -> Result<std::time::SystemTime> {
        let metadata = fs::metadata(path)
            .await
            .with_context(|| format!("Failed to get metadata for: {}", path.display()))?;
        
        metadata.modified()
            .with_context(|| format!("Failed to get modified time for: {}", path.display()))
    }

    pub async fn find_files_by_pattern(&self, dir: &Path, pattern: &str) -> Result<Vec<std::path::PathBuf>> {
        debug!("Finding files matching pattern '{}' in: {}", pattern, dir.display());
        
        let mut matching_files = Vec::new();
        
        for entry in WalkDir::new(dir) {
            let entry = entry
                .with_context(|| format!("Failed to read directory entry in: {}", dir.display()))?;
            
            if entry.file_type().is_file() {
                if let Some(file_name) = entry.file_name().to_str() {
                    if self.matches_pattern(file_name, pattern) {
                        matching_files.push(entry.path().to_path_buf());
                    }
                }
            }
        }
        
        Ok(matching_files)
    }

    fn matches_pattern(&self, filename: &str, pattern: &str) -> bool {
        // Simple glob-like pattern matching
        if pattern.contains('*') {
            let parts: Vec<&str> = pattern.split('*').collect();
            if parts.len() == 2 {
                let prefix = parts[0];
                let suffix = parts[1];
                return filename.starts_with(prefix) && filename.ends_with(suffix);
            }
        }
        
        filename == pattern
    }

    pub async fn create_temp_file(&self, prefix: &str, suffix: &str) -> Result<std::path::PathBuf> {
        let temp_dir = std::env::temp_dir();
        let temp_name = format!("{}_{}{}", prefix, uuid::Uuid::new_v4(), suffix);
        let temp_path = temp_dir.join(temp_name);
        
        // Create empty file
        fs::File::create(&temp_path)
            .await
            .with_context(|| format!("Failed to create temp file: {}", temp_path.display()))?;
        
        Ok(temp_path)
    }

    pub async fn sync_directories(&self, src: &Path, dst: &Path) -> Result<()> {
        info!("Syncing directories: {} -> {}", src.display(), dst.display());
        
        self.create_directory(dst).await?;
        
        let src_files = self.list_files(src, true).await?;
        
        for src_file in src_files {
            let relative_path = src_file.strip_prefix(src)
                .with_context(|| format!("Failed to get relative path for: {}", src_file.display()))?;
            
            let dst_file = dst.join(relative_path);
            
            // Check if file needs to be copied (different hash or doesn't exist)
            let should_copy = if self.file_exists(&dst_file).await? {
                let src_hash = self.calculate_file_hash(&src_file).await?;
                let dst_hash = self.calculate_file_hash(&dst_file).await?;
                src_hash != dst_hash
            } else {
                true
            };
            
            if should_copy {
                self.copy_file(&src_file, &dst_file).await?;
                debug!("Synced: {} -> {}", src_file.display(), dst_file.display());
            }
        }
        
        Ok(())
    }

    pub fn clear_cache(&self) {
        self.cache.clear();
    }
}