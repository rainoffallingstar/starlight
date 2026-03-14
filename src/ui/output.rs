//! Enhanced terminal output utilities

use std::io::{self, Write};
use super::colors::*;
use super::formatting::*;
use super::progress::{ProgressIndicator, ProgressStyle};

/// Output utility for formatted terminal display
pub struct Output {
    use_color: bool,
}

impl Output {
    pub fn new() -> Self {
        Self {
            use_color: supports_color(),
        }
    }

    /// Print success message with checkmark
    pub fn success(&self, message: &str) -> std::io::Result<()> {
        if self.use_color {
            println!("{} {}", success(status::SUCCESS), message);
        } else {
            println!("✓ {}", message);
        }
        Ok(())
    }

    /// Print error message with X
    pub fn error(&self, message: &str) -> std::io::Result<()> {
        if self.use_color {
            eprintln!("{} {}", error(status::ERROR), message);
        } else {
            eprintln!("✗ {}", message);
        }
        Ok(())
    }

    /// Print warning message
    pub fn warning(&self, message: &str) -> std::io::Result<()> {
        if self.use_color {
            println!("{} {}", warning(status::WARNING), message);
        } else {
            println!("⚠ {}", message);
        }
        Ok(())
    }

    /// Print info message
    pub fn info(&self, message: &str) -> std::io::Result<()> {
        if self.use_color {
            println!("{} {}", info(status::INFO), message);
        } else {
            println!("ℹ {}", message);
        }
        Ok(())
    }

    /// Print highlighted message
    pub fn highlight(&self, message: &str) -> std::io::Result<()> {
        if self.use_color {
            println!("{}", highlight(message));
        } else {
            println!("{}", message);
        }
        Ok(())
    }

    /// Print muted message
    pub fn muted(&self, message: &str) -> std::io::Result<()> {
        if self.use_color {
            println!("{}", muted(message));
        } else {
            println!("{}", message);
        }
        Ok(())
    }

    /// Print user message in chat format
    pub fn user_message(&self, content: &str) -> std::io::Result<()> {
        print!("{}", user_message(content));
        Ok(())
    }

    /// Print assistant message in chat format
    pub fn assistant_message(&self, content: &str) -> std::io::Result<()> {
        print!("{}", assistant_message(content));
        Ok(())
    }

    /// Print system message in chat format
    pub fn system_message(&self, content: &str) -> std::io::Result<()> {
        print!("{}", system_message(content));
        Ok(())
    }

    /// Print header section
    pub fn header(&self, title: &str, icon: Option<&str>) -> std::io::Result<()> {
        print!("{}", header(title, icon));
        Ok(())
    }

    /// Print footer section
    pub fn footer(&self, text: &str) -> std::io::Result<()> {
        print!("{}", footer(text));
        Ok(())
    }

    /// Print section header
    pub fn section(&self, title: &str, icon: Option<&str>) -> std::io::Result<()> {
        print!("{}", section_header(title, icon));
        Ok(())
    }

    /// Print separator
    pub fn separator(&self) -> std::io::Result<()> {
        println!("{}", separator());
        Ok(())
    }

    /// Print bordered box
    pub fn box_print(&self, content: &str, use_double: bool) -> std::io::Result<()> {
        println!("{}", bordered_box(content, use_double));
        Ok(())
    }

    /// Print key-value pair
    pub fn kv_pair(&self, key: &str, value: &str) -> std::io::Result<()> {
        println!("{}", kv_pair(key, value));
        Ok(())
    }

    /// Print list item with bullet
    pub fn list_item(&self, text: &str, indent: usize) -> std::io::Result<()> {
        println!("{}", list_item(text, indent));
        Ok(())
    }

    /// Print with timestamp
    pub fn with_timestamp(&self, message: &str) -> std::io::Result<()> {
        println!("{}", with_timestamp(message));
        Ok(())
    }
}

impl Default for Output {
    fn default() -> Self {
        Self::new()
    }
}

/// Global output instance
static mut GLOBAL_OUTPUT: Option<Output> = None;

/// Get or create global output instance
pub fn global() -> &'static mut Output {
    unsafe {
        if GLOBAL_OUTPUT.is_none() {
            GLOBAL_OUTPUT = Some(Output::new());
        }
        GLOBAL_OUTPUT.as_mut().unwrap()
    }
}

/// Convenience functions using global output
pub fn success(message: &str) -> std::io::Result<()> {
    global().success(message)
}

pub fn error(message: &str) -> std::io::Result<()> {
    global().error(message)
}

pub fn warning(message: &str) -> std::io::Result<()> {
    global().warning(message)
}

pub fn info(message: &str) -> std::io::Result<()> {
    global().info(message)
}

pub fn highlight(message: &str) -> std::io::Result<()> {
    global().highlight(message)
}

pub fn muted(message: &str) -> std::io::Result<()> {
    global().muted(message)
}

pub fn separator() -> std::io::Result<()> {
    global().separator()
}

pub fn header(title: &str, icon: Option<&str>) -> std::io::Result<()> {
    global().header(title, icon)
}

pub fn footer(text: &str) -> std::io::Result<()> {
    global().footer(text)
}

pub fn section(title: &str, icon: Option<&str>) -> std::io::Result<()> {
    global().section(title, icon)
}

pub fn box_print(content: &str, use_double: bool) -> std::result::Result<(), std::io::Error> {
    global().box_print(content, use_double)
}

pub fn kv_pair(key: &str, value: &str) -> std::io::Result<()> {
    global().kv_pair(key, value)
}

pub fn list_item(text: &str, indent: usize) -> std::io::Result<()> {
    global().list_item(text, indent)
}

/// Clear the terminal screen
pub fn clear_screen() -> std::io::Result<()> {
    print!("\x1B[2J\x1B[1;1H");
    io::stdout().flush()
}

/// Print a welcome banner
pub fn welcome_banner() -> std::io::Result<()> {
    let output = global();

    output.header("Starlight CLI", Some(symbols::ROCKET))?;
    output.info("A terminal-based Large Language Model client")?;
    output.separator()?;

    output.kv_pair("Version", "3.2.0")?;
    output.kv_pair("Status", "Production Ready")?;
    output.kv_pair("Features", "30+ commands, RAG, Multimodal")?;

    output.footer("Type '/help' for available commands or start chatting!")?;

    Ok(())
}

/// Print a session status summary
pub fn session_summary(
    title: &str,
    provider: &str,
    model: &str,
    message_count: usize,
    pdf_count: usize,
    image_count: usize,
) -> std::io::Result<()> {
    let output = global();

    output.section("Session Information", Some(symbols::BOOK))?;

    output.kv_pair("Title", title)?;
    output.kv_pair("Provider", provider)?;
    output.kv_pair("Model", model)?;
    output.kv_pair("Messages", &format!("{}", message_count))?;
    output.kv_pair("PDFs", &format!("{}", pdf_count))?;
    output.kv_pair("Images", &format!("{}", image_count))?;

    Ok(())
}

/// Print a command result with status
pub fn command_result(command: &str, success: bool, message: &str) -> std::io::Result<()> {
    let output = global();

    if success {
        output.success(&format!("Command '{}' executed successfully", command))?;
        if !message.is_empty() {
            output.info(message)?;
        }
    } else {
        output.error(&format!("Command '{}' failed", command))?;
        if !message.is_empty() {
            output.error(message)?;
        }
    }

    Ok(())
}

/// Print loading message with animation
pub fn loading(message: &str) -> ProgressIndicator {
    let mut progress = ProgressIndicator::new(ProgressStyle::Dots, message);
    progress.start();
    progress
}

/// Print thinking animation
pub fn thinking() -> ProgressIndicator {
    let mut progress = ProgressIndicator::new(ProgressStyle::Pulse, "Thinking...");
    progress.start();
    progress
}

/// Create a new progress indicator
pub fn progress(message: &str) -> ProgressIndicator {
    ProgressIndicator::new(ProgressStyle::Bar, message)
}

/// Print error box
pub fn error_box(title: &str, content: &str) -> std::io::Result<()> {
    let output = global();

    output.section(title, Some(symbols::CROSS))?;
    output.error(content)?;

    Ok(())
}

/// Print success box
pub fn success_box(title: &str, content: &str) -> std::io::Result<()> {
    let output = global();

    output.section(title, Some(symbols::CHECK))?;
    output.success(&content)?;

    Ok(())
}

/// Print info box
pub fn info_box(title: &str, content: &str) -> std::io::Result<()> {
    let output = global();

    output.section(title, Some(status::INFO))?;
    output.info(content)?;

    Ok(())
}

/// Format and print a table
pub fn table(headers: &[&str], rows: &[Vec<String>]) -> std::io::Result<()> {
    let output = global();

    if headers.is_empty() || rows.is_empty() {
        return Ok(());
    }

    let col_count = headers.len();
    let mut col_widths = vec![0; col_count];

    // Calculate column widths
    for header in headers {
        col_widths[0] = col_widths[0].max(header.len());
    }

    for row in rows {
        for (i, cell) in row.iter().enumerate() {
            if i < col_count {
                col_widths[i] = col_widths[i].max(strip_ansi(cell).len());
            }
        }
    }

    // Print header separator
    let header_row: String = headers.iter()
        .enumerate()
        .map(|(i, header)| {
            format!("{:<width$}", header, width = col_widths[i])
        })
        .collect::<Vec<_>>()
        .join("  ");

    let separator_row: String = col_widths.iter()
        .map(|&width| "─".repeat(width + 2))
        .collect::<Vec<_>>()
        .join("┼");

    output.highlight(&header_row)?;
    output.muted(&separator_row)?;

    // Print data rows
    for row in rows {
        let row_str: String = row.iter()
            .enumerate()
            .take(col_count)
            .map(|(i, cell)| {
                format!("{:<width$}", cell, width = col_widths[i])
            })
            .collect::<Vec<_>>()
            .join("  ");

        println!("{}", row_str);
    }

    Ok(())
}