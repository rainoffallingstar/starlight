#!/bin/bash

# Session Management Tests
# Tests for /sessions, /new, /switch, /delete, /info, /title commands

# Source test helpers
source "$(dirname "${BASH_SOURCE[0]}")/../lib/test_helpers.sh"
source "$(dirname "${BASH_SOURCE[0]}")/../lib/assertions.sh"

# Test suite: Session Management
test_session_management() {
    log_info "=== Starting Session Management Tests ==="

    # Count initial sessions
    initial_session_count=$(ls -1 "$CHAT_LOGS_DIR"/chat_*.json 2>/dev/null | wc -l)

    # Determine provider to use
    local provider=""
    if [ "$USE_MOCK_PROVIDER" = true ]; then
        provider="mock"
    fi

    # Test 1: /help command
    assert_contains "Display help system" \
        "run_starlight_with_output '/help' '' '$provider'" \
        "Interactive Commands"

    # Test 2: /sessions command (list existing)
    assert_contains "List sessions" \
        "run_starlight_with_output '/sessions' '' '$provider'" \
        "Total Sessions"

    # Test 3: Create first session with /new
    run_starlight_with_output '/new' '' "$provider"

    # Wait a bit for session to be created
    sleep 1

    # Find the created session
    new_session_file=$(ls -t "$CHAT_LOGS_DIR"/chat_*.json 2>/dev/null | head -1)
    if [ -n "$new_session_file" ]; then
        new_session_id=$(basename "$new_session_file" .json | sed 's/chat_//')
        log_info "Created new session: $new_session_id"

        assert_session_exists "Session created successfully" "$new_session_id"
    else
        log_error "Failed to create new session"
        FAIL_COUNT=$((FAIL_COUNT + 1))
        return 1
    fi

    # Test 4: /sessions command (with sessions)
    assert_contains "List sessions with content" \
        "run_starlight_with_output '/sessions' '' '$provider'" \
        "Session ID"

    # Test 5: /info command
    assert_contains "Show session info" \
        "run_starlight_with_output '/info' '' '$provider'" \
        "Session ID:"

    # Test 6: /title command
    run_starlight_with_output "/title Test Session Title" '' "$provider"
    sleep 1

    # Verify title was set
    assert_session_exists "Session title set" "$new_session_id" "Test Session Title"

    # Test 7: Send a message and verify conversation
    run_starlight_with_output "Hello, this is a test message" '' "$provider"
    sleep 2

    assert_conversation_contains "Message saved to conversation" \
        "Hello" "user" "$new_session_id"

    # Test 8: Create second session
    run_starlight_with_output '/new' '' "$provider"
    sleep 1

    # Find second session
    second_session_file=$(ls -t "$CHAT_LOGS_DIR"/chat_*.json 2>/dev/null | head -1)
    if [ -n "$second_session_file" ] && [ "$second_session_file" != "$new_session_file" ]; then
        second_session_id=$(basename "$second_session_file" .json | sed 's/chat_//')
        log_info "Created second session: $second_session_id"

        # Test 9: /switch command
        assert_contains "Switch to first session" \
            "run_starlight_with_output '/switch $new_session_id' '' '$provider'" \
            "Switched to session"

        # Test 10: /delete command (delete second session)
        run_starlight_with_output "/switch $second_session_id" '' "$provider"
        sleep 1

        assert_contains "Delete current session" \
            "run_starlight_with_output '/delete' '' '$provider'" \
            "Session deleted"

        # Verify session was deleted
        if [ -f "$second_session_file" ]; then
            log_error "Session file still exists after deletion"
            FAIL_COUNT=$((FAIL_COUNT + 1))
        else
            log_success "Session file successfully deleted"
        fi
    else
        log_warning "Could not create second session for switch/delete tests"
    fi

    # Test 11: Verify session count
    final_session_count=$(ls -1 "$CHAT_LOGS_DIR"/chat_*.json 2>/dev/null | wc -l)
    expected_count=$((initial_session_count + 1))

    if [ "$final_session_count" -eq "$expected_count" ]; then
        log_success "Session count is correct: $final_session_count"
    else
        log_warning "Session count mismatch. Expected: $expected_count, Actual: $final_session_count"
    fi

    log_info "=== Session Management Tests Complete ==="
}

# Test suite: Session Persistence
test_session_persistence() {
    log_info "=== Starting Session Persistence Tests ==="

    # Test 12: Verify session data persists
    if [ -n "$new_session_id" ]; then
        local session_file="$CHAT_LOGS_DIR/chat_${new_session_id}.json"

        # Check if file exists and has valid JSON
        if [ -f "$session_file" ]; then
            if command -v jq &> /dev/null; then
                if jq empty "$session_file" 2>/dev/null; then
                    log_success "Session file has valid JSON format"
                else
                    log_error "Session file has invalid JSON format"
                    FAIL_COUNT=$((FAIL_COUNT + 1))
                fi

                # Check required fields
                if jq -e '.session_id' "$session_file" >/dev/null; then
                    log_success "Session has session_id field"
                else
                    log_error "Session missing session_id field"
                    FAIL_COUNT=$((FAIL_COUNT + 1))
                fi

                if jq -e '.conversations' "$session_file" >/dev/null; then
                    log_success "Session has conversations field"
                else
                    log_error "Session missing conversations field"
                    FAIL_COUNT=$((FAIL_COUNT + 1))
                fi
            else
                # Simple check without jq
                if grep -q '"session_id"' "$session_file" 2>/dev/null; then
                    log_success "Session has session_id field"
                else
                    log_error "Session missing session_id field"
                    FAIL_COUNT=$((FAIL_COUNT + 1))
                fi

                if grep -q '"conversations"' "$session_file" 2>/dev/null; then
                    log_success "Session has conversations field"
                else
                    log_error "Session missing conversations field"
                    FAIL_COUNT=$((FAIL_COUNT + 1))
                fi
            fi
        else
            log_error "Session file does not exist"
            FAIL_COUNT=$((FAIL_COUNT + 1))
        fi
    fi

    log_info "=== Session Persistence Tests Complete ==="
}

# Test suite: Session Edge Cases
test_session_edge_cases() {
    log_info "=== Starting Session Edge Case Tests ==="

    # Determine provider to use
    local provider=""
    if [ "$USE_MOCK_PROVIDER" = true ]; then
        provider="mock"
    fi

    # Test 13: Try to switch to non-existent session
    assert_command_fails "Switch to non-existent session" \
        "run_starlight_with_output '/switch non_existent_session_id' '' '$provider'" \
        "Invalid session"

    # Test 14: Try to delete with invalid session ID
    assert_command_fails "Delete invalid session" \
        "run_starlight_with_output '/delete invalid_session_id' '' '$provider'" \
        "Invalid session"

    # Test 15: Try to switch without session ID
    assert_command_fails "Switch without session ID" \
        "run_starlight_with_output '/switch' '' '$provider'" \
        "Unknown command"

    # Test 16: Try to delete without ID when not in session
    # This test depends on implementation

    log_info "=== Session Edge Case Tests Complete ==="
}

# Run all session management tests
main() {
    # Initialize test environment
    setup_test_environment

    # Run test suites
    test_session_management
    test_session_persistence
    test_session_edge_cases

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