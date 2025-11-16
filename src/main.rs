use anyhow::Result;
use clap::Parser;

pub mod cli;
pub mod core;
pub mod dsl;
pub mod engine;
pub mod io;
pub mod testing;
pub mod utils;

use cli::RiverCli;
use core::RiverCore;

#[tokio::main]
async fn main() -> Result<()> {
    let cli = RiverCli::parse();
    
    // Create core with enhanced progress manager
    let mut core = RiverCore::new().await?;
    
    // Flow-themed welcome message
    core.progress.println_info(&format!("Flow Package Manager v{}", env!("CARGO_PKG_VERSION")));
    
    match cli.run(&mut core).await {
        Ok(_) => {
            core.progress.println_success("command completed successfully");
            Ok(())
        }
        Err(e) => {
            core.progress.println_error(&format!("command failed: {}", e));
            Err(e)
        }
    }
}
