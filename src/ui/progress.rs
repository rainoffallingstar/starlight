//! Progress indicators and loading animations

use std::io::{self, Write};
use std::thread;
use std::time::{Duration, Instant};
use super::colors::*;
use super::formatting::*;

/// Progress indicator types
#[derive(Debug, Clone)]
pub enum ProgressStyle {
    Spinner,
    Bar,
    Dots,
    Pulse,
}

/// Progress indicator for long-running operations
pub struct ProgressIndicator {
    style: ProgressStyle,
    message: String,
    width: usize,
    start_time: Option<Instant>,
    is_running: bool,
}

impl ProgressIndicator {
    /// Create a new progress indicator
    pub fn new(style: ProgressStyle, message: &str) -> Self {
        Self {
            style,
            message: message.to_string(),
            width: 40,
            start_time: None,
            is_running: false,
        }
    }

    /// Set the width for progress bars
    pub fn width(mut self, width: usize) -> Self {
        self.width = width;
        self
    }

    /// Start the progress indicator
    pub fn start(&mut self) {
        self.start_time = Some(Instant::now());
        self.is_running = true;

        print!("{}", self.render_frame(0));
        io::stdout().flush().ok();
    }

    /// Update the progress indicator
    pub fn update(&mut self, current: usize, total: usize) {
        if !self.is_running {
            return;
        }

        // Move cursor to beginning of line
        print!("\r");
        print!("{}", self.render_progress(current, total));
        io::stdout().flush().ok();
    }

    /// Finish the progress indicator
    pub fn finish(&mut self) {
        if !self.is_running {
            return;
        }

        self.is_running = false;

        // Show completion
        print!("\r");
        print!("{}", self.render_completion());
        print!("\n");
        io::stdout().flush().ok();
    }

    /// Render a spinner frame
    fn render_frame(&self, frame: usize) -> String {
        match self.style {
            ProgressStyle::Spinner => {
                format!("{} {} {} ",
                    spinner_frame(frame),
                    muted("Processing..."),
                    self.message
                )
            }
            ProgressStyle::Dots => {
                let dots = ".   ".repeat(frame % 4);
                format!("{} {} {}", dots, muted("Loading"), self.message)
            }
            ProgressStyle::Pulse => {
                let chars = ["◐", "◑", "◒", "◓", "◔", "◕", "◖", "◗", "◘", "○"];
                format!("{} {} {}",
                    chars[frame % chars.len()],
                    muted("Thinking..."),
                    self.message
                )
            }
            _ => format!("{} {}", muted("Processing..."), self.message),
        }
    }

    /// Render progress with percentage
    fn render_progress(&self, current: usize, total: usize) -> String {
        if total == 0 {
            return format!("{} {} {}",
                spinner_frame(0),
                muted("Processing..."),
                self.message
            );
        }

        let percentage = (current * 100) / total;
        let bar = progress_bar(current, total, self.width);
        let time_elapsed = self.start_time
            .map(|start| start.elapsed().as_secs())
            .unwrap_or(0);

        format!("{} {}% {} {} ({:02}s)",
            bar,
            percentage,
            muted("completed"),
            self.message,
            time_elapsed
        )
    }

    /// Render completion message
    fn render_completion(&self) -> String {
        let time_elapsed = self.start_time
            .map(|start| start.elapsed().as_secs())
            .unwrap_or(0);

        format!("{} ✓ {} {} ({:02}s)",
            success(status::SUCCESS),
            success("Completed"),
            self.message,
            time_elapsed
        )
    }
}

impl Drop for ProgressIndicator {
    fn drop(&mut self) {
        if self.is_running {
            self.finish();
        }
    }
}

/// Simple loading spinner that can be used inline
pub fn spinner(message: &str) -> ProgressIndicator {
    ProgressIndicator::new(ProgressStyle::Spinner, message)
}

/// Progress bar for file operations
pub fn progress_bar(current: usize, total: usize, width: usize) -> String {
    if total == 0 {
        return muted(&"─".repeat(width));
    }

    let percentage = (current * 100) / total;
    let filled = (current * width) / total;
    let empty = width - filled;

    format!(
        "[{}{}]",
        secondary(&"█".repeat(filled)),
        muted(&"░".repeat(empty))
    )
}

/// Animated loading dots
pub fn loading_dots(message: &str) -> String {
    let frames = ["⠋", "⠙", "⠹", "⠸", "⠼"];
    let current_frame = (std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() % frames.len() as u64) as usize;

    format!("{} {} {}",
        frames[current_frame],
        muted("Loading"),
        message
    )
}

/// Download progress indicator
pub fn download_progress(downloaded: usize, total: usize, speed: f64) -> String {
    if total == 0 {
        return "Download starting...".to_string();
    }

    let percentage = (downloaded * 100) / total;
    let bar = progress_bar(downloaded, total, 30);
    let speed_str = if speed > 0.0 {
        format!("{:.1} MB/s", speed / 1_000_000.0)
    } else {
        "calculating...".to_string()
    };

    format!("{} {}% ({}) {} {} KB/KB",
        bar,
        percentage,
        speed_str,
        muted("Downloaded:"),
        downloaded,
        total
    )
}

/// Show thinking animation during API calls
pub fn thinking() -> ProgressIndicator {
    ProgressIndicator::new(ProgressStyle::Pulse, "Thinking...")
}

/// Show processing animation
pub fn processing(message: &str) -> ProgressIndicator {
    ProgressIndicator::new(ProgressStyle::Spinner, message)
}

/// Utility to run an operation with a progress indicator
pub async fn with_progress<F, T>(
    message: &str,
    operation: F,
) -> Result<T, Box<dyn std::error::Error>>
where
    F: FnOnce() -> Result<T, Box<dyn std::error::Error>>,
{
    let mut progress = processing(message);
    progress.start();

    let result = operation();

    progress.finish();
    result
}

/// Progress tracker for streaming responses
pub struct StreamingProgress {
    total_chars: usize,
    received_chars: usize,
    start_time: Instant,
}

impl StreamingProgress {
    pub fn new(total_chars: usize) -> Self {
        Self {
            total_chars,
            received_chars: 0,
            start_time: Instant::now(),
        }
    }

    pub fn update(&mut self, chars: usize) {
        self.received_chars += chars;
    }

    pub fn render(&self) -> String {
        let percentage = if self.total_chars > 0 {
            (self.received_chars * 100) / self.total_chars
        } else {
            0
        };

        let elapsed = self.start_time.elapsed().as_secs_f32();
        let speed = if elapsed > 0.0 {
            self.received_chars as f32 / elapsed
        } else {
            0.0
        };

        let speed_str = if speed > 0.0 {
            format!("({:.0} chars/s)", speed)
        } else {
            "".to_string()
        };

        format!("{} {}% {} {} chars/{} {}",
            progress_bar(self.received_chars, self.total_chars, 30),
            percentage,
            speed_str,
            muted("Streamed:"),
            self.received_chars,
            self.total_chars
        )
    }
}

impl Default for StreamingProgress {
    fn default() -> Self {
        Self::new(0)
    }
}