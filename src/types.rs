use std::time::Duration;

/// Type of media file detected
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaType {
    Video,
    Audio,
}

/// Statistics collected during directory scan
#[derive(Default, Debug)]
pub struct MediaStats {
    /// Total number of MP4 files processed
    pub video_processed: usize,

    /// Total number of audio files processed
    pub audio_processed: usize,

    /// Total duration across all videos
    pub video_duration: Duration,

    /// Total duration across all audio files
    pub audio_duration: Duration,

    /// Number of files that couldn't be read
    pub errors: usize,
}

impl MediaStats {
    /// Format total duration as "X hours Y minutes"
    pub fn format_duration(duration: &Duration) -> String {
        let total_seconds = duration.as_secs();
        let hours = total_seconds / 3600;
        let minutes = (total_seconds % 3600) / 60;
        let seconds = total_seconds % 60;

        if hours > 0 {
            format!("{} hours {} minutes {} seconds", hours, minutes, seconds)
        } else if minutes > 0 {
            format!("{} minutes {} seconds", minutes, seconds)
        } else {
            format!("{} seconds", seconds)
        }
    }

    /// Get total processed files (video + audio)
    pub fn total_processed(&self) -> usize {
        self.video_processed + self.audio_processed
    }

    /// Get combined total duration (video + audio)
    pub fn total_duration(&self) -> Duration {
        self.video_duration + self.audio_duration
    }
}