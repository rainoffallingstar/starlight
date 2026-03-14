#!/bin/bash

# Script to check binary size optimization results

set -e

echo "=== Starlight Rust CLI Binary Size Optimization ==="
echo

# Build in release mode with optimizations
echo "Building optimized release binary..."
cargo build --release

BINARY_PATH="target/release/starlight"

if [ -f "$BINARY_PATH" ]; then
    # Get file size in different formats
    SIZE_BYTES=$(wc -c < "$BINARY_PATH")
    SIZE_KB=$(echo "scale=2; $SIZE_BYTES / 1024" | bc)
    SIZE_MB=$(echo "scale=2; $SIZE_BYTES / (1024 * 1024)" | bc)

    echo "Binary size results:"
    echo "  File: $BINARY_PATH"
    echo "  Size: ${SIZE_BYTES} bytes"
    echo "  Size: ${SIZE_KB} KB"
    echo "  Size: ${SIZE_MB} MB"
    echo

    # Check if strip worked
    if command -v file >/dev/null 2>&1; then
        echo "Binary info:"
        file "$BINARY_PATH"
        echo
    fi

    # Compare with typical thresholds
    if [ "$SIZE_BYTES" -lt 5242880 ]; then  # < 5MB
        echo "✅ Binary size is excellent (< 5MB)"
    elif [ "$SIZE_BYTES" -lt 10485760 ]; then  # < 10MB
        echo "✅ Binary size is good (< 10MB)"
    elif [ "$SIZE_BYTES" -lt 20971520 ]; then  # < 20MB
        echo "⚠️  Binary size is acceptable (< 20MB)"
    else
        echo "❌ Binary size is large (> 20MB)"
    fi
    echo

    # Check dependencies size
    if command -v cargo-bloat >/dev/null 2>&1; then
        echo "Analyzing dependencies (requires cargo-bloat):"
        cargo bloat --release --crates
        echo
    else
        echo "Install cargo-bloat for detailed size analysis:"
        echo "  cargo install cargo-bloat"
        echo
    fi

else
    echo "❌ Binary not found at $BINARY_PATH"
    exit 1
fi

# Check for further optimization opportunities
echo "Optimization tips:"
echo "  - Consider using 'cargo-audit' to check for unused dependencies"
echo "  - Use 'cargo-strip' to remove symbols if not already stripped"
echo "  - UPX compression can further reduce size (at runtime cost)"
echo

echo "Done."