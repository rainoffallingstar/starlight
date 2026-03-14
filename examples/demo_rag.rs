//! RAG Demo - Demonstrates the RAG functionality

use starlight_minimal::rag::{
    chunker::TextChunker,
    embedding::EmbeddingService,
    retrieval::{RetrievalConfig, RetrievalService},
    vector_store::{DocumentMetadata, VectorStore},
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🚀 Starlight RAG Demo\n");

    // Create some sample documents
    let documents = vec![
        (
            "doc1",
            "Introduction to Machine Learning",
            "Machine learning is a subset of artificial intelligence that enables computers to learn from data without being explicitly programmed. It uses algorithms to analyze large datasets and identify patterns that can be used to make predictions or decisions.",
        ),
        (
            "doc2",
            "Deep Learning Fundamentals",
            "Deep learning is a type of machine learning based on artificial neural networks with multiple layers. These networks are inspired by the structure and function of the human brain. Deep learning has achieved remarkable success in tasks such as image recognition, natural language processing, and game playing.",
        ),
        (
            "doc3",
            "Rust Programming Language",
            "Rust is a systems programming language designed for safety, speed, and concurrency. It provides memory safety without garbage collection through its ownership and borrowing system. Rust is particularly well-suited for performance-critical applications, embedded systems, and WebAssembly.",
        ),
    ];

    // Initialize vector store
    let mut vector_store = VectorStore::new();

    // Create embedding service (mock for demo)
    let embedding_service = EmbeddingService::mock();

    // Create text chunker
    let chunker = TextChunker::default();

    println!("📚 Processing {} documents...", documents.len());

    // Process each document
    for (doc_id, title, content) in documents {
        println!("  Processing: {}", title);

        // Add document metadata
        let metadata = DocumentMetadata::new(
            doc_id.to_string(),
            title.to_string(),
            format!("document://{}", doc_id),
            "txt".to_string(),
        );
        vector_store.add_document(metadata);

        // Split content into chunks
        let chunks = chunker.chunk_text(content)?;

        // Generate embeddings for each chunk
        let chunk_texts: Vec<&str> = chunks.iter().map(|c| c.text.as_str()).collect();
        let embeddings = embedding_service.embed_batch_wrapper(&chunk_texts).await?;

        // Add embeddings to vector store
        for (i, (chunk, embedding)) in chunks.iter().zip(embeddings.into_iter()).enumerate() {
            let doc_embedding = starlight_minimal::rag::embedding::DocumentEmbedding::new(
                chunk.text.clone(),
                embedding,
                doc_id.to_string(),
                i,
            );
            vector_store.add_embedding(doc_embedding);
        }
    }

    println!("\n✅ Document processing complete!");
    println!("   Documents: {}", vector_store.list_documents().len());
    let stats = vector_store.stats();
    println!("   Chunks: {}", stats.total_embeddings);

    // Create retrieval service
    let retrieval_config = RetrievalConfig::default();
    let mut retrieval_service =
        RetrievalService::new(embedding_service, vector_store, retrieval_config);

    // Test queries
    let queries = vec![
        "What is machine learning?",
        "How does deep learning work?",
        "What are the features of Rust?",
        "Compare machine learning and deep learning",
    ];

    println!("\n🔍 Testing RAG queries:\n");

    for query in queries {
        println!("Q: {}", query);

        // Retrieve relevant context
        let result = retrieval_service.retrieve(query).await?;

        if !result.chunks.is_empty() {
            println!("A: Based on the retrieved information:");
            for (i, chunk) in result.chunks.iter().take(2).enumerate() {
                println!(
                    "   {}. [{}]: {}",
                    i + 1,
                    chunk.document_title,
                    &chunk.text[..chunk.text.len().min(100)]
                );
            }
        } else {
            println!("A: No relevant information found.");
        }
        println!();
    }

    println!("🎉 RAG Demo complete!");

    Ok(())
}
