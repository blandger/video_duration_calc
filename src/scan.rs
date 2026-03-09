use crate::types::{MediaStats, MediaType};
use lofty::file::AudioFile;
use lofty::probe::Probe;
use std::path::PathBuf;
use std::time::Duration;
use tracing::{debug, error, info};

/// Recursively scan directory for MP4 files and sum their durations
pub fn scan_directory(dir: &PathBuf, stats: &mut MediaStats) -> Result<(), std::io::Error> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();

        // Recurse into subdirectories
        if path.is_dir() {
            debug!(dir = %path.display(), "Scanning subfolder");
            scan_directory(&path, stats)?;
            continue;
        }

        // Determine file type and process accordingly
        match get_media_type(&path) {
            Some(MediaType::Video) => process_video_file(&path, stats),
            Some(MediaType::Audio) => process_audio_file(&path, stats),
            None => {
                // Not a media file, skip silently
                debug!(file = %path.display(), "Skipping non-media file");
            }
        }
    }

    Ok(())
}

/// Determine if file is a supported media type
fn get_media_type(path: &PathBuf) -> Option<MediaType> {
    let ext = path.extension()?.to_str()?.to_lowercase();

    match ext.as_str() {
        // Video formats
        "mp4" | "m4v" | "mov" | "avi" | "mkv" | "webm" | "flv" | "wmv" => Some(MediaType::Video),

        // Audio formats (comprehensive list)
        "mp3" | "flac" | "wav" | "ogg" | "opus" | "m4a" | "aac" | "wma" | "ape" | "aiff"
        | "aif" | "alac" | "oga" | "spx" => Some(MediaType::Audio),

        _ => None,
    }
}

/// Extract duration from a single video file and add to stats
fn process_video_file(path: &PathBuf, stats: &mut MediaStats) {
    info!(file = %path.display(), "Processing video file");

    // Currently only MP4 is supported via mp4 crate
    // For other formats (AVI, MKV, etc.), would need different libraries
    if !path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("mp4"))
        .unwrap_or(false)
    {
        error!(file = %path.display(), "Only MP4 video format is currently supported");
        stats.errors += 1;
        return;
    }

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
        file = %path.display(),
        duration = %format_duration(&duration),
        "Video duration extracted"
    );

    stats.video_processed += 1;
    stats.video_duration += duration;
}

/// Extract duration from a single audio file and add to stats
fn process_audio_file(path: &PathBuf, stats: &mut MediaStats) {
    info!(file = %path.display(), "Processing audio file");

    // Use lofty to read audio metadata (supports MP3, FLAC, WAV, OGG, etc.)
    let tagged_file = match Probe::open(path).and_then(|p| p.read()) {
        Ok(tf) => tf,
        Err(e) => {
            error!(file = %path.display(), error = %e, "Failed to read audio file");
            stats.errors += 1;
            return;
        }
    };

    // Extract audio properties (duration)
    let properties = tagged_file.properties();
    let duration = properties.duration();

    info!(
        file = %path.display(),
        duration = %format_duration(&duration),
        "Audio duration extracted"
    );

    stats.audio_processed += 1;
    stats.audio_duration += duration;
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
