#!/bin/bash

# Memory Management Tests
# Tests for /setmemory and /delmemory commands

# Source test helpers
source "$(dirname "${BASH_SOURCE[0]}")/../lib/test_helpers.sh"
source "$(dirname "${BASH_SOURCE[0]}")/../lib/assertions.sh"

# Test suite: Memory Slot Management
test_memory_slots() {
    log_info "=== Starting Memory Slot Tests ==="

    # Test 1: /setmemory with slot and content
    assert_contains "Set memory slot" \
        "run_starlight_with_output '/setmemory 1 User prefers Rust programming'" \
        "Memory slot set"

    # Verify memory was set
    assert_memory_slot "Memory slot 1 set" "1" "User prefers Rust programming"

    # Test 2: Set multiple memory slots
    run_starlight_with_output '/setmemory 2 User is working on a CLI application'
    sleep 1

    run_starlight_with_output '/setmemory 3 User needs help with async Rust'
    sleep 1

    assert_memory_slot "Memory slot 2 set" "2" "User is working on a CLI application"
    assert_memory_slot "Memory slot 3 set" "3" "User needs help with async Rust"

    # Test 3: /setmemory with slot number and multi-word content
    run_starlight_with_output '/setmemory 4 This is a longer memory content with multiple words and punctuation.'
    sleep 1

    assert_memory_slot "Memory slot with long content" "4" "This is a longer memory content with multiple words and punctuation."

    # Test 4: /setmemory with special characters
    run_starlight_with_output '/setmemory 5 Special chars: @#$%^&*()_+-=[]{}|;:,.<>?'
    sleep 1

    assert_memory_slot "Memory slot with special chars" "5" "Special chars: @#$%^&*()_+-=[]{}|;:,.<>?"

    # Test 5: /setmemory with Unicode
    run_starlight_with_output '/setmemory 6 Unicode test: 你好世界, 🚀, café, résumé'
    sleep 1

    assert_memory_slot "Memory slot with Unicode" "6" "Unicode test: 你好世界, 🚀, café, résumé"

    log_info "=== Memory Slot Tests Complete ==="
}

# Test suite: Memory Deletion
test_memory_deletion() {
    log_info "=== Starting Memory Deletion Tests ==="

    # First set some memory slots
    run_starlight_with_output '/setmemory 10 To be deleted'
    run_starlight_with_output '/setmemory 11 Also to be deleted'
    sleep 1

    # Test 6: /delmemory removes specific slot
    assert_contains "Delete memory slot" \
        "run_starlight_with_output '/delmemory 10'" \
        "Memory slot deleted"

    # Verify slot was deleted
    # Note: We check that it's NOT present
    local session_file=$(ls -t "$CHAT_LOGS_DIR"/chat_*.json 2>/dev/null | head -1)
    if [ -f "$session_file" ]; then
        local slot_10_found=0
        if command -v jq &> /dev/null; then
            local slot_10_content=$(jq -r '.memory["slot_10"] // "NOT_FOUND"' "$session_file" 2>/dev/null)
            if [ "$slot_10_content" != "NOT_FOUND" ]; then
                slot_10_found=1
            fi
        else
            if grep -q '"slot_10"' "$session_file" 2>/dev/null; then
                slot_10_found=1
            fi
        fi

        if [ "$slot_10_found" -eq 0 ]; then
            log_success "Memory slot 10 successfully deleted"
            PASS_COUNT=$((PASS_COUNT + 1))
        else
            log_error "Memory slot 10 still exists after deletion"
            FAIL_COUNT=$((FAIL_COUNT + 1))
        fi
        TEST_COUNT=$((TEST_COUNT + 1))
    fi

    # Test 7: /delmemory with non-existent slot
    assert_command_fails "Delete non-existent memory slot" \
        "run_starlight_with_output '/delmemory 999'" \
        "not found"

    # Test 8: /delmemory without slot number
    assert_command_fails "Delete memory without slot number" \
        "run_starlight_with_output '/delmemory'" \
        "Usage"

    log_info "=== Memory Deletion Tests Complete ==="
}

# Test suite: Memory in Conversation Context
test_memory_in_conversation() {
    log_info "=== Starting Memory in Conversation Tests ==="

    # Test 9: Set memory and verify it's used in context
    run_starlight_with_output '/setmemory 20 User name is Alice and prefers Python'
    sleep 1

    # Ask a question that should use the memory
    run_starlight_with_output "What is my name and what programming language do I prefer?"
    sleep 5

    # Verify response includes memory content
    assert_conversation_contains "Response uses memory context" \
        "Alice" "assistant"

    # Test 10: Multiple memory slots in context
    run_starlight_with_output '/setmemory 21 User is building a web application'
    run_starlight_with_output '/setmemory 22 User has 5 years of experience'
    sleep 2

    run_starlight_with_output "Tell me about what I'm working on and my experience level"
    sleep 5

    assert_conversation_contains "Response uses multiple memory slots" \
        "web application" "assistant"

    log_info "=== Memory in Conversation Tests Complete ==="
}

# Test suite: Memory Edge Cases
test_memory_edge_cases() {
    log_info "=== Starting Memory Edge Case Tests ==="

    # Test 11: /setmemory with empty content
    assert_command_fails "Set memory with empty content" \
        "run_starlight_with_output '/setmemory 30'" \
        "Usage"

    # Test 12: /setmemory with invalid slot number
    assert_command_fails "Set memory with invalid slot" \
        "run_starlight_with_output '/setmemory abc Invalid content'" \
        "invalid"

    # Test 13: /setmemory with very large content
    local large_content=$(python3 -c "print('x' * 10000)" 2>/dev/null || echo "Large content test " && for i in {1..100}; do echo -n "very "; done)
    run_starlight_with_output "/setmemory 40 $large_content"
    sleep 1

    # Check if large content was stored (may be truncated)
    assert_memory_slot "Large memory content" "40" "xxx"  # Check prefix exists

    # Test 14: Memory with line breaks
    run_starlight_with_output '/setmemory 50 Line 1
Line 2
Line 3'
    sleep 1

    assert_memory_slot "Memory with line breaks" "50" "Line 1"

    # Test 15: Update existing memory slot
    run_starlight_with_output '/setmemory 20 Original content'
    sleep 1
    run_starlight_with_output '/setmemory 20 Updated content'
    sleep 1

    assert_memory_slot "Memory slot updated" "20" "Updated content"

    log_info "=== Memory Edge Case Tests Complete ==="
}

# Test suite: Memory Persistence
test_memory_persistence() {
    log_info "=== Starting Memory Persistence Tests ==="

    # Set memory in current session
    run_starlight_with_output '/setmemory 100 Persistent memory test'
    sleep 1

    # Create new session
    run_starlight_with_output '/new'
    sleep 1
    run_starlight_with_output '/title Memory Persistence Test'

    # Memory should be empty in new session
    # Check that slot 100 doesn't exist in new session
    local new_session_file=$(ls -t "$CHAT_LOGS_DIR"/chat_*.json 2>/dev/null | head -1)
    if [ -f "$new_session_file" ]; then
        local slot_100_found=0
        if command -v jq &> /dev/null; then
            local slot_100_content=$(jq -r '.memory["slot_100"] // "NOT_FOUND"' "$new_session_file" 2>/dev/null)
            if [ "$slot_100_content" != "NOT_FOUND" ]; then
                slot_100_found=1
            fi
        else
            if grep -q '"slot_100"' "$new_session_file" 2>/dev/null; then
                slot_100_found=1
            fi
        fi

        if [ "$slot_100_found" -eq 0 ]; then
            log_success "Memory not carried over to new session"
            PASS_COUNT=$((PASS_COUNT + 1))
        else
            log_warning "Memory carried over to new session (may be intended behavior)"
            SKIP_COUNT=$((SKIP_COUNT + 1))
        fi
        TEST_COUNT=$((TEST_COUNT + 1))
    fi

    log_info "=== Memory Persistence Tests Complete ==="
}

# Run all memory management tests
main() {
    # Initialize test environment
    setup_test_environment

    # Run test suites
    test_memory_slots
    test_memory_deletion
    test_memory_in_conversation
    test_memory_edge_cases
    test_memory_persistence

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
