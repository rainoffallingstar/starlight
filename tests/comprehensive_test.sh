#!/bin/bash

# Comprehensive Test Runner for Starlight CLI
# Executes all test suites and generates a consolidated report

set -e

# Source test helpers
source "$(dirname "${BASH_SOURCE[0]}")/lib/test_helpers.sh"

# Default configuration
RUN_ALL_TESTS=true
TEST_CATEGORIES=""
VERBOSE=false
SKIP_SLOW_TESTS=false
GENERATE_HTML_REPORT=false
USE_MOCK_PROVIDER=false

# Test categories mapping
declare -A TEST_FILES=(
    ["session"]="01_session_mgmt.sh"
    ["commands"]="02_commands.sh"
    ["rag"]="03_rag.sh"
    ["image"]="04_image.sh"
    ["model"]="05_model_mgmt.sh"
    ["memory"]="06_memory.sh"
    ["workflow"]="07_workflows.sh"
    ["error"]="08_error_handling.sh"
)

# Colors for output
BLUE='\033[0;34m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
CYAN='\033[0;36m'
BOLD='\033[1m'
NC='\033[0m' # No Color

# Global test statistics
TOTAL_SUITES=0
TOTAL_TESTS=0
TOTAL_PASSED=0
TOTAL_FAILED=0
TOTAL_SKIPPED=0
FAILED_SUITES=""

# Usage information
show_usage() {
    cat << EOF
Usage: $0 [OPTIONS] [TEST_CATEGORIES...]

Comprehensive test runner for Starlight CLI

TEST_CATEGORIES:
    session      Session management tests
    commands     Basic command tests
    rag          RAG (PDF processing) tests
    image        Image processing tests
    model        Model management tests
    memory       Memory management tests
    workflow     Integration workflow tests
    error        Error handling tests

    If no categories specified, all tests will be run.

OPTIONS:
    -h, --help              Show this help message
    -v, --verbose           Enable verbose output
    -f, --fast              Skip slow tests (image generation, API calls)
    -m, --mock              Use mock provider instead of real API
    -r, --report FILE       Generate HTML report to FILE
    -c, --config FILE       Use custom configuration file
    --list-suites           List all test suites without running

EXAMPLES:
    $0                                    # Run all tests
    $0 session commands                   # Run only specific categories
    $0 -v -f                             # Run all tests with verbose output, skip slow tests
    $0 -m -r report.html                 # Use mock provider and generate HTML report

EOF
}

# Parse command line arguments
parse_arguments() {
    while [[ $# -gt 0 ]]; do
        case $1 in
            -h|--help)
                show_usage
                exit 0
                ;;
            -v|--verbose)
                VERBOSE=true
                shift
                ;;
            -f|--fast)
                SKIP_SLOW_TESTS=true
                shift
                ;;
            -m|--mock)
                USE_MOCK_PROVIDER=true
                shift
                ;;
            -r|--report)
                GENERATE_HTML_REPORT=true
                HTML_REPORT_FILE="$2"
                shift 2
                ;;
            -c|--config)
                TEST_CONFIG="$2"
                shift 2
                ;;
            --list-suites)
                echo "Available test suites:"
                for category in "${!TEST_FILES[@]}"; do
                    echo "  - $category: ${TEST_FILES[$category]}"
                done
                exit 0
                ;;
            -*)
                echo "Unknown option: $1" >&2
                show_usage
                exit 1
                ;;
            *)
                TEST_CATEGORIES="$TEST_CATEGORIES $1"
                shift
                ;;
        esac
    done

    # Default to all categories if none specified
    if [ -z "$TEST_CATEGORIES" ]; then
        RUN_ALL_TESTS=true
    else
        RUN_ALL_TESTS=false
    fi
}

# Print header
print_header() {
    echo -e "${BOLD}${BLUE}========================================${NC}"
    echo -e "${BOLD}${BLUE}   Starlight CLI Comprehensive Test    ${NC}"
    echo -e "${BOLD}${BLUE}========================================${NC}"
    echo
    echo -e "Date: $(date)"
    echo -e "Configuration: ${CYAN}$TEST_CONFIG${NC}"
    echo -e "Test Directory: ${CYAN}$TEST_DIR${NC}"
    echo

    if [ "$USE_MOCK_PROVIDER" = true ]; then
        echo -e "${YELLOW}Mode: Mock Provider (No real API calls)${NC}"
    else
        echo -e "${GREEN}Mode: Real API (Using configured provider)${NC}"
    fi

    if [ "$SKIP_SLOW_TESTS" = true ]; then
        echo -e "${YELLOW}Skipping slow tests (image generation, etc.)${NC}"
    fi

    echo
}

# Print suite header
print_suite_header() {
    local suite_name="$1"
    local suite_file="$2"

    echo -e "${BOLD}${CYAN}Running Test Suite: $suite_name${NC}"
    echo -e "${CYAN}File: $suite_file${NC}"
    echo -e "${CYAN}----------------------------------------${NC}"
}

# Print suite result
print_suite_result() {
    local suite_name="$1"
    local exit_code="$2"
    local duration="$3"

    if [ $exit_code -eq 0 ]; then
        echo -e "\n${GREEN}✓ $suite_name: PASSED${NC} (${duration}s)"
    else
        echo -e "\n${RED}✗ $suite_name: FAILED${NC} (${duration}s)"
        FAILED_SUITES="$FAILED_SUITES $suite_name"
    fi

    echo
}

# Run a single test suite
run_test_suite() {
    local category="$1"
    local suite_file="${TEST_FILES[$category]}"
    local suite_path="$TEST_DIR/tests/tests/$suite_file"

    if [ ! -f "$suite_path" ]; then
        log_error "Test suite not found: $suite_path"
        return 1
    fi

    print_suite_header "$category" "$suite_file"

    # Capture suite statistics
    local suite_start_time=$(date +%s)
    rm -f "$TEST_REPORTS_DIR/suite_stats.txt"

    # Set environment variables for the test suite
    export VERBOSE
    export SKIP_SLOW_TESTS
    export USE_MOCK_PROVIDER

    # Run the test suite
    set +e
    local exit_code=0
    if [ "$VERBOSE" = true ]; then
        bash "$suite_path"
        exit_code=$?
    else
        # Suppress output except for errors
        local output
        output=$(bash "$suite_path" 2>&1)
        exit_code=$?
        if [ $exit_code -ne 0 ]; then
            echo "$output"
        fi
    fi
    set -e

    local suite_end_time=$(date +%s)
    local suite_duration=$((suite_end_time - suite_start_time))

    # Collect statistics from the test suite
    if [ -f "$TEST_REPORTS_DIR/suite_stats.txt" ]; then
        source "$TEST_REPORTS_DIR/suite_stats.txt"
        TOTAL_TESTS=$((TOTAL_TESTS + SUITE_TESTS))
        TOTAL_PASSED=$((TOTAL_PASSED + SUITE_PASSED))
        TOTAL_FAILED=$((TOTAL_FAILED + SUITE_FAILED))
        TOTAL_SKIPPED=$((TOTAL_SKIPPED + SUITE_SKIPPED))
        rm -f "$TEST_REPORTS_DIR/suite_stats.txt"
    fi

    TOTAL_SUITES=$((TOTAL_SUITES + 1))

    print_suite_result "$category" $exit_code $suite_duration

    return $exit_code
}

# Generate HTML report
generate_html_report() {
    local report_file="${HTML_REPORT_FILE:-test_report.html}"
    local report_path="$TEST_REPORTS_DIR/$report_file"

    cat > "$report_path" << EOF
<!DOCTYPE html>
<html>
<head>
    <title>Starlight CLI Test Report</title>
    <style>
        body { font-family: Arial, sans-serif; margin: 20px; background-color: #f5f5f5; }
        .container { max-width: 1200px; margin: 0 auto; background: white; padding: 20px; border-radius: 8px; box-shadow: 0 2px 4px rgba(0,0,0,0.1); }
        h1 { color: #333; border-bottom: 2px solid #007bff; padding-bottom: 10px; }
        h2 { color: #495057; margin-top: 30px; }
        .summary { display: flex; gap: 20px; margin: 20px 0; }
        .metric { flex: 1; padding: 20px; border-radius: 5px; text-align: center; }
        .metric.total { background: #e9ecef; }
        .metric.passed { background: #d4edda; color: #155724; }
        .metric.failed { background: #f8d7da; color: #721c24; }
        .metric.skipped { background: #fff3cd; color: #856404; }
        .suite { margin: 10px 0; padding: 10px; border-left: 4px solid #ddd; }
        .suite.passed { border-left-color: #28a745; }
        .suite.failed { border-left-color: #dc3545; }
        .progress-bar { width: 100%; height: 20px; background: #e9ecef; border-radius: 10px; overflow: hidden; margin: 10px 0; }
        .progress-fill { height: 100%; background: linear-gradient(to right, #28a745 var(--success), #dc3545 var(--failure)); }
        .timestamp { color: #6c757d; font-size: 0.9em; }
    </style>
</head>
<body>
    <div class="container">
        <h1>🚀 Starlight CLI Test Report</h1>
        <p class="timestamp">Generated on $(date)</p>

        <div class="summary">
            <div class="metric total">
                <h3>$TOTAL_TESTS</h3>
                <p>Total Tests</p>
            </div>
            <div class="metric passed">
                <h3>$TOTAL_PASSED</h3>
                <p>Passed</p>
            </div>
            <div class="metric failed">
                <h3>$TOTAL_FAILED</h3>
                <p>Failed</p>
            </div>
            <div class="metric skipped">
                <h3>$TOTAL_SKIPPED</h3>
                <p>Skipped</p>
            </div>
        </div>

        <div class="progress-bar">
            <div class="progress-fill" style="--success: $((TOTAL_PASSED * 100 / TOTAL_TESTS))%; --failure: $((TOTAL_FAILED * 100 / TOTAL_TESTS))%"></div>
        </div>

        <h2>Test Configuration</h2>
        <ul>
            <li><strong>Configuration:</strong> $TEST_CONFIG</li>
            <li><strong>Test Directory:</strong> $TEST_DIR</li>
            <li><strong>Provider:</strong> $([ "$USE_MOCK_PROVIDER" = true ] && echo "Mock Provider" || echo "Real API")</li>
            <li><strong>Skip Slow Tests:</strong> $SKIP_SLOW_TESTS</li>
        </ul>

        <h2>Test Suites ($TOTAL_SUITES)</h2>
EOF

    # Add test suite results (this would need to be collected during execution)
    for category in "${!TEST_FILES[@]}"; do
        echo "        <div class='suite passed'>
            <h3>$category</h3>
            <p>Tests: ${TEST_FILES[$category]}</p>
        </div>" >> "$report_path"
    done

    cat >> "$report_path" << EOF
    </div>
</body>
</html>
EOF

    echo -e "\n${GREEN}HTML report generated: $report_path${NC}"
}

# Generate final summary
generate_final_summary() {
    echo -e "${BOLD}${BLUE}========================================${NC}"
    echo -e "${BOLD}${BLUE}        Final Test Summary             ${NC}"
    echo -e "${BOLD}${BLUE}========================================${NC}"
    echo
    echo -e "Total Test Suites: ${CYAN}$TOTAL_SUITES${NC}"
    echo -e "Total Tests Run:    ${CYAN}$TOTAL_TESTS${NC}"
    echo -e "Passed:             ${GREEN}$TOTAL_PASSED${NC}"
    echo -e "Failed:             ${RED}$TOTAL_FAILED${NC}"
    echo -e "Skipped:            ${YELLOW}$TOTAL_SKIPPED${NC}"
    echo

    if [ $TOTAL_TESTS -gt 0 ]; then
        local success_rate=$((TOTAL_PASSED * 100 / TOTAL_TESTS))
        echo -e "Success Rate: ${CYAN}$success_rate%${NC}"
        echo

        if [ $TOTAL_FAILED -eq 0 ]; then
            echo -e "${GREEN}${BOLD}✓ All tests passed!${NC}"
        else
            echo -e "${RED}${BOLD}✗ Some tests failed:${NC}"
            for suite in $FAILED_SUITES; do
                echo -e "  ${RED}- $suite${NC}"
            done
        fi
    fi

    echo
}

# Main execution
main() {
    # Parse arguments
    parse_arguments "$@"

    # Initialize test environment
    setup_test_environment

    # Print header
    print_header

    # Determine which suites to run
    local suites_to_run=""
    if [ "$RUN_ALL_TESTS" = true ]; then
        for category in "${!TEST_FILES[@]}"; do
            suites_to_run="$suites_to_run $category"
        done
    else
        suites_to_run="$TEST_CATEGORIES"
    fi

    # Run test suites
    local overall_exit_code=0
    for category in $suites_to_run; do
        if [ -n "${TEST_FILES[$category]}" ]; then
            if ! run_test_suite "$category"; then
                overall_exit_code=1
            fi
        else
            log_warning "Unknown test category: $category"
        fi
    done

    # Generate final summary
    generate_final_summary

    # Generate HTML report if requested
    if [ "$GENERATE_HTML_REPORT" = true ]; then
        generate_html_report
    fi

    # Cleanup
    cleanup_test_environment

    # Exit with appropriate code
    exit $overall_exit_code
}

# Run if script is executed directly
if [ "${BASH_SOURCE[0]}" = "${0}" ]; then
    main "$@"
fi
