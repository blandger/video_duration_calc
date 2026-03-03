use std::time::Duration;

/// Statistics collected during directory scan
#[derive(Default, Debug)]
pub struct VideoStats {
    /// Total number of MP4 files processed
    pub processed: usize,

    /// Total duration across all videos
    pub total_duration: Duration,

    /// Number of files that couldn't be read
    pub errors: usize,
}

impl VideoStats {
    /// Format total duration as "X hours Y minutes"
    pub fn format_duration(&self) -> String {
        let total_seconds = self.total_duration.as_secs();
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
}