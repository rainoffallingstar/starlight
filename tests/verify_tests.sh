#!/bin/bash

# Verify Test Framework
# Simple script to verify the test framework is set up correctly

set -e

echo "========================================"
echo "   Starlight CLI Test Framework Verify"
echo "========================================"
echo

# Colors
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
NC='\033[0m'

# Check prerequisites
echo "Checking prerequisites..."

# Check if we're in the right directory
if [ ! -f "Cargo.toml" ]; then
    echo -e "${RED}Error: Not in Starlight CLI root directory${NC}"
    echo "Please run this script from the project root"
    exit 1
fi

# Check if Starlight is built
needs_build=0
if [ ! -f "target/release/starlight" ]; then
    needs_build=1
else
    if [ "Cargo.toml" -nt "target/release/starlight" ]; then
        needs_build=1
    fi
    if [ -n "$(find src -type f -newer target/release/starlight 2>/dev/null | head -n 1)" ]; then
        needs_build=1
    fi
fi

if [ "$needs_build" -eq 1 ]; then
    echo -e "${YELLOW}Warning: Starlight CLI not built (or out of date)${NC}"
    echo "Building now..."
    cargo build --release
    echo -e "${GREEN}✓ Build complete${NC}"
else
    echo -e "${GREEN}✓ Starlight CLI binary found${NC}"
fi

# Check test configuration
if [ -f "test.yaml" ]; then
    echo -e "${GREEN}✓ Test configuration found${NC}"
else
    echo -e "${RED}Error: test.yaml not found${NC}"
    echo "Please create test.yaml with API configuration"
    exit 1
fi

# Check test directory structure
echo
echo "Checking test directory structure..."

test_dirs=("tests" "tests/lib" "tests/tests" "tests/data" "tests/reports")
for dir in "${test_dirs[@]}"; do
    if [ -d "$dir" ]; then
        echo -e "${GREEN}✓ $dir${NC}"
    else
        if [ "$dir" = "tests/reports" ]; then
            mkdir -p "$dir"
            echo -e "${YELLOW}⚠ $dir missing (created)${NC}"
        else
            echo -e "${RED}✗ $dir missing${NC}"
            exit 1
        fi
    fi
done

# Check test files
echo
echo "Checking test files..."

test_files=(
    "tests/comprehensive_test.sh"
    "tests/lib/test_helpers.sh"
    "tests/lib/assertions.sh"
    "tests/tests/01_session_mgmt.sh"
    "tests/tests/02_commands.sh"
    "tests/tests/03_rag.sh"
    "tests/tests/04_image.sh"
    "tests/tests/05_model_mgmt.sh"
    "tests/tests/06_memory.sh"
    "tests/tests/07_workflows.sh"
    "tests/tests/08_error_handling.sh"
)

for file in "${test_files[@]}"; do
    if [ -f "$file" ]; then
        echo -e "${GREEN}✓ $file${NC}"
    else
        echo -e "${RED}✗ $file missing${NC}"
        exit 1
    fi
done

# Check file permissions
echo
echo "Checking file permissions..."
for file in "${test_files[@]}"; do
    if [ -x "$file" ]; then
        echo -e "${GREEN}✓ $file is executable${NC}"
    else
        echo -e "${YELLOW}⚠ $file is not executable${NC}"
    fi
done

# Check dependencies
echo
echo "Checking dependencies..."

if command -v jq &> /dev/null; then
    echo -e "${GREEN}✓ jq installed${NC}"
else
    echo -e "${YELLOW}⚠ jq not installed (required for some tests)${NC}"
    echo "Install with: sudo apt-get install jq  # Ubuntu/Debian"
    echo "           brew install jq           # macOS"
fi

if command -v python3 &> /dev/null; then
    echo -e "${GREEN}✓ python3 installed${NC}"
else
    echo -e "${YELLOW}⚠ python3 not installed (optional for test data)${NC}"
fi

# Test basic functionality
echo
echo "Testing basic functionality..."

# Test help command
if ./target/release/starlight --help &> /dev/null; then
    echo -e "${GREEN}✓ Starlight CLI help command works${NC}"
else
    echo -e "${RED}✗ Starlight CLI help command failed${NC}"
    exit 1
fi

# Test mock provider
echo "Testing mock provider..."
output=$(echo "/help" | timeout 10s ./target/release/starlight -p mock 2>/dev/null)
if echo "$output" | grep -q "Available Commands"; then
    echo -e "${GREEN}✓ Mock provider works${NC}"
else
    echo -e "${RED}✗ Mock provider failed${NC}"
    exit 1
fi

# Check test data
echo
echo "Checking test data..."
if [ -f "tests/data/test_prompts.txt" ]; then
    echo -e "${GREEN}✓ Test prompts found${NC}"
else
    echo -e "${YELLOW}⚠ Test prompts not found${NC}"
fi

# Summary
echo
echo "========================================"
echo -e "${GREEN}✓ Test framework verification complete!${NC}"
echo "========================================"
echo
echo "Next steps:"
echo "1. Run a quick test: ./tests/comprehensive_test.sh -m -f"
echo "2. Run full tests: ./tests/comprehensive_test.sh"
echo "3. View test options: ./tests/comprehensive_test.sh --help"
echo
echo "For detailed documentation, see: tests/README.md"
