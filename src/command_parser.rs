//! Robust command parsing utilities for Starlight CLI

use crate::error::{Result, StarlightError};
use std::collections::HashMap;

/// Robust command parser with proper validation
pub struct CommandParser {
    /// Cache for parsed commands to avoid repeated parsing
    cache: HashMap<String, ParsedCommand>,
}

/// Represents a parsed command with validated parameters
#[derive(Debug, Clone)]
pub struct ParsedCommand {
    /// Command name (without the leading slash)
    pub command: String,
    /// Parsed arguments
    pub args: Vec<String>,
    /// Original raw command
    pub raw: String,
}

impl CommandParser {
    /// Create a new command parser
    pub fn new() -> Self {
        Self {
            cache: HashMap::new(),
        }
    }

    /// Parse a session number from user input
    /// Converts 1-based user input to 0-based internal representation
    pub fn parse_session_number(input: &str) -> Result<Option<usize>> {
        let trimmed = input.trim();

        if trimmed.is_empty() {
            return Ok(None);
        }

        match trimmed.parse::<usize>() {
            Ok(n) if n > 0 => Ok(Some(n - 1)), // Convert to 0-based
            Ok(0) => Err(StarlightError::InvalidInput(
                "Session number must be > 0".to_string(),
            )),
            Ok(_) => Err(StarlightError::InvalidInput(
                "Invalid session number".to_string(),
            )),
            Err(_) => Err(StarlightError::InvalidInput(
                "Session number must be a positive integer".to_string(),
            )),
        }
    }

    /// Parse a memory command (/setmemory <slot> <content>)
    pub fn parse_memory_command(cmd: &str) -> Result<(String, String)> {
        let parts: Vec<&str> = cmd.splitn(3, ' ').collect();

        if parts.len() < 3 {
            return Err(StarlightError::InvalidInput(
                "Usage: /setmemory <slot> <content>".to_string(),
            ));
        }

        let slot = parts[1].trim();
        let joined_content = parts[2..].join(" ");
        let content = joined_content.trim();

        if slot.is_empty() {
            return Err(StarlightError::InvalidInput(
                "Memory slot cannot be empty".to_string(),
            ));
        }

        if content.is_empty() {
            return Err(StarlightError::InvalidInput(
                "Memory content cannot be empty".to_string(),
            ));
        }

        Ok((slot.to_string(), content.to_string()))
    }

    /// Parse compression parameter
    pub fn parse_compress_param(input: &str) -> Result<usize> {
        let trimmed = input.trim();

        match trimmed.parse::<usize>() {
            Ok(n) if n > 0 => Ok(n),
            Ok(0) => Err(StarlightError::InvalidInput(
                "Compression number must be > 0".to_string(),
            )),
            Ok(_) => Err(StarlightError::InvalidInput(
                "Invalid compression number".to_string(),
            )),
            Err(_) => Err(StarlightError::InvalidInput(
                "Must be a positive integer".to_string(),
            )),
        }
    }

    /// Parse a general command with arguments
    pub fn parse_command(cmd: &str) -> Result<ParsedCommand> {
        let trimmed = cmd.trim();

        if !trimmed.starts_with('/') {
            return Err(StarlightError::InvalidInput(
                "Command must start with '/'".to_string(),
            ));
        }

        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.is_empty() {
            return Err(StarlightError::InvalidInput("Empty command".to_string()));
        }

        let command = parts[0][1..].to_string(); // Remove leading slash
        let args: Vec<String> = parts[1..].iter().map(|&s| s.to_string()).collect();

        Ok(ParsedCommand {
            command,
            args,
            raw: trimmed.to_string(),
        })
    }

    /// Parse a command and cache the result for repeated inputs.
    pub fn parse_command_cached(&mut self, cmd: &str) -> Result<ParsedCommand> {
        let trimmed = cmd.trim();

        if let Some(cached) = self.cache.get(trimmed) {
            return Ok(cached.clone());
        }

        let parsed = Self::parse_command(trimmed)?;

        // Prevent unbounded growth.
        if self.cache.len() >= 1024 {
            self.cache.clear();
        }
        self.cache.insert(trimmed.to_string(), parsed.clone());

        Ok(parsed)
    }

    /// Validate session number is within bounds
    pub fn validate_session_index(index: usize, total_sessions: usize) -> Result<()> {
        if index >= total_sessions {
            return Err(StarlightError::InvalidInput(format!(
                "Session number must be between 1 and {}",
                total_sessions
            )));
        }
        Ok(())
    }
}

impl Default for CommandParser {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_session_number() {
        assert_eq!(CommandParser::parse_session_number("1").unwrap(), Some(0));
        assert_eq!(CommandParser::parse_session_number("5").unwrap(), Some(4));
        assert_eq!(CommandParser::parse_session_number("").unwrap(), None);

        // Test invalid inputs
        assert!(CommandParser::parse_session_number("0").is_err());
        assert!(CommandParser::parse_session_number("-1").is_err());
        assert!(CommandParser::parse_session_number("abc").is_err());
        assert!(CommandParser::parse_session_number("1.5").is_err());
    }

    #[test]
    fn test_parse_memory_command() {
        let (slot, content) =
            CommandParser::parse_memory_command("/setmemory 1 hello world").unwrap();
        assert_eq!(slot, "1");
        assert_eq!(content, "hello world");

        let (slot, content) =
            CommandParser::parse_memory_command("/setmemory work remember to buy milk").unwrap();
        assert_eq!(slot, "work");
        assert_eq!(content, "remember to buy milk");

        // Test invalid inputs
        assert!(CommandParser::parse_memory_command("/setmemory").is_err());
        assert!(CommandParser::parse_memory_command("/setmemory 1").is_err());
        assert!(CommandParser::parse_memory_command("/setmemory 1 ").is_err());
    }

    #[test]
    fn test_parse_compress_param() {
        assert_eq!(CommandParser::parse_compress_param("5").unwrap(), 5);
        assert_eq!(CommandParser::parse_compress_param("1").unwrap(), 1);

        // Test invalid inputs
        assert!(CommandParser::parse_compress_param("0").is_err());
        assert!(CommandParser::parse_compress_param("-1").is_err());
        assert!(CommandParser::parse_compress_param("abc").is_err());
    }

    #[test]
    fn test_validate_session_index() {
        assert!(CommandParser::validate_session_index(0, 5).is_ok());
        assert!(CommandParser::validate_session_index(4, 5).is_ok());

        assert!(CommandParser::validate_session_index(5, 5).is_err());
        assert!(CommandParser::validate_session_index(10, 5).is_err());
    }
}
