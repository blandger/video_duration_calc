use clap::Parser;
use std::path::PathBuf;
use tracing::{error, info};

use video_duration_calc::{scan_directory, VideoStats};

// ------------------------------------------------------------------ //
//  CLI arguments                                                       //
// ------------------------------------------------------------------ //
#[derive(Parser, Debug)]
#[command(
    name = "video_duration_calc",
    about = "Calculate total duration of MP4 video files in a directory",
    version
)]
struct Args {
    /// Directory to scan recursively for MP4 files
    #[arg(short, long, value_name = "DIR")]
    dir: PathBuf,
}

// ------------------------------------------------------------------ //
//  Main entry point                                                    //
// ------------------------------------------------------------------ //
fn main() {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let args = Args::parse();

    info!(dir = %args.dir.display(), "Starting video scan");

    let mut stats = VideoStats::default();

    match scan_directory(&args.dir, &mut stats) {
        Ok(()) => {
            info!(
                processed = stats.processed,
                errors = stats.errors,
                total_duration = %stats.format_duration(),
                "Scan complete"
            );

            println!("\n========================================");
            println!("Video Duration Summary");
            println!("========================================");
            println!("Files processed: {}", stats.processed);
            println!("Total duration:  {}", stats.format_duration());
            println!("Errors:          {}", stats.errors);
            println!("========================================");
        }
        Err(e) => error!("Fatal error during scan: {e}"),
    }
}