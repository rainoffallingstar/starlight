//! Text chunking module for RAG

use anyhow::Result;
use regex::Regex;

/// Text chunker with overlap support
pub struct TextChunker {
    /// Maximum chunk size in characters
    max_chunk_size: usize,
    /// Overlap between chunks in characters
    overlap: usize,
    /// Prefer breaking on sentences
    prefer_sentence_breaks: bool,
}

impl TextChunker {
    /// Create a new text chunker
    pub fn new(max_chunk_size: usize, overlap: usize) -> Self {
        Self {
            max_chunk_size,
            overlap,
            prefer_sentence_breaks: true,
        }
    }

    /// Chunk text into overlapping segments
    pub fn chunk_text(&self, text: &str) -> Result<Vec<TextChunk>> {
        if text.is_empty() {
            return Ok(Vec::new());
        }

        // Clean the text first
        let cleaned_text = self.clean_text(text);

        // If text is smaller than max chunk size, return as single chunk
        if cleaned_text.len() <= self.max_chunk_size {
            return Ok(vec![TextChunk {
                text: cleaned_text,
                start_pos: 0,
                end_pos: text.len(),
                chunk_index: 0,
            }]);
        }

        let mut chunks = Vec::new();
        let mut pos = 0;
        let mut chunk_index = 0;

        while pos < cleaned_text.len() {
            // Determine end position for this chunk
            let end_pos = if pos + self.max_chunk_size >= cleaned_text.len() {
                cleaned_text.len()
            } else {
                // Try to find a good breaking point
                self.find_breaking_point(&cleaned_text, pos, pos + self.max_chunk_size)?
            };

            // Extract the chunk
            let chunk_text = cleaned_text[pos..end_pos].to_string();

            // Only add non-empty chunks
            if !chunk_text.trim().is_empty() {
                chunks.push(TextChunk {
                    text: chunk_text,
                    start_pos: pos,
                    end_pos,
                    chunk_index,
                });
                chunk_index += 1;
            }

            // Move to next position
            if end_pos >= cleaned_text.len() {
                break;
            }

            let next_pos = end_pos.saturating_sub(self.overlap);
            pos = if next_pos > pos { next_pos } else { end_pos };
        }

        Ok(chunks)
    }

    /// Clean text before chunking
    fn clean_text(&self, text: &str) -> String {
        // Normalize whitespace
        let re = Regex::new(r"\s+").expect("Invalid regex pattern for whitespace");
        let cleaned = re.replace_all(text, " ");

        // Remove excessive newlines
        let re = Regex::new(r"\n\s*\n\s*\n+").expect("Invalid regex pattern for newlines");
        let cleaned = re.replace_all(&cleaned, "\n\n");

        cleaned.trim().to_string()
    }

    /// Find a good breaking point for chunk boundaries
    fn find_breaking_point(&self, text: &str, start: usize, max_end: usize) -> Result<usize> {
        if !self.prefer_sentence_breaks {
            return Ok(max_end);
        }

        let chunk_candidate = &text[start..max_end];

        // Try to find sentence end (., !, ?)
        for (i, c) in chunk_candidate.char_indices().rev() {
            if (c == '.' || c == '!' || c == '?') && i > 0 {
                // Make sure it's not an abbreviation (e.g., "Mr.", "Dr.", "etc.")
                if self.is_sentence_end(chunk_candidate, i) {
                    return Ok(start + i + 1);
                }
            }
        }

        // Try to find paragraph end (double newline)
        if let Some(pos) = chunk_candidate.rfind("\n\n") {
            if pos > 50 {
                // Ensure we have enough content
                return Ok(start + pos + 2);
            }
        }

        // Try to find line break
        if let Some(pos) = chunk_candidate.rfind('\n') {
            if pos > 50 {
                return Ok(start + pos + 1);
            }
        }

        // Try to find word boundary
        for (i, _) in chunk_candidate.char_indices().rev() {
            if i < chunk_candidate.len() - 1 {
                let next_chars = &chunk_candidate[i..i + 1];
                if next_chars.chars().next().is_some_and(|c| c.is_whitespace()) {
                    return Ok(start + i);
                }
            }
        }

        // Fallback to max_end
        Ok(max_end)
    }

    /// Check if a position is a sentence end (not an abbreviation)
    fn is_sentence_end(&self, text: &str, pos: usize) -> bool {
        // Common abbreviations that don't end sentences
        let abbreviations = vec![
            "Mr.", "Mrs.", "Ms.", "Dr.", "Prof.", "St.", "Ave.", "Blvd.", "Rd.", "etc.", "e.g.",
            "i.e.", "vs.", "al.", "ed.", "vol.", "no.", "p.", "pp.", "fig.", "figs.", "ch.",
            "sec.",
        ];

        // Check a few characters before the period
        let check_start = pos.saturating_sub(5);
        let check_text = &text[check_start..=pos];

        for abbrev in &abbreviations {
            if check_text.contains(abbrev) {
                return false;
            }
        }

        true
    }
}

impl Default for TextChunker {
    fn default() -> Self {
        Self::new(500, 50)
    }
}

/// A text chunk
#[derive(Debug, Clone)]
pub struct TextChunk {
    /// The chunk text content
    pub text: String,
    /// Start position in original text
    pub start_pos: usize,
    /// End position in original text
    pub end_pos: usize,
    /// Index of this chunk
    pub chunk_index: usize,
}

impl TextChunk {
    /// Get the length of the chunk
    pub fn len(&self) -> usize {
        self.text.len()
    }

    /// Check if the chunk is empty
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_chunking() {
        let chunker = TextChunker::new(100, 20);
        let text = "This is a test. This is another sentence. And a third one. ".repeat(10);

        let chunks = chunker.chunk_text(&text).unwrap();
        assert!(!chunks.is_empty());

        // Check that chunks overlap
        if chunks.len() > 1 {
            let chunk1 = &chunks[0];
            let chunk2 = &chunks[1];
            assert!(chunk2.start_pos < chunk1.end_pos);
        }
    }

    #[test]
    fn test_small_text() {
        let chunker = TextChunker::new(500, 50);
        let text = "Small text that fits in one chunk.";

        let chunks = chunker.chunk_text(text).unwrap();
        assert_eq!(chunks.len(), 1);
        assert_eq!(chunks[0].text, text);
    }

    #[test]
    fn test_empty_text() {
        let chunker = TextChunker::default();
        let chunks = chunker.chunk_text("").unwrap();
        assert!(chunks.is_empty());
    }
}
