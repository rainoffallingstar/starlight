use std::io::{self, Write};

/// Color text using ANSI escape codes
pub fn color_text(text: &str, color: &str) -> String {
    match color {
        "red" => format!("\x1b[31m{}\x1b[0m", text),
        "green" => format!("\x1b[32m{}\x1b[0m", text),
        "yellow" => format!("\x1b[33m{}\x1b[0m", text),
        "blue" => format!("\x1b[34m{}\x1b[0m", text),
        "magenta" => format!("\x1b[35m{}\x1b[0m", text),
        "cyan" => format!("\x1b[36m{}\x1b[0m", text),
        "white" => format!("\x1b[37m{}\x1b[0m", text),
        "bright_black" => format!("\x1b[90m{}\x1b[0m", text),
        _ => text.to_string(),
    }
}

// Common color functions
pub fn success(text: &str) -> String {
    color_text(text, "green")
}

pub fn error_msg(text: &str) -> String {
    color_text(text, "red")
}

pub fn warning(text: &str) -> String {
    color_text(text, "yellow")
}

pub fn info(text: &str) -> String {
    color_text(text, "cyan")
}

pub fn primary(text: &str) -> String {
    color_text(text, "blue")
}

pub fn muted(text: &str) -> String {
    color_text(text, "bright_black")
}

/// Show available sessions when there's an error
pub fn show_available_sessions(sessions: &[crate::session::SessionInfo]) {
    if sessions.is_empty() {
        println!("{} No sessions available", info("💡"));
        return;
    }

    println!();
    println!("{}", info("Available sessions:"));
    for (i, session) in sessions.iter().enumerate() {
        let id_short = if session.id.len() > 8 {
            &session.id[..8]
        } else {
            &session.id
        };
        println!(
            "  {}. {} (ID: {})",
            primary(&format!("{}", i + 1)),
            session.title,
            muted(id_short)
        );
    }
    println!();
}

/// Print a separator line
pub fn print_separator() {
    println!("{}", muted(&"─".repeat(50)));
}

/// Print a header
pub fn print_header(title: &str) {
    print_separator();
    println!("{}", primary(title));
    print_separator();
}

/// Print success with icon
pub fn print_success(message: &str) {
    println!("{} {}", success("✓"), message);
}

/// Print error with icon
pub fn print_error(message: &str) {
    println!("{} {}", error_msg("✗"), message);
}

/// Print warning with icon
pub fn print_warning(message: &str) {
    println!("{} {}", warning("⚠"), message);
}

/// Print info with icon
pub fn print_info(message: &str) {
    println!("{} {}", info("ℹ"), message);
}

/// Prompt user for input
pub fn prompt_input(prompt: &str) -> io::Result<String> {
    print!("{} ", primary(prompt));
    io::stdout().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input.trim().to_string())
}

/// Display a progress spinner (simple implementation)
pub fn show_progress(message: &str) {
    println!("{} {}", info("⏳"), message);
}
