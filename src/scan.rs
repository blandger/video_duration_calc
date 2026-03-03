use std::path::PathBuf;
use std::time::Duration;
use tracing::{debug, error, info};
use crate::types::VideoStats;

/// Recursively scan directory for MP4 files and sum their durations
pub fn scan_directory(dir: &PathBuf, stats: &mut VideoStats) -> Result<(), std::io::Error> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();

        // Recurse into subdirectories
        if path.is_dir() {
            debug!(dir = %path.display(), "Scanning subfolder");
            scan_directory(&path, stats)?;
            continue;
        }

        if !path.is_file() {
            continue;
        }

        // Check if file is MP4 by extension
        if !is_mp4_file(&path) {
            continue;
        }

        // Process single MP4 file
        process_video_file(&path, stats);
    }

    Ok(())
}

/// Check if file has MP4 extension
fn is_mp4_file(path: &PathBuf) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("mp4"))
        .unwrap_or(false)
}

/// Extract duration from a single MP4 file and add to stats
fn process_video_file(path: &PathBuf, stats: &mut VideoStats) {
    info!(file = %path.display(), "Processing video file");

    // Open and parse MP4 file
    let file = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(e) => {
            error!(file = %path.display(), error = %e, "Failed to open file");
            stats.errors += 1;
            return;
        }
    };

    let size = match file.metadata() {
        Ok(m) => m.len(),
        Err(e) => {
            error!(file = %path.display(), error = %e, "Failed to read file metadata");
            stats.errors += 1;
            return;
        }
    };

    let reader = std::io::BufReader::new(file);

    // Parse MP4 structure
    let mp4_reader = match mp4::Mp4Reader::read_header(reader, size) {
        Ok(r) => r,
        Err(e) => {
            error!(file = %path.display(), error = %e, "Failed to parse MP4 file");
            stats.errors += 1;
            return;
        }
    };

    // Extract duration (stored in milliseconds in MP4)
    let duration_ms = mp4_reader.duration().as_millis();
    let duration = Duration::from_millis(duration_ms as u64);

    info!(
        // file = %path.display(),
        duration = %format_duration(&duration),
        "Video duration extracted"
    );

    stats.processed += 1;
    stats.total_duration += duration;
}

/// Format duration as human-readable string
fn format_duration(duration: &Duration) -> String {
    let total_seconds = duration.as_secs();
    let hours = total_seconds / 3600;
    let minutes = (total_seconds % 3600) / 60;
    let seconds = total_seconds % 60;

    if hours > 0 {
        format!("{}h {}m {}s", hours, minutes, seconds)
    } else if minutes > 0 {
        format!("{}m {}s", minutes, seconds)
    } else {
        format!("{}s", seconds)
    }
}