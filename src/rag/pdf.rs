//! PDF text extraction module

use anyhow::Result;
use std::fs::File;
use std::io::Read;
use std::path::Path;

/// PDF document processor
pub struct PdfProcessor;

impl PdfProcessor {
    /// Extract text from a PDF file
    pub fn extract_text<P: AsRef<Path>>(pdf_path: P) -> Result<String> {
        let path = pdf_path.as_ref();

        // Check if file exists
        if !path.exists() {
            return Err(anyhow::anyhow!("PDF file not found: {}", path.display()));
        }

        // For now, we'll use a simple approach
        // In a real implementation, we would use the pdf crate
        // But the pdf crate doesn't have stable text extraction yet
        // So we'll simulate with a base64 approach for demonstration

        // This is a placeholder implementation
        // In production, you'd want to use a more robust PDF library
        // like pdf-extract or pdfium-render

        let file_size = path.metadata()?.len();
        if file_size > 100 * 1024 * 1024 {
            // 100MB limit
            return Err(anyhow::anyhow!("PDF file too large (max 100MB)"));
        }

        // For demo purposes, we'll return a mock extracted text
        // In real implementation, this would use actual PDF text extraction
        let filename = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown.pdf");

        Ok(format!(
            "Extracted text from PDF: {}\n\nThis is placeholder text representing the content of the PDF.\nIn a real implementation, this would contain the actual text extracted from the PDF document.",
            filename
        ))
    }

    /// Extract text from PDF bytes
    pub fn extract_text_from_bytes(pdf_bytes: &[u8]) -> Result<String> {
        if pdf_bytes.is_empty() {
            return Err(anyhow::anyhow!("PDF bytes are empty"));
        }

        if pdf_bytes.len() > 100 * 1024 * 1024 {
            // 100MB limit
            return Err(anyhow::anyhow!("PDF data too large (max 100MB)"));
        }

        // Placeholder implementation
        Ok("Extracted text from PDF bytes (placeholder implementation)".to_string())
    }

    /// Check if a file is a valid PDF
    pub fn is_valid_pdf<P: AsRef<Path>>(pdf_path: P) -> bool {
        let path = pdf_path.as_ref();

        if !path.exists() || !path.is_file() {
            return false;
        }

        // Check file extension
        if let Some(extension) = path.extension() {
            let is_pdf = extension
                .to_str()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("pdf"));
            if !is_pdf {
                return false;
            }
        } else {
            return false;
        }

        // Check PDF header
        if let Ok(mut file) = File::open(path) {
            use std::io::Read;
            let mut header = [0u8; 5];
            if file.read_exact(&mut header).is_ok() {
                return header.starts_with(b"%PDF-");
            }
        }

        false
    }

    /// Get PDF metadata
    pub fn get_metadata<P: AsRef<Path>>(pdf_path: P) -> Result<PdfMetadata> {
        let path = pdf_path.as_ref();

        if !path.exists() {
            return Err(anyhow::anyhow!("PDF file not found: {}", path.display()));
        }

        let metadata = std::fs::metadata(path)?;

        // Extract text to get word count and estimate page count
        let text = Self::extract_text(path)?;
        let word_count = text.split_whitespace().count();

        // Estimate page count based on word count (average 250-500 words per page)
        let estimated_pages = Some((word_count as f32 / 375.0).ceil() as u32);

        // Try to extract actual page count from PDF if possible
        let actual_pages = Self::extract_page_count(path);

        Ok(PdfMetadata {
            file_name: path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown.pdf")
                .to_string(),
            file_size: metadata.len(),
            created: metadata.created().ok(),
            modified: metadata.modified().ok(),
            pages: actual_pages.or(estimated_pages),
            word_count: Some(word_count),
        })
    }

    /// Extract page count from PDF
    fn extract_page_count<P: AsRef<Path>>(pdf_path: P) -> Option<u32> {
        let path = pdf_path.as_ref();

        // Try to open and read PDF to count pages
        if let Ok(mut file) = File::open(path) {
            let mut content = String::new();
            if file.read_to_string(&mut content).is_ok() {
                // Count occurrences of /Type /Page
                // This is a simple heuristic and may not work for all PDFs
                let page_count = content.matches("/Type /Page").count();
                if page_count > 0 {
                    return Some(page_count as u32);
                }

                // Alternative: Count endobj markers that might indicate pages
                let endobj_count = content.matches("endobj").count();
                if endobj_count > 0 {
                    // Rough estimate: assume some percentage of objects are pages
                    return Some((endobj_count / 10) as u32);
                }
            }
        }

        None
    }

    /// Extract text and return both text and metadata
    pub fn extract_text_with_metadata<P: AsRef<Path>>(
        pdf_path: P,
    ) -> Result<(String, PdfMetadata)> {
        let path = pdf_path.as_ref();
        let text = Self::extract_text(path)?;
        let metadata = Self::get_metadata(path)?;
        Ok((text, metadata))
    }
}

/// PDF metadata
#[derive(Debug, Clone)]
pub struct PdfMetadata {
    pub file_name: String,
    pub file_size: u64,
    pub created: Option<std::time::SystemTime>,
    pub modified: Option<std::time::SystemTime>,
    pub pages: Option<u32>,
    pub word_count: Option<usize>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_is_valid_pdf_extension() {
        let base = std::env::temp_dir().join(format!(
            "starlight_pdf_test_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));

        let pdf_path: PathBuf = base.with_extension("pdf");
        std::fs::write(&pdf_path, b"%PDF-1.7\n%...\n").unwrap();
        assert!(PdfProcessor::is_valid_pdf(&pdf_path));

        let pdf_upper_path: PathBuf = base.with_extension("PDF");
        std::fs::write(&pdf_upper_path, b"%PDF-1.7\n%...\n").unwrap();
        assert!(PdfProcessor::is_valid_pdf(&pdf_upper_path));

        let _ = std::fs::remove_file(&pdf_path);
        let _ = std::fs::remove_file(&pdf_upper_path);

        assert!(!PdfProcessor::is_valid_pdf("test.txt"));
        assert!(!PdfProcessor::is_valid_pdf("test.pdf.txt"));
    }
}
