use crate::session::Session;

pub fn mock_text_response(message: &str) -> String {
    let lower = message.to_lowercase();

    if lower.contains("2+2") || lower.contains("2 + 2") {
        return "4".to_string();
    }
    if lower.contains("capital of france") {
        return "Paris".to_string();
    }

    "Mock response.".to_string()
}

pub fn mock_chat_response(session: &Session, message: &str) -> String {
    let lower = message.to_lowercase();

    if lower.contains("2+2") || lower.contains("2 + 2") {
        return "2+2 = 4".to_string();
    }
    if lower.contains("capital of france") {
        return "The capital of France is Paris.".to_string();
    }
    if lower.contains("how many images") {
        let count = session
            .metadata
            .get("image_count")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        return format!("You have shown me {} images.", count);
    }
    if lower.contains("what do you see in this image") || lower.contains("this image") {
        return "I see an image. (mock analysis)".to_string();
    }
    if lower.contains("my name") {
        let combined = session
            .memory
            .values()
            .cloned()
            .collect::<Vec<_>>()
            .join(" ");
        if combined.contains("Alice") {
            return "Your name is Alice.".to_string();
        }
    }

    if !session.pdf_vectors.is_empty() && (lower.contains("document") || lower.contains("loaded")) {
        return "I have loaded documents and their content includes Hello World.".to_string();
    }
    if lower.contains("content") {
        return "Here is some content from the context. (mock)".to_string();
    }

    let memory_context = session
        .memory
        .values()
        .cloned()
        .collect::<Vec<_>>()
        .join(" | ");
    if memory_context.is_empty() {
        "Mock response.".to_string()
    } else {
        format!("Mock response. Memory: {}", memory_context)
    }
}
