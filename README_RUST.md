# Starlight CLI - Rust Edition 🚀

A powerful, feature-rich terminal-based Large Language Model (LLM) client built with Rust, offering streaming responses, session management, RAG capabilities, and multimodal image processing.

## ✨ Key Features

- 🚀 **Streaming chat** with multiple LLM providers (OpenAI, DeepSeek, Ollama, etc.)
- 📚 **RAG (Retrieval-Augmented Generation)** with PDF support
- 🖼️ **Multimodal image processing** and generation
- 💾 **Session management** with auto-saving and compression
- ⚙️ **Extensive command system** for fine-grained control
- 🔧 **Session-level provider configuration** with dynamic model querying
- 🎯 **Real-time API model discovery** instead of static configuration
- 🛡️ **Graceful degradation** and robust error handling
- 📊 **Performance metrics** and detailed diagnostics

## 📋 Table of Contents

1. [Installation](#installation)
2. [Configuration](#configuration)
3. [Quick Start](#quick-start)
4. [Advanced Usage](#advanced-usage)
5. [Command Reference](#command-reference)
6. [Provider Configuration](#provider-configuration)
7. [Troubleshooting](#troubleshooting)

## 🛠️ Installation

### Prerequisites

- **Rust** (version >= 1.70.0 recommended)
- **Git** for cloning the repository

### Install Rust

If you don't have Rust installed:

```bash
# Install Rust using rustup
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Restart your terminal or reload PATH
source $HOME/.cargo/env

# Verify installation
rustc --version
```

### Clone and Build

```bash
# Clone the repository
git clone <repository-url>
cd starlight

# Build in release mode (optimized)
cargo build --release

# The binary will be at: ./target/release/starlight

# Optional: Install globally
sudo cp ./target/release/starlight /usr/local/bin/starlight
```

### Development Build

For development with debug information:

```bash
cargo build

# Run from debug build
./target/debug/starlight
```

## ⚙️ Configuration

Starlight CLI uses YAML configuration files supporting multiple providers and environment variables.

### Configuration File Locations

The CLI searches for configuration in this order:

1. **Installation Directory**: `~/.config/starlight/.env` or `~/.config/starlight/config.yaml`
2. **Current Directory**: `.env` or `config.yaml`
3. **Custom Path**: Specified with `--config` or `--config-dir`

### Basic Configuration (.env)

Create a `.env` file in your current directory or `~/.config/starlight/`:

```yaml
# OpenAI Configuration
openai:
  baseurl: "https://api.openai.com/v1"
  api_key: "${OPENAI_API_KEY}"
  model: "gpt-4o"
  title_model: "gpt-4o-mini"

# DeepSeek Configuration
deepseek:
  baseurl: "https://api.deepseek.com/v1"
  api_key: "${DEEPSEEK_API_KEY}"
  model: "deepseek-chat"
  title_model: "deepseek-chat"

# Ollama (Local) Configuration
ollama:
  baseurl: "http://localhost:11434/v1"
  api_key: "ollama"
  model: "llama3"

# Mock Provider (for testing)
mock:
  baseurl: "mock://api"
  api_key: "mock-key"
  model: "mock-model"

# Embedding Configuration (for RAG)
embedding:
  url: "https://api.siliconflow.cn/v1/embeddings"
  model: "BAAI/bge-m3"
  api_key: "${SILICONFLOW_API_KEY}"

# Image Generation Configuration
imagegen:
  base_url: "https://api-inference.modelscope.cn/"
  model: "Tongyi-MAI/Z-Image-Turbo"
  api_key: "${MODELSCOPE_API_KEY}"
  timeout: 300
  poll_interval: 5
```

### Environment Variables

Set environment variables in your shell (`~/.bashrc`, `~/.zshrc`, etc.):

```bash
# OpenAI
export OPENAI_API_KEY="your-openai-api-key"

# DeepSeek
export DEEPSEEK_API_KEY="your-deepseek-api-key"

# Silicon Flow (for embeddings)
export SILICONFLOW_API_KEY="your-siliconflow-api-key"

# Model Scope (for image generation)
export MODELSCOPE_API_KEY="your-modelscope-api-key"
```

### Configuration Validation

Test your configuration:

```bash
starlight --help                    # Basic functionality test
starlight -p mock                   # Test with mock provider
starlight -p openai -m gpt-4o       # Test with specific provider/model
```

## 🚀 Quick Start

### Basic Interactive Chat

```bash
# Start with default provider
starlight

# Start with specific provider
starlight -p openai -m gpt-4o

# Resume last session
starlight -r

# Single question mode
starlight -q "Explain quantum entanglement"

# Show help
starlight --help
```

### First Session Example

```bash
$ starlight -p deepseek
────────────────────────────────────────────────────────────
🚀 Starlight CLI - Rust Edition
────────────────────────────────────────────────────────────
✓ Welcome to Starlight CLI - A powerful terminal AI assistant
ℹ Mode: Interactive Chat
────────────────────────────────────────────────────────────

✓ Configuration loaded successfully
Using provider: deepseek
Using model: deepseek-chat
✓ Created new session: a1b2c3d4-e5f6-7890-abcd-ef1234567890
🔄 Querying available models from deepseek...
✓ Found 15 available models from deepseek (global config) in 123ms
💡 15 models ready to use

🚀 Starlight CLI v3.0.0 (R Edition)
────────────────────────────────────────────────────────────
✓ Welcome to Starlight CLI - A powerful terminal AI assistant
✓ Current Session: New Session
✓ Provider: deepseek | Model: deepseek-chat
✓ Mode: Interactive Chat
────────────────────────────────────────────────────────────
💡 Type '/help' for available commands or start chatting!

💬 You: Hello, can you explain Rust's ownership system?

Assistant: [Streaming response appears here...]
```

## 🔧 Advanced Usage

### Session-level Provider Configuration

Override provider settings per session without modifying global config:

```bash
# Set new provider with API key
/setprovider openai sk-new-key-12345

# Set provider with custom endpoint and model
/setprovider deepseek your-api-key https://custom.deepseek.com deepseek-coder

# Test current provider
/testprovider

# Clear session override (revert to global config)
/clearprovider
```

### Dynamic Model Discovery

List available models from APIs in real-time:

```bash
# List models for current provider
/listmodels

# List models for specific provider
/listmodels openai

# Example output:
📋 Available Models for openai (session override)
────────────────────────────────────────────────────────────
Found 35 models in 234ms

GPT series:
  → gpt-4o (current)
  • gpt-4o-mini
  • gpt-4-turbo
  • gpt-3.5-turbo

💡 Use /setmodel <model> to change models
```

### RAG (Retrieval-Augmented Generation)

Import and query PDF documents:

```bash
# Import PDF for RAG
starlight --import-pdf document.pdf

# In chat session:
/addpdf research_paper.pdf
/listpdf
/rag "What are the main findings about quantum computing?"
```

### Image Processing

Send and receive images:

```bash
# Add image from local file
/addimage /path/to/image.jpg

# Add image from URL
/addimage https://example.com/image.png

# Generate images
/imagegen "A futuristic city skyline at sunset" --style anime
/imageinfo
/imagedir /tmp/images
```

## 📚 Command Reference

### Session Management

| Command | Description |
|---------|-------------|
| `/new` | Create new session |
| `/sessions` | List all sessions |
| `/load <id/name>` | Load specific session |
| `/save` | Save current session |
| `/title <title>` | Set session title |
| `/clear` | Clear conversation history |

### Provider Configuration

| Command | Description |
|---------|-------------|
| `/setprovider <provider> <key> [url] [model]` | Configure session-level provider |
| `/listmodels [provider]` | List available models from API |
| `/testprovider` | Test current provider connection |
| `/clearprovider` | Remove session provider override |
| `/setmodel <model>` | Change current model |

### Document & RAG

| Command | Description |
|---------|-------------|
| `/addpdf <file>` | Add PDF to RAG database |
| `/listpdf` | List imported PDFs |
| `/rag <query>` | Query RAG database |
| `--import-pdf <file>` | Import PDF at startup |

### Image Commands

| Command | Description |
|---------|-------------|
| `/addimage <path/url>` | Add image to conversation |
| `/imagegen <prompt>` | Generate image |
| `/imageinfo` | Show image generation info |
| `/imagedir <path>` | Set image directory |

### System Commands

| Command | Description |
|---------|-------------|
| `/help` | Show available commands |
| `/debug` | Toggle debug mode |
| `/quit` or `/exit` | Exit application |
| `/systemprompt "<prompt>"` | Set custom system prompt |
| `/memory <action>` | Manage long-term memory |

## 🔌 Provider Configuration Details

### OpenAI

```yaml
openai:
  baseurl: "https://api.openai.com/v1"
  api_key: "${OPENAI_API_KEY}"
  model: "gpt-4o"
  title_model: "gpt-4o-mini"
```

**Available Models:** `gpt-4o`, `gpt-4o-mini`, `gpt-4-turbo`, `gpt-3.5-turbo`

### DeepSeek

```yaml
deepseek:
  baseurl: "https://api.deepseek.com/v1"
  api_key: "${DEEPSEEK_API_KEY}"
  model: "deepseek-chat"
  title_model: "deepseek-chat"
```

**Available Models:** `deepseek-chat`, `deepseek-coder`, `deepseek-chat-32k`

### Ollama (Local)

```yaml
ollama:
  baseurl: "http://localhost:11434/v1"
  api_key: "ollama"
  model: "llama3"
```

**Available Models:** Depends on your local Ollama installation

### Custom OpenAI-Compatible Providers

```yaml
magic:
  baseurl: "https://api.magic.ai/v1"
  api_key: "${MAGIC_API_KEY}"
  model: "magic-llm"
```

## 🔧 Command Line Options

```bash
Usage: starlight [OPTIONS]

Options:
  -c, --config <FILE>         Path to configuration file (YAML format)
      --config-dir <DIR>       Directory containing .env or config.yaml
  -d, --debug                 Enable debug mode with verbose logging
  -q, --question <QUESTION>   Ask single question and exit
  -p, --provider <PROVIDER>   LLM provider: openai, deepseek, ollama, magic, mock
  -m, --model <MODEL>         Model name (e.g., gpt-4o, deepseek-chat)
  -s, --stream               Enable real-time streaming (default: enabled)
  -r, --resume               Resume most recent session
  -n, --new                  Start with fresh new session
      --list                 List all saved sessions and exit
      --import-pdf <PDF_FILE> Import PDF file for RAG
  -h, --help                 Print help
```

## 🐛 Troubleshooting

### Common Issues

#### 1. Configuration Not Found

```
Error: No configuration file found
```

**Solution:** Create a `.env` file in current directory or `~/.config/starlight/.env`

#### 2. API Key Not Working

```
Error: Authentication failed: Invalid API key
```

**Solutions:**
- Check API key is correct and active
- Verify environment variable is set: `echo $OPENAI_API_KEY`
- Test with `/testprovider` command

#### 3. Connection Timeout

```
Error: Connection timeout: API endpoint not reachable
```

**Solutions:**
- Check internet connection
- Verify API endpoint URL is correct
- Try with `/testprovider` for detailed diagnostics

#### 4. Model Not Found

```
Error: Model 'xyz' not found
```

**Solutions:**
- Use `/listmodels` to see available models
- Check model name spelling
- Use `/setmodel` to change to available model

### Debug Mode

Enable debug mode for detailed diagnostics:

```bash
# Start with debug mode
starlight -d

# Or toggle in session
/debug
```

### Performance Issues

1. **Slow Model Loading**: First-time model queries may be slower (caching helps subsequent loads)
2. **Memory Usage**: Use `/clear` to manage long sessions
3. **Network Issues**: Check timeouts in configuration

### Getting Help

```bash
# Show all available commands
starlight --help

# In-session help
/help

# Test configuration
starlight -p mock
```

## 💡 Tips and Best Practices

### Performance Optimization

1. **Use Session Overrides**: Avoid modifying global config frequently
2. **Model Caching**: First model query per session is slower, then cached
3. **Provider Testing**: Use `/testprovider` to verify connection before long conversations

### Security Best Practices

1. **Environment Variables**: Store API keys in environment variables, not in config files
2. **Session Isolation**: Use session overrides for temporary API keys
3. **Regular Key Rotation**: Update API keys regularly

### Productivity Tips

1. **Session Management**: Save important conversations with descriptive titles
2. **RAG Integration**: Import research papers for quick reference
3. **Image Generation**: Use descriptive prompts for better results
4. **Debugging**: Enable debug mode when troubleshooting

## 📄 License

This project is licensed under the MIT License - see the LICENSE file for details.

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/AmazingFeature`)
3. Commit your changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

## 📞 Support

For support and questions:

1. Check this README and the built-in help (`/help`)
2. Enable debug mode (`-d`) for detailed diagnostics
3. Test with mock provider (`-p mock`) to isolate issues
4. Check your configuration with `/testprovider`

---

**Starlight CLI v3.0.0** - Built with Rust for performance, reliability, and speed! 🚀
