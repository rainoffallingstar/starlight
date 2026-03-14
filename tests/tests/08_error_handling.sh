#!/bin/bash

# Error Handling Tests
# Tests for various error conditions and edge cases

# Source test helpers
source "$(dirname "${BASH_SOURCE[0]}")/../lib/test_helpers.sh"
source "$(dirname "${BASH_SOURCE[0]}")/../lib/assertions.sh"

# Test suite: Command Line Errors
test_cli_errors() {
    log_info "=== Starting CLI Error Tests ==="

    # Test 1: Invalid configuration directory
    assert_command_fails "Invalid config directory" \
        "$STARLIGHT_BIN --config-dir /non/existent/directory" \
        "not found"

    # Test 2: Invalid provider via CLI
    assert_command_fails "Invalid provider via CLI" \
        "$STARLIGHT_BIN -p nonexistent_provider -q 'test'" \
        "not found"

    # Test 3: Non-existent configuration file
    assert_command_fails "Non-existent config file" \
        "$STARLIGHT_BIN --config /non/existent/config.yaml" \
        "not found"

    # Test 4: Invalid model via CLI
    assert_command_fails "Invalid model via CLI" \
        "$STARLIGHT_BIN -p magic -m invalid-model-12345 -q 'test'" \
        "not found"

    log_info "=== CLI Error Tests Complete ==="
}

# Test suite: File System Errors
test_file_system_errors() {
    log_info "=== Starting File System Error Tests ==="

    # Test 5: Add non-existent PDF
    assert_command_fails "Add non-existent PDF" \
        "run_starlight_with_output '/addpdf /non/existent/file.pdf'" \
        "not found"

    # Test 6: Add directory instead of file
    assert_command_fails "Add directory as PDF" \
        "run_starlight_with_output '/addpdf $TEST_DATA_DIR'" \
        "not a file"

    # Test 7: Load non-existent image
    assert_command_fails "Load non-existent image" \
        "run_starlight_with_output '/image /non/existent/image.png'" \
        "not found"

    # Test 8: Set invalid image directory
    assert_command_fails "Set invalid image directory" \
        "run_starlight_with_output '/imagedir /non/existent/path'" \
        "not found"

    # Test 9: Unreadable file (permissions)
    local restricted_file="$TEST_DATA_DIR/restricted.txt"
    echo "Restricted content" > "$restricted_file"
    chmod 000 "$restricted_file"

    assert_command_fails "Load unreadable file" \
        "run_starlight_with_output '/addpdf $restricted_file'" \
        "permission"

    # Restore permissions for cleanup
    chmod 644 "$restricted_file"
    rm -f "$restricted_file"

    log_info "=== File System Error Tests Complete ==="
}

# Test suite: Command Syntax Errors
test_command_syntax_errors() {
    log_info "=== Starting Command Syntax Error Tests ==="

    # Test 10: Invalid command
    assert_command_fails "Invalid slash command" \
        "run_starlight_with_output '/invalidcommand'" \
        "not recognized"

    # Test 11: Missing required arguments
    assert_command_fails "Add PDF without filename" \
        "run_starlight_with_output '/addpdf'" \
        "Usage"

    assert_command_fails "Set model without name" \
        "run_starlight_with_output '/setmodel'" \
        "Usage"

    assert_command_fails "Set memory without content" \
        "run_starlight_with_output '/setmemory 1'" \
        "Usage"

    assert_command_fails "Delete memory without slot" \
        "run_starlight_with_output '/delmemory'" \
        "Usage"

    assert_command_fails "Generate image without prompt" \
        "run_starlight_with_output '/generate'" \
        "Usage"

    # Test 12: Invalid argument types
    assert_command_fails "Set memory with invalid slot" \
        "run_starlight_with_output '/setmemory abc Invalid content'" \
        "invalid"

    assert_command_fails "Switch to invalid session ID" \
        "run_starlight_with_output '/switch invalid-session-id'" \
        "not found"

    assert_command_fails "Compress with invalid number" \
        "run_starlight_with_output '/compress abc'" \
        "invalid"

    log_info "=== Command Syntax Error Tests Complete ==="
}

# Test suite: API and Network Errors
test_api_network_errors() {
    log_info "=== Starting API/Network Error Tests ==="

    # Test 13: Invalid API key
    run_starlight_with_output '/setprovider testprovider invalid-api-key'
    sleep 1

    assert_command_fails "Test connection with invalid API key" \
        "run_starlight_with_output '/testprovider'" \
        "Authentication"

    # Test 14: Invalid API endpoint
    run_starlight_with_output '/setprovider testprovider test-key https://nonexistent.api.endpoint/v1/chat/completions'
    sleep 1

    assert_command_fails "Test connection with invalid endpoint" \
        "run_starlight_with_output '/testprovider'" \
        "Connection"

    # Test 15: Test with mock provider (should succeed)
    assert_contains "Test with mock provider" \
        "run_starlight_with_output '/setprovider mock mock-key && /testprovider'" \
        "successful"

    log_info "=== API/Network Error Tests Complete ==="
}

# Test suite: Session and State Errors
test_session_state_errors() {
    log_info "=== Starting Session State Error Tests ==="

    # Test 16: Delete non-existent session
    assert_command_fails "Delete non-existent session" \
        "run_starlight_with_output '/delete non_existent_session_id'" \
        "not found"

    # Test 17: Switch to non-existent session
    assert_command_fails "Switch to non-existent session" \
        "run_starlight_with_output '/switch non_existent_session_id'" \
        "not found"

    # Test 18: Unload PDF that wasn't loaded
    assert_command_fails "Unload non-loaded PDF" \
        "run_starlight_with_output '/unloadpdf never_loaded_file.pdf'" \
        "not found"

    # Test 19: Delete memory from non-existent slot
    assert_command_fails "Delete non-existent memory" \
        "run_starlight_with_output '/delmemory 999999'" \
        "not found"

    # Test 20: Clear provider override when none set
    # This might not error, just do nothing
    run_starlight_with_output '/clearprovider'

    log_info "=== Session State Error Tests Complete ==="
}

# Test suite: Content Validation Errors
test_content_validation_errors() {
    log_info "=== Starting Content Validation Error Tests ==="

    # Test 21: Extremely long prompt
    local very_long_prompt=$(python3 -c "print('test ' * 1000)" 2>/dev/null || echo "test " && for i in {1..500}; do echo -n "test "; done)

    run_starlight_with_output "/generate $very_long_prompt"
    sleep 10

    # Test 22: Special characters in prompts
    run_starlight_with_output '/generate Test with special chars: @#$%^&*()'
    sleep 10

    # Test 23: Unicode in prompts
    run_starlight_with_output '/generate Test with unicode: 你好 🚀 café'
    sleep 10

    # Test 24: Empty content validation
    echo "" > "$TEST_DATA_DIR/empty.txt"
    assert_command_fails "Process empty file" \
        "run_starlight_with_output '/addpdf $TEST_DATA_DIR/empty.txt'" \
        "empty"
    rm -f "$TEST_DATA_DIR/empty.txt"

    log_info "=== Content Validation Error Tests Complete ==="
}

# Test suite: Resource Limit Errors
test_resource_limit_errors() {
    log_info "=== Starting Resource Limit Error Tests ==="

    # Test 25: Too many memory slots (stress test)
    for i in {100..120}; do
        run_starlight_with_output "/setmemory $i Stress test content for slot $i" &
    done
    wait
    sleep 2

    # Test 26: Very large file handling
    local large_file="$TEST_DATA_DIR/large_file.txt"
    # Create a reasonably large file (not too big for testing)
    dd if=/dev/zero of="$large_file" bs=1024 count=100 2>/dev/null

    # This should fail or handle gracefully
    run_starlight_with_output "/addpdf $large_file"
    sleep 3

    rm -f "$large_file"

    log_info "=== Resource Limit Error Tests Complete ==="
}

# Test suite: Graceful Degradation
test_graceful_degradation() {
    log_info "=== Starting Graceful Degradation Tests ==="

    # Test 27: Continue after errors
    # Trigger an error then continue with valid operations
    assert_command_fails "Invalid operation first" \
        "run_starlight_with_output '/invalidcommand'" \
        "not recognized"

    assert_contains "Continue with valid operation" \
        "run_starlight_with_output '/help'" \
        "Available Commands"

    # Test 28: Partial operation success
    # Set multiple memory slots, one might fail but others succeed
    run_starlight_with_output '/setmemory 200 Valid content 1'
    run_starlight_with_output '/setmemory 201 Valid content 2'
    run_starlight_with_output '/setmemory 202 Valid content 3'
    sleep 2

    # Verify at least some were set
    assert_memory_slot "Partial memory success" "200" "Valid content 1"

    log_info "=== Graceful Degradation Tests Complete ==="
}

# Run all error handling tests
main() {
    # Initialize test environment
    setup_test_environment

    # Run test suites
    test_cli_errors
    test_file_system_errors
    test_command_syntax_errors
    test_api_network_errors
    test_session_state_errors
    test_content_validation_errors
    test_resource_limit_errors
    test_graceful_degradation

    # Save suite statistics
    save_suite_stats

    # Generate report
    generate_test_report

    # Cleanup
    cleanup_test_environment

    # Exit with appropriate code
    if [ $FAIL_COUNT -gt 0 ]; then
        exit 1
    else
        exit 0
    fi
}

# Run if script is executed directly
if [ "${BASH_SOURCE[0]}" = "${0}" ]; then
    main "$@"
fi
