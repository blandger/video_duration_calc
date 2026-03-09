use clap::Parser;
use std::path::PathBuf;
use tracing::{error, info};

use video_duration_calc::{scan_directory, MediaStats};

// ------------------------------------------------------------------ //
//  CLI arguments                                                       //
// ------------------------------------------------------------------ //
#[derive(Parser, Debug)]
#[command(
    name = "video_duration_calc",
    about = "Calculate total duration of audio + video files in a directory",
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

    info!(dir = %args.dir.display(), "Starting media scan");

    let mut stats = MediaStats::default();

    match scan_directory(&args.dir, &mut stats) {
        Ok(()) => {
            info!(
                total_files = stats.total_processed(),
                video_files = stats.video_processed,
                audio_files = stats.audio_processed,
                errors = stats.errors,
                "Scan complete"
            );

            println!("\n========================================");
            println!("Media Duration Summary");
            println!("========================================");
            println!("Video files: {} ({})",
                     stats.video_processed,
                     MediaStats::format_duration(&stats.video_duration));
            println!("Audio files: {} ({})",
                     stats.audio_processed,
                     MediaStats::format_duration(&stats.audio_duration));
            println!("----------------------------------------");
            println!("Total files: {}", stats.total_processed());
            println!("Total duration: {}", MediaStats::format_duration(&stats.total_duration()));
            println!("Errors: {}", stats.errors);
            println!("========================================");
        }
        Err(e) => error!("Fatal error during scan: {e}"),
    }
}