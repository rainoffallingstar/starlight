//! Terminal color definitions and styling utilities

use std::io::{self, Write};

/// Terminal color definitions
#[derive(Debug, Clone, Copy)]
pub enum Color {
    Reset,
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
    BrightBlack,
    BrightRed,
    BrightGreen,
    BrightYellow,
    BrightBlue,
    BrightMagenta,
    BrightCyan,
    BrightWhite,
}

impl Color {
    /// Get ANSI escape code for this color
    pub fn ansi_code(self) -> &'static str {
        match self {
            Color::Reset => "\x1b[0m",
            Color::Black => "\x1b[30m",
            Color::Red => "\x1b[31m",
            Color::Green => "\x1b[32m",
            Color::Yellow => "\x1b[33m",
            Color::Blue => "\x1b[34m",
            Color::Magenta => "\x1b[35m",
            Color::Cyan => "\x1b[36m",
            Color::White => "\x1b[37m",
            Color::BrightBlack => "\x1b[90m",
            Color::BrightRed => "\x1b[91m",
            Color::BrightGreen => "\x1b[92m",
            Color::BrightYellow => "\x1b[93m",
            Color::BrightBlue => "\x1b[94m",
            Color::BrightMagenta => "\x1b[95m",
            Color::BrightCyan => "\x1b[96m",
            Color::BrightWhite => "\x1b[97m",
        }
    }

    /// Colorize text with this color
    pub fn paint(self, text: &str) -> String {
        format!("{}{}{}", self.ansi_code(), text, Color::Reset.ansi_code())
    }
}

/// Text formatting styles
#[derive(Debug, Clone, Copy)]
pub enum Style {
    Bold,
    Dim,
    Underline,
    Italic,
}

impl Style {
    /// Get ANSI escape code for this style
    pub fn ansi_code(self) -> &'static str {
        match self {
            Style::Bold => "\x1b[1m",
            Style::Dim => "\x1b[2m",
            Style::Underline => "\x1b[4m",
            Style::Italic => "\x1b[3m",
        }
    }

    /// Apply style to text
    pub fn apply(self, text: &str) -> String {
        format!("{}{}{}", self.ansi_code(), text, Color::Reset.ansi_code())
    }
}

/// Common color combinations for consistent branding
pub mod palette {
    use super::Color;

    /// Primary brand colors
    pub const PRIMARY: Color = Color::Cyan;
    pub const SECONDARY: Color = Color::Blue;
    pub const ACCENT: Color = Color::Yellow;

    /// Status colors
    pub const SUCCESS: Color = Color::Green;
    pub const ERROR: Color = Color::Red;
    pub const WARNING: Color = Color::Yellow;
    pub const INFO: Color = Color::Blue;

    /// Text colors
    pub const TEXT: Color = Color::White;
    pub const MUTED: Color = Color::BrightBlack;
    pub const HIGHLIGHT: Color = Color::BrightWhite;

    /// Special colors
    pub const USER: Color = Color::Cyan;
    pub const ASSISTANT: Color = Color::Magenta;
    pub const SYSTEM: Color = Color::BrightYellow;
    pub const COMMAND: Color = Color::BrightGreen;
}

/// Utility functions for common text styling
pub fn success(text: &str) -> String {
    palette::SUCCESS.paint(text)
}

pub fn error(text: &str) -> String {
    palette::ERROR.paint(text)
}

pub fn warning(text: &str) -> String {
    palette::WARNING.paint(text)
}

pub fn info(text: &str) -> String {
    palette::INFO.paint(text)
}

pub fn highlight(text: &str) -> String {
    palette::HIGHLIGHT.paint(text)
}

pub fn muted(text: &str) -> String {
    palette::MUTED.paint(text)
}

pub fn primary(text: &str) -> String {
    palette::PRIMARY.paint(text)
}

pub fn secondary(text: &str) -> String {
    palette::SECONDARY.paint(text)
}

pub fn accent(text: &str) -> String {
    palette::ACCENT.paint(text)
}

pub fn user(text: &str) -> String {
    palette::USER.paint(text)
}

pub fn assistant(text: &str) -> String {
    palette::ASSISTANT.paint(text)
}

pub fn system(text: &str) -> String {
    palette::SYSTEM.paint(text)
}

pub fn command(text: &str) -> String {
    palette::COMMAND.paint(text)
}

pub fn bold(text: &str) -> String {
    Style::Bold.apply(text)
}

pub fn dim(text: &str) -> String {
    Style::Dim.apply(text)
}

pub fn underline(text: &str) -> String {
    Style::Underline.apply(text)
}

/// Terminal capabilities detection
pub fn supports_color() -> bool {
    // Check if TERM environment variable indicates color support
    if let Ok(term) = std::env::var("TERM") {
        term != "dumb" && !term.is_empty()
    } else {
        false
    }
}

pub fn strip_ansi(text: &str) -> String {
    // Simple ANSI escape code removal
    let re = regex::Regex::new(r"\x1b\[[0-9;]*m").unwrap();
    re.replace_all(text, "").to_string()
}

/// Print with color (auto-disabled if color not supported)
pub fn print_colored(color: Color, text: &str) -> std::io::Result<()> {
    if supports_color() {
        print!("{}", color.paint(text));
    } else {
        print!("{}", text);
    }
    io::stdout().flush()
}

/// Println with color
pub fn println_colored(color: Color, text: &str) -> std::io::Result<()> {
    if supports_color() {
        println!("{}", color.paint(text));
    } else {
        println!("{}", text);
    }
    Ok(())
}