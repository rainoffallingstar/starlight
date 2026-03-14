//! Text formatting utilities for terminal display

use std::io::{self, Write};
use super::colors::*;

/// Box drawing characters for borders
pub mod borders {
    pub const HORIZONTAL: &str = "─";
    pub const VERTICAL: &str = "│";
    pub const TOP_LEFT: &str = "┌";
    pub const TOP_RIGHT: &str = "┐";
    pub const BOTTOM_LEFT: &str = "└";
    pub const BOTTOM_RIGHT: &str = "┘";
    pub const CROSS: &str = "┼";
    pub const T_DOWN: &str = "┬";
    pub const T_UP: &str = "┴";
    pub const T_RIGHT: &str = "├";
    pub const T_LEFT: &str = "┤";
}

pub mod double_borders {
    pub const HORIZONTAL: &str = "═";
    pub const VERTICAL: &str = "║";
    pub const TOP_LEFT: &str = "╔";
    pub const TOP_RIGHT: &str = "╗";
    pub const BOTTOM_LEFT: &str = "╚";
    pub const BOTTOM_RIGHT: &str = "╝";
    pub const CROSS: &str = "╬";
    pub const T_DOWN: &str = "╦";
    pub const T_UP: &str = "╩";
    pub const T_RIGHT: &str = "╠";
    pub const T_LEFT: &str = "╣";
}

/// Separator characters
pub mod separators {
    pub const THIN: &str = "─────────────────────────────────────────────────────────────────────────";
    pub const DASHED: &str = "-----------------------------------------------------------------";
    pub const DOTTED: &str = "∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴∴";
    pub const HEAVY: &str = "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━";
}

/// Unicode symbols and icons
pub mod symbols {
    pub const BULLET: &str = "•";
    pub const CIRCLE: &str = "○";
    pub const DIAMOND: &str = "◆";
    pub const STAR: &str = "★";
    pub const CHECK: &str = "✓";
    pub const CROSS: &str = "✗";
    pub const ARROW_RIGHT: &str = "→";
    pub const ARROW_LEFT: &str = "←";
    pub const ARROW_UP: &str = "↑";
    pub const ARROW_DOWN: &str = "↓";
    pub const GEAR: &str = "⚙";
    pub const SPEECH: &str = "💬";
    pub const CHAT: &str = "💭";
    pub const BOOK: &str = "📚";
    pub const PAGE: &str = "📄";
    pub const IMAGE: &str = "🖼️";
    pub const ROBOT: &str = "🤖";
    pub const USER: &str = "👤";
    pub const BRAIN: &str = "🧠";
    pub const ROCKET: &str = "🚀";
    pub const LIGHTNING: &str = "⚡";
    pub const FIRE: &str = "🔥";
    pub const SPARKLES: &str = "✨";
    pub const RAINBOW: &str = "🌈";
    pub const CRYSTAL: &str = "💎";
    pub const SHIELD: &str = "🛡️";
}

/// Status indicators
pub mod status {
    use super::symbols::*;

    pub const SUCCESS: &str = CHECK;
    pub const ERROR: &str = CROSS;
    pub const LOADING: &str = "⏳";
    pub const PROCESSING: &str = "⚙";
    pub const INFO: &str = "ℹ";
    pub const WARNING: &str = "⚠";
    pub const WAITING: &str = "⌛";
}

/// Create a simple horizontal separator
pub fn separator() -> String {
    format!("{}", separators::THIN)
}

/// Create a separator with custom character
pub fn separator_with(char: &str, width: usize) -> String {
    char.repeat(width)
}

/// Create a centered title
pub fn centered_title(title: &str, width: usize) -> String {
    let padding = width.saturating_sub(title.len()) / 2;
    format!("{}{}{}", " ".repeat(padding), title, " ".repeat(padding))
}

/// Create a bordered box around text
pub fn bordered_box(content: &str, use_double: bool) -> String {
    let lines: Vec<&str> = content.lines().collect();
    if lines.is_empty() {
        return String::new();
    }

    let max_width = lines.iter().map(|l| strip_ansi(l).len()).max().unwrap_or(0);

    let (h, tl, tr, bl, br, v) = if use_double {
        (
            double_borders::HORIZONTAL,
            double_borders::TOP_LEFT,
            double_borders::TOP_RIGHT,
            double_borders::BOTTOM_LEFT,
            double_borders::BOTTOM_RIGHT,
            double_borders::VERTICAL,
        )
    } else {
        (
            borders::HORIZONTAL,
            borders::TOP_LEFT,
            borders::TOP_RIGHT,
            borders::BOTTOM_LEFT,
            borders::BOTTOM_RIGHT,
            borders::VERTICAL,
        )
    };

    let mut result = String::new();

    // Top border
    result.push_str(tl);
    result.push_str(&h.repeat(max_width + 4));
    result.push_str(tr);
    result.push('\n');

    // Content with side borders
    for line in lines {
        let stripped_len = strip_ansi(line).len();
        let padding = max_width.saturating_sub(stripped_len);

        result.push_str(v);
        result.push(' ');
        result.push_str(line);
        result.push_str(&" ".repeat(padding));
        result.push(' ');
        result.push_str(v);
        result.push('\n');
    }

    // Bottom border
    result.push_str(bl);
    result.push_str(&h.repeat(max_width + 4));
    result.push_str(br);

    result
}

/// Create a simple header section
pub fn header(title: &str, icon: Option<&str>) -> String {
    let icon_str = icon.unwrap_or("");
    let separator_line = separator();

    format!(
        "\n{}\n{} {} {}\n{}\n",
        separator_line,
        primary("▸"),
        primary(icon_str),
        bold(title),
        separator_line
    )
}

/// Create a footer section
pub fn footer(text: &str) -> String {
    let separator_line = separator();

    format!(
        "{}\n{}\n{}\n",
        separator_line,
        muted(text),
        separator_line
    )
}

/// Format a key-value pair
pub fn kv_pair(key: &str, value: &str) -> String {
    let padding = 20usize.saturating_sub(strip_ansi(key).len());
    format!("{}{}{} {}", primary(key), " ".repeat(padding), muted("→"), secondary(value))
}

/// Format a list item with bullet
pub fn list_item(text: &str, indent: usize) -> String {
    let indent_str = " ".repeat(indent);
    format!("{}{} {}", indent_str, primary(symbols::BULLET), secondary(text))
}

/// Format a section header
pub fn section_header(title: &str, icon: Option<&str>) -> String {
    let icon_str = icon.unwrap_or("");
    let separator_line = separator();

    format!(
        "\n{} {} {}\n{}\n",
        primary("▸"),
        primary(icon_str),
        bold(title),
        separator_line
    )
}

/// Create a spinner frame for loading animation
pub fn spinner_frame(index: usize) -> String {
    const SPINNER_CHARS: &[&str] &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
    SPINNER_CHARS[index % SPINNER_CHARS.len()].to_string()
}

/// Create a progress bar
pub fn progress_bar(current: usize, total: usize, width: usize) -> String {
    if total == 0 {
        return "─".repeat(width);
    }

    let percentage = (current * 100) / total;
    let filled = (current * width) / total;
    let empty = width.saturating_sub(filled);

    format!(
        "[{}{}]",
        secondary(&"█".repeat(filled)),
        muted(&"─".repeat(empty))
    )
}

/// Format a message with timestamp
pub fn with_timestamp(message: &str) -> String {
    use chrono::Utc;
    let timestamp = Utc::now().format("%H:%M:%S");
    format!("{} {}", muted(&format!("[{}]", timestamp)), message)
}

/// Format a user message in chat
pub fn user_message(content: &str) -> String {
    format!("{} {} {}\n\n",
        primary(symbols::USER),
        primary("You:"),
        secondary(content)
    )
}

/// Format an assistant message in chat
pub fn assistant_message(content: &str) -> String {
    format!("{} {} {}\n\n",
        palette::ASSISTANT.paint(symbols::ROBOT),
        palette::ASSISTANT.paint("Assistant:"),
        secondary(content)
    )
}

/// Format a system message in chat
pub fn system_message(content: &str) -> String {
    format!("{} {} {}\n\n",
        system(symbols::GEAR),
        system("System:"),
        secondary(content)
    )
}

/// Create a typing indicator
pub fn typing_indicator() -> String {
    format!("{} {} {}",
        palette::MUTED.paint(symbols::ROBOT),
        muted("Assistant is typing"),
        spinner_frame(0)
    )
}