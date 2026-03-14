# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Overview

This repository contains Starlight CLI, a terminal-based Large Language Model (LLM) client implemented in Rust. It's a high-performance rewrite of the original R version, featuring streaming responses, automatic session management, history compression, PDF vectorization retrieval (RAG), multimodal image processing, and AI image generation.

**Recent Refactoring (v3.0.0):**
- Extracted UI functions to `src/ui/mod.rs`
- Created CLI module in `src/cli/mod.rs`
- Implemented ModelService in `src/services/model_service.rs`
- Created CommandProcessor in `src/command_processor/mod.rs`
- Added memory limits to RAG vector store
- Added missing session fields for compression support

## Repository Structure

```
starlight/
├── src/                      # Rust source code
│   ├── main.rs              # CLI entry point and interactive loop
│   ├── lib.rs               # Library exports
│   ├── config.rs            # Configuration management (YAML compatible with R version)
│   ├── openai.rs            # OpenAI API client with streaming support
│   ├── session.rs           # Session management and persistence
│   ├── rag/                 # RAG functionality module
│   │   ├── pdf.rs           # PDF text extraction
│   │   ├── chunker.rs       # Text chunking for embeddings
│   │   ├── embedding.rs     # Embedding API client
│   │   ├── vector_store.rs  # In-memory vector storage
│   │   └── retrieval.rs     # Similarity search and context injection
│   └── image/               # Image processing module
│       ├── processor.rs     # Base64 encoding and handling
│       ├── renderer.rs      # Terminal image display
│       └── generator.rs     # AI image generation
├── tests/                   # Bash-based integration tests
├── R/                       # Legacy R implementation
├── config.example.yaml      # Configuration template
├── config.yaml              # Example/default config
├── install.sh              # Installation script
├── QUICK_START.md          # Quick start guide
├── MIGRATION_GUIDE.md      # Migration guide from R version
└── target/                 # Built binaries (local)
```

## Development Environment Setup

### Prerequisites
- Rust 1.70+ (install via rustup)
- For PDF processing: system dependencies for `pdf` crate
- For image rendering: optional terminal display support

### Build Commands
```bash
# Development build
cargo build

# Release build (optimized)
cargo build --release

# Run unit tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Lint code
cargo clippy

# Fix clippy warnings (auto-fix)
cargo clippy --fix

# Check formatting
cargo fmt --check

# Format code
cargo fmt

# Check for unused dependencies
cargo machete

# Run security audit
cargo audit
```

### Installation
```bash
# Use the install script
./install.sh

# Manual installation
cargo build --release
cp target/release/starlight ~/.local/bin/
```

## Running the Application

```bash
# Build first
cargo build --release

# Interactive mode
./target/release/starlight

# Single question
./target/release/starlight -q "Your question"

# Specify provider and model
./target/release/starlight -p deepseek -m deepseek-chat

# Resume last session
./target/release/starlight -r

# With configuration file
./target/release/starlight --config-dir /path/to/config
```

## Configuration

The application uses YAML configuration compatible with the R version:

1. Place `config.yaml` in `~/.config/starlight/` or specify `--config-dir`
2. Copy from `config.example.yaml` for template
3. Use environment variables for API keys (recommended)

Environment variables:
- `OPENAI_API_KEY`
- `DEEPSEEK_API_KEY`
- `EMBEDDING_API_KEY`
- `IMAGEGEN_API_KEY`

## Architecture and Key Components

### Main Application Flow (`main.rs`)
1. CLI argument parsing with `clap`
2. Configuration loading from YAML
3. Session manager initialization
4. Provider model caching on startup
5. Interactive command loop with slash commands
6. Streaming API responses with real-time output

### Configuration System (`config.rs`)
- YAML-based configuration compatible with R version
- Environment variable substitution (`${VAR_NAME}`)
- Multiple LLM provider support (OpenAI, DeepSeek, Ollama, Magic)
- Provider override at session level
- Embedding and image generation configurations

### Session Management (`session.rs`)
- JSON-based persistence in `chat_logs/` directory
- Session IDs with timestamp format
- Automatic title generation using LLM
- History compression for token optimization
- Long-term memory slots
- Provider and model overrides per session
- Cached model information with 24-hour freshness

### RAG Pipeline (`rag/`)
- **PDF Processing**: Text extraction using `pdf` crate
- **Text Chunking**: Intelligent document splitting with overlap
- **Embedding**: API-based vectorization (BAAI/bge-m3 model)
- **Vector Storage**: In-memory similarity search with cosine similarity
- **Retrieval**: Context injection based on similarity threshold

### OpenAI Client (`openai.rs`)
- Generic HTTP client supporting OpenAI-compatible APIs
- Server-Sent Events streaming with real-time output
- Automatic image URL extraction and downloading
- Model listing with caching
- Timeout and retry logic

### Image Processing (`image/`)
- Base64 encoding for multimodal inputs
- Terminal rendering via iTerm2 protocol or ASCII art
- AI image generation with async task management
- Progress tracking and automatic result downloading

## Common Development Tasks

### Testing Changes
```bash
# Run with mock provider for testing
./target/release/starlight -p mock -q "Test message"

# Debug mode for detailed logging
./target/release/starlight -d

# Run comprehensive test suite
./tests/comprehensive_test.sh

# Run specific test categories
./tests/comprehensive_test.sh session commands rag

# Run tests with options
./tests/comprehensive_test.sh -v              # Verbose output
./tests/comprehensive_test.sh -f              # Skip slow tests
./tests/comprehensive_test.sh -m              # Use mock provider
./tests/comprehensive_test.sh -r report.html  # Generate HTML report

# Test specific functionality
./test_help_system.sh
./test_clear_context.sh

# Run individual test suites
./tests/tests/01_session_mgmt.sh
USE_MOCK_PROVIDER=true ./tests/tests/01_session_mgmt.sh
VERBOSE=true ./tests/tests/01_session_mgmt.sh
```

### Adding New LLM Providers
1. Add provider configuration to `config.rs`
2. Update `config.example.yaml` with template
3. Provider is automatically supported via generic OpenAI client

### Adding New Commands
1. Add command to `handle_command` function in `main.rs`
2. Update command help text in help system
3. Consider session persistence for new data

### Debugging Session Issues
- Check session files in `chat_logs/` directory
- Use debug mode to see internal state
- Verify JSON structure if manually editing sessions

## Important Implementation Details

### Performance Optimizations
- Zero-copy string parsing where possible
- Async/await for concurrent operations
- Model caching to reduce API calls
- Efficient vector operations using `ndarray`

### Error Handling
- Comprehensive `anyhow` error handling
- Graceful degradation for optional features
- User-friendly error messages with context

### Memory Management
- Session data lazily loaded
- Vector stores kept in memory only for active PDFs
- Automatic cleanup of temporary resources

### Compatibility with R Version
- Identical configuration file format
- Compatible session JSON structure
- Same command set and behavior
- Shared data directories (`chat_logs/`, `image_gen/`)

## Testing

### Test Suite Location
The comprehensive test suite is located in the `tests/` directory:

```bash
tests/
├── comprehensive_test.sh    # Main test runner
├── lib/                    # Test utilities
│   ├── test_helpers.sh     # Core test functions
│   └── assertions.sh       # Assertion helpers
├── tests/                  # Individual test suites
│   ├── 01_session_mgmt.sh  # Session management
│   ├── 02_commands.sh      # Basic commands
│   ├── 03_rag.sh          # RAG functionality
│   ├── 04_image.sh        # Image processing
│   ├── 05_model_mgmt.sh   # Model management
│   ├── 06_memory.sh       # Memory management
│   ├── 07_workflows.sh    # Integration workflows
│   └── 08_error_handling.sh # Error handling
└── data/                  # Test data files
```

### Test Configuration
- Tests use `test.yaml` configuration file
- Environment variables: `VERBOSE`, `SKIP_SLOW_TESTS`, `USE_MOCK_PROVIDER`
- Requires `jq` for JSON parsing in tests
- Requires built binary: `cargo build --release`

### Test Categories
- `session`: Session creation, switching, deletion, persistence
- `commands`: Basic commands, CLI arguments, error cases
- `rag`: PDF loading, vector search, context retrieval
- `image`: Image processing, generation, display
- `model`: Model switching, provider configuration
- `memory`: Memory slots, context persistence
- `workflow`: Integration tests, end-to-end workflows
- `error`: Error conditions, edge cases

## Notes

- The `ui/` module contains terminal UI components but is currently not integrated into the main application due to architectural issues. The application uses simple color functions defined in `main.rs` instead.
- This Rust version provides 20x faster startup and 5x lower memory usage compared to the R version while maintaining full feature compatibility.
- Configuration uses YAML format compatible with the R version - you can copy the same config file between versions.
