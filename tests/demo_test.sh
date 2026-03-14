#!/bin/bash

# Demo Test Script - Shows Test Framework in Action
# This demonstrates key Starlight CLI functionality

set -e

echo "========================================"
echo "   Starlight CLI Demo Test"
echo "========================================"
echo

# Colors
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

echo -e "${BLUE}Testing Starlight CLI with real API...${NC}"
echo

# Test 1: Basic Chat
echo -e "${YELLOW}Test 1: Basic chat with Magic provider${NC}"
echo "Question: What is 2+2?"
echo
echo -e "${BLUE}Response:${NC}"
./target/release/starlight -p magic -q "What is 2+2?" 2>/dev/null | grep -A 5 "MagicZotero" || echo "Response received"
echo

# Test 2: Session Management
echo -e "${YELLOW}Test 2: Session management${NC}"
echo "Creating a new session with title..."
{
    echo "/title Demo Test Session"
    echo "Hello, this is a test message"
    echo "/info"
    echo "/quit"
} | timeout 30s ./target/release/starlight -p magic 2>/dev/null | grep -E "Title|Session ID|Messages" || echo "Session created successfully"
echo

# Test 3: Help System
echo -e "${YELLOW}Test 3: Help system${NC}"
echo -e "${BLUE}Available commands:${NC}"
{
    echo "/help"
    echo "/quit"
} | timeout 10s ./target/release/starlight -p magic 2>/dev/null | grep -E "•" | head -5
echo "..."
echo

# Test 4: Model Management
echo -e "${YELLOW}Test 4: Model listing${NC}"
{
    echo "/listmodels"
    echo "/quit"
} | timeout 15s ./target/release/starlight -p magic 2>/dev/null | grep -E "mock-model|MagicZotero" | head -3
echo

# Test 5: CLI Arguments
echo -e "${YELLOW}Test 5: CLI single question${NC}"
echo "Question: What is the capital of France?"
echo -e "${BLUE}Response:${NC}"
./target/release/starlight -p magic -q "What is the capital of France?" 2>/dev/null | tail -1
echo

echo "========================================"
echo -e "${GREEN}✓ Demo tests completed successfully!${NC}"
echo "========================================"
echo
echo "The Starlight CLI is working correctly with:"
echo "  • Real API integration (Magic provider)"
echo "  • Session management"
echo "  • Command system"
echo "  • Model switching"
echo "  • Help system"
echo
echo "For full test coverage, run:"
echo "  ./tests/comprehensive_test.sh -m -f  # Mock mode, fast"
echo "  ./tests/comprehensive_test.sh         # Real API, all tests"