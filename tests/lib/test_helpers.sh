#!/bin/bash

# Test Helper Functions for Starlight CLI
# Common utilities used across all test scripts

# Color codes for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

# Test statistics
TEST_COUNT=0
PASS_COUNT=0
FAIL_COUNT=0
SKIP_COUNT=0
ERRORS=""

# Test configuration
TEST_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
STARLIGHT_BIN="${TEST_DIR}/target/release/starlight"

# Verify binary exists
if [ ! -f "$STARLIGHT_BIN" ]; then
    # Try alternative paths
    if [ -f "${TEST_DIR}/starlight" ]; then
        STARLIGHT_BIN="${TEST_DIR}/starlight"
    elif [ -f "${TEST_DIR}/target/debug/starlight" ]; then
        STARLIGHT_BIN="${TEST_DIR}/target/debug/starlight"
    else
        log_error "Starlight binary not found. Please build the project first with: cargo build --release"
        exit 1
    fi
fi
TEST_CONFIG="${TEST_DIR}/test.yaml"
TEST_DATA_DIR="${TEST_DIR}/tests/data"
TEST_REPORTS_DIR="${TEST_DIR}/tests/reports"
CHAT_LOGS_DIR="${TEST_DIR}/chat_logs"
IMAGE_GEN_DIR="${TEST_DIR}/image_gen"

# Backup original data
BACKUP_DIR="${TEST_DIR}/tests/backup_$(date +%Y%m%d_%H%M%S)"

# Logging functions
log_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

log_success() {
    echo -e "${GREEN}[PASS]${NC} $1"
}

log_warning() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

log_error() {
    echo -e "${RED}[FAIL]${NC} $1"
}

log_skip() {
    echo -e "${CYAN}[SKIP]${NC} $1"
}

# Test assertion functions
assert_success() {
    local test_name="$1"
    local command="$2"
    local expected_pattern="${3:-}"

    TEST_COUNT=$((TEST_COUNT + 1))

    log_info "Testing: $test_name"

    # Run command with timeout
    if timeout 30s bash -c "$command" >/dev/null 2>&1; then
        if [ -n "$expected_pattern" ]; then
            output=$(timeout 30s bash -c "$command" 2>&1)
            if echo "$output" | grep -q "$expected_pattern"; then
                log_success "$test_name"
                PASS_COUNT=$((PASS_COUNT + 1))
                return 0
            else
                log_error "$test_name - Expected pattern not found: $expected_pattern"
                log_error "Output: $output"
                FAIL_COUNT=$((FAIL_COUNT + 1))
                ERRORS="$ERRORS\n$test_name: Expected pattern not found"
                return 1
            fi
        else
            log_success "$test_name"
            PASS_COUNT=$((PASS_COUNT + 1))
            return 0
        fi
    else
        log_error "$test_name - Command failed"
        FAIL_COUNT=$((FAIL_COUNT + 1))
        ERRORS="$ERRORS\n$test_name: Command failed"
        return 1
    fi
}

assert_contains() {
    local test_name="$1"
    local command="$2"
    local expected_text="$3"

    TEST_COUNT=$((TEST_COUNT + 1))

    log_info "Testing: $test_name"

    output=$(timeout 30s bash -c "$command" 2>&1)
    if echo "$output" | grep -q "$expected_text"; then
        log_success "$test_name"
        PASS_COUNT=$((PASS_COUNT + 1))
        return 0
    else
        log_error "$test_name - Expected text not found: $expected_text"
        log_error "Output: $output"
        FAIL_COUNT=$((FAIL_COUNT + 1))
        ERRORS="$ERRORS\n$test_name: Expected text not found"
        return 1
    fi
}

assert_file_exists() {
    local test_name="$1"
    local file_path="$2"

    TEST_COUNT=$((TEST_COUNT + 1))

    log_info "Testing: $test_name"

    if [ -f "$file_path" ]; then
        log_success "$test_name"
        PASS_COUNT=$((PASS_COUNT + 1))
        return 0
    else
        log_error "$test_name - File not found: $file_path"
        FAIL_COUNT=$((FAIL_COUNT + 1))
        ERRORS="$ERRORS\n$test_name: File not found"
        return 1
    fi
}

assert_session_count() {
    local test_name="$1"
    local expected_count="$2"

    TEST_COUNT=$((TEST_COUNT + 1))

    log_info "Testing: $test_name"

    actual_count=$(ls -1 "$CHAT_LOGS_DIR"/chat_*.json 2>/dev/null | wc -l)
    if [ "$actual_count" -eq "$expected_count" ]; then
        log_success "$test_name"
        PASS_COUNT=$((PASS_COUNT + 1))
        return 0
    else
        log_error "$test_name - Expected $expected_count sessions, found $actual_count"
        FAIL_COUNT=$((FAIL_COUNT + 1))
        ERRORS="$ERRORS\n$test_name: Session count mismatch"
        return 1
    fi
}

# Command execution helpers
run_starlight() {
    local commands="$1"
    local config_file="${2:-$TEST_CONFIG}"
    local provider="${3:-}"
    local model="${4:-}"

    # Build the command (use arrays to avoid shell-quoting bugs)
    local -a cmd=("$STARLIGHT_BIN")
    if [ -z "$provider" ] && [ "$USE_MOCK_PROVIDER" = true ]; then
        provider="mock"
    fi

    if [ -n "$config_file" ] && [ -f "$config_file" ]; then
        cmd+=(--config "$config_file")
    fi

    if [ -n "$provider" ]; then
        cmd+=(-p "$provider")
    fi

    if [ -n "$model" ]; then
        cmd+=(-m "$model")
    fi

    # Create temporary file for commands
    local temp_cmd_file=$(mktemp)
    echo -e "$commands\n/quit" > "$temp_cmd_file"

    # Run with timeout
    timeout 60s "${cmd[@]}" < "$temp_cmd_file" 2>/dev/null
    local exit_code=$?

    rm -f "$temp_cmd_file"

    return $exit_code
}

run_starlight_with_output() {
    local commands="$1"
    local config_file="${2:-$TEST_CONFIG}"
    local provider="${3:-}"
    local model="${4:-}"

    # Build the command (use arrays to avoid shell-quoting bugs)
    local -a cmd=("$STARLIGHT_BIN")
    if [ -z "$provider" ] && [ "$USE_MOCK_PROVIDER" = true ]; then
        provider="mock"
    fi

    if [ -n "$config_file" ] && [ -f "$config_file" ]; then
        cmd+=(--config "$config_file")
    fi

    if [ -n "$provider" ]; then
        cmd+=(-p "$provider")
    fi

    if [ -n "$model" ]; then
        cmd+=(-m "$model")
    fi

    # Create temporary file for commands
    local temp_cmd_file=$(mktemp)
    echo -e "$commands\n/quit" > "$temp_cmd_file"

    # Run with timeout and capture output
    output=$(timeout 60s "${cmd[@]}" < "$temp_cmd_file" 2>&1)
    local exit_code=$?

    rm -f "$temp_cmd_file"

    echo "$output"
    return $exit_code
}

run_starlight_single_question() {
    local question="$1"
    local config_file="${2:-$TEST_CONFIG}"
    local provider="${3:-magic}"

    # Build the command (use arrays to avoid shell-quoting bugs)
    local -a cmd=("$STARLIGHT_BIN" -q "$question")
    if [ -z "$provider" ] && [ "$USE_MOCK_PROVIDER" = true ]; then
        provider="mock"
    fi

    if [ -n "$config_file" ] && [ -f "$config_file" ]; then
        cmd+=(--config "$config_file")
    fi

    if [ -n "$provider" ]; then
        cmd+=(-p "$provider")
    fi

    # Run with timeout
    timeout 30s "${cmd[@]}" 2>/dev/null
}

# Test setup and teardown
setup_test_environment() {
    log_info "Setting up test environment..."

    # Create backup of existing data
    mkdir -p "$BACKUP_DIR"

    if [ -d "$CHAT_LOGS_DIR" ] && [ "$(ls -A "$CHAT_LOGS_DIR" 2>/dev/null)" ]; then
        cp -r "$CHAT_LOGS_DIR" "$BACKUP_DIR/"
    fi

    if [ -d "$IMAGE_GEN_DIR" ] && [ "$(ls -A "$IMAGE_GEN_DIR" 2>/dev/null)" ]; then
        cp -r "$IMAGE_GEN_DIR" "$BACKUP_DIR/"
    fi

    # Create directories if they don't exist
    mkdir -p "$CHAT_LOGS_DIR"
    mkdir -p "$IMAGE_GEN_DIR"
    mkdir -p "$TEST_REPORTS_DIR"
    rm -f "$TEST_REPORTS_DIR/suite_stats.txt"

    # Build Starlight if needed
    if [ ! -f "$STARLIGHT_BIN" ]; then
        log_info "Building Starlight CLI..."
        cd "$TEST_DIR"
        cargo build --release || {
            log_error "Failed to build Starlight CLI"
            exit 1
        }
    fi

    # Verify test configuration exists
    if [ ! -f "$TEST_CONFIG" ]; then
        log_error "Test configuration not found: $TEST_CONFIG"
        exit 1
    fi

    log_success "Test environment ready"
}

cleanup_test_environment() {
    log_info "Cleaning up test environment..."

    # Remove test sessions (keeping backup)
    if [ -d "$CHAT_LOGS_DIR" ]; then
        rm -f "$CHAT_LOGS_DIR"/chat_*.json
    fi

    # Remove test images (keeping backup)
    if [ -d "$IMAGE_GEN_DIR" ]; then
        find "$IMAGE_GEN_DIR" -name "*.png" -o -name "*.jpg" -o -name "*.jpeg" 2>/dev/null | while read file; do
            # Only remove files created during test (check timestamp)
            if [ "$file" -nt "$BACKUP_DIR" ] 2>/dev/null; then
                rm -f "$file"
            fi
        done
    fi

    log_info "Backup kept at: $BACKUP_DIR"
}

# Save suite statistics for aggregation
save_suite_stats() {
    local stats_file="$TEST_REPORTS_DIR/suite_stats.txt"
    cat > "$stats_file" << EOF
SUITE_TESTS=$TEST_COUNT
SUITE_PASSED=$PASS_COUNT
SUITE_FAILED=$FAIL_COUNT
SUITE_SKIPPED=$SKIP_COUNT
EOF
}

generate_test_report() {
    local report_file="$TEST_REPORTS_DIR/test_report_$(date +%Y%m%d_%H%M%S).txt"

    cat > "$report_file" << EOF
=== Starlight CLI Test Report ===
Date: $(date)
Configuration: $TEST_CONFIG

Test Summary:
- Total Tests: $TEST_COUNT
- Passed: $PASS_COUNT
- Failed: $FAIL_COUNT
- Skipped: $SKIP_COUNT
- Success Rate: $(( PASS_COUNT * 100 / TEST_COUNT ))%

EOF

    if [ $FAIL_COUNT -gt 0 ]; then
        cat >> "$report_file" << EOF
Failed Tests:
$ERRORS

EOF
    fi

    cat >> "$report_file" << EOF
Test Environment:
- Starlight Binary: $STARLIGHT_BIN
- Test Data Directory: $TEST_DATA_DIR
- Chat Logs Directory: $CHAT_LOGS_DIR
- Backup Directory: $BACKUP_DIR

EOF

    log_success "Test report generated: $report_file"

    # Print summary
    echo
    echo "=== Test Summary ==="
    echo "Total Tests: $TEST_COUNT"
    echo "Passed: $PASS_COUNT"
    echo "Failed: $FAIL_COUNT"
    echo "Skipped: $SKIP_COUNT"
    echo "Success Rate: $(( PASS_COUNT * 100 / TEST_COUNT ))%"
    echo

    if [ $FAIL_COUNT -gt 0 ]; then
        echo "Failed tests:"
        echo -e "$ERRORS"
        echo
    fi
}

# Simple JSON parser for extracting values without jq
json_get() {
    local json="$1"
    local key="$2"
    local default="${3:-}"

    # Use sed/grep to extract value (simple implementation)
    echo "$json" | sed -n "s/.*\"$key\":[[:space:]]*\"\([^\"]*\)\".*/\1/p" | head -1
}

json_get_number() {
    local json="$1"
    local key="$2"
    local default="${3:-0}"

    # Use sed/grep to extract number
    echo "$json" | sed -n "s/.*\"$key\":[[:space:]]*\([0-9]*\).*/\1/p" | head -1
}

# Check prerequisites
check_prerequisites() {
    # Check if Rust and Cargo are installed
    if ! command -v cargo &> /dev/null; then
        log_error "Rust/Cargo not installed. Please install Rust first."
        exit 1
    fi

    # Check if test configuration exists
    if [ ! -f "$TEST_CONFIG" ]; then
        log_error "Test configuration not found: $TEST_CONFIG"
        exit 1
    fi

    # Check if test data directory exists
    if [ ! -d "$TEST_DATA_DIR" ]; then
        mkdir -p "$TEST_DATA_DIR"
        log_warning "Test data directory created: $TEST_DATA_DIR"
    fi

    # Note: jq is optional now
    if ! command -v jq &> /dev/null; then
        log_warning "jq not installed, using built-in JSON parser"
    fi
}

# Wait for user input (useful for debugging)
wait_for_input() {
    echo -e "${YELLOW}Press Enter to continue...${NC}"
    read -r
}

# Export functions for use in test scripts
export -f log_info log_success log_warning log_error log_skip
export -f assert_success assert_contains assert_file_exists assert_session_count
export -f run_starlight run_starlight_with_output run_starlight_single_question
export -f setup_test_environment cleanup_test_environment generate_test_report
export -f check_prerequisites wait_for_input

# Export variables
export TEST_DIR STARLIGHT_BIN TEST_CONFIG TEST_DATA_DIR TEST_REPORTS_DIR
export CHAT_LOGS_DIR IMAGE_GEN_DIR BACKUP_DIR
export RED GREEN YELLOW BLUE CYAN NC
export TEST_COUNT PASS_COUNT FAIL_COUNT SKIP_COUNT ERRORS
