use crate::{
    rag,
    session::SessionManager,
    ui::{error_msg, info, success},
};
use anyhow::Result;

pub async fn handle_import_pdf(
    pdf_path: &std::path::Path,
    session_manager: &mut SessionManager,
) -> Result<()> {
    if !pdf_path.exists() {
        println!("{}", error_msg("✗ PDF file not found"));
        return Ok(());
    }

    println!("{} Importing PDF: {}", info("📄"), pdf_path.display());

    // Extract text from PDF
    let text = rag::pdf::PdfProcessor::extract_text(pdf_path)?;
    println!(
        "{} Extracted {} words",
        success("✓"),
        text.split_whitespace().count()
    );

    // Create chunks
    let chunker = rag::chunker::TextChunker::new(1000, 200);
    let chunks = chunker.chunk_text(&text)?;
    println!("{} Created {} chunks", success("✓"), chunks.len());

    if let Some(session) = session_manager.current_session_mut() {
        session.add_pdf(pdf_path.to_path_buf())?;
    }

    Ok(())
}
