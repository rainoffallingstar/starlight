#!/bin/bash

# Starlight CLI Rust Version Installation Script

set -e

echo "🚀 Installing Starlight CLI (Rust Version)..."
echo "================================================="

# Check if Rust is installed
if ! command -v cargo &> /dev/null; then
    echo "❌ Rust is not installed. Please install Rust first:"
    echo "   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    echo "   source ~/.cargo/env"
    exit 1
fi

echo "✅ Rust is installed: $(cargo --version)"

# Build the project
echo "🔨 Building Starlight CLI..."
cargo build --release

# Create symlink for easy access
if [ -w "/usr/local/bin" ]; then
    echo "📦 Creating symlink in /usr/local/bin..."
    sudo ln -sf "$(pwd)/target/release/starlight" /usr/local/bin/starlight
    echo "✅ Starlight CLI installed to /usr/local/bin/starlight"
else
    echo "📦 Add to PATH manually:"
    echo "   export PATH=\"$(pwd)/target/release:\$PATH\""
    echo "   Or run: ./target/release/starlight"
fi

# Create config directory
mkdir -p ~/.config/starlight

# Copy example config if it doesn't exist
if [ ! -f ~/.config/starlight/config.yaml ] && [ ! -f ~/.config/starlight/.env ]; then
    echo "📄 Creating default configuration..."
    if [ -f "config.example.yaml" ]; then
        cp config.example.yaml ~/.config/starlight/config.yaml
    else
        cp config.yaml ~/.config/starlight/config.yaml
    fi
    echo "✅ Configuration created at ~/.config/starlight/config.yaml"
    echo "⚠️  Please edit the configuration file to add your API keys (prefer env vars)"
fi

echo ""
echo "🎉 Installation complete!"
echo ""
echo "Usage:"
echo "  starlight                    # Start interactive mode"
echo "  starlight -q 'Hello'        # Single question"
echo "  starlight --help           # Show all options"
echo ""
echo "Configuration: ~/.config/starlight/config.yaml"
