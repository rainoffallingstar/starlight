use crate::ChatMessage;
use anyhow::Result;

pub fn generate_session_title(messages: &[ChatMessage]) -> Result<String> {
    if let Some(user_msg) = messages.iter().find(|m| m.role == "user") {
        let title = user_msg.content.chars().take(50).collect::<String>();
        if title.len() < user_msg.content.len() {
            Ok(format!("{}...", title))
        } else {
            Ok(title)
        }
    } else {
        Ok("Untitled".to_string())
    }
}
