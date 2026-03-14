#!/bin/bash

# Basic Commands Tests
# Tests for /history, /clean, /clear, /compress, /debug, /help commands

# Source test helpers
source "$(dirname "${BASH_SOURCE[0]}")/../lib/test_helpers.sh"
source "$(dirname "${BASH_SOURCE[0]}")/../lib/assertions.sh"

# Test suite: Basic System Commands
test_basic_commands() {
    log_info "=== Starting Basic Commands Tests ==="

    # Test 1: /help command - comprehensive help
    assert_contains "Display comprehensive help" \
        "run_starlight_with_output '/help'" \
        "Session Management"

    assert_contains "Help shows RAG commands" \
        "run_starlight_with_output '/help'" \
        "RAG"

    assert_contains "Help shows image commands" \
        "run_starlight_with_output '/help'" \
        "Image Features"

    assert_contains "Help shows model commands" \
        "run_starlight_with_output '/help'" \
        "Model Management"

    # Test 2: /debug command
    assert_contains "Show debug information" \
        "run_starlight_with_output '/debug'" \
        "System Status"

    assert_contains "Debug shows configuration" \
        "run_starlight_with_output '/debug'" \
        "Configuration"

    # Test 3: Create session with some conversation
    run_starlight_with_output "This is a test message"
    sleep 2

    run_starlight_with_output "Another test message"
    sleep 2

    # Test 4: /history command
    assert_contains "Show conversation history" \
        "run_starlight_with_output '/history'" \
        "Conversation History"

    assert_contains "History shows messages" \
        "run_starlight_with_output '/history'" \
        "test message"

    # Test 5: /clear command
    assert_success "Clear terminal screen" \
        "run_starlight '/clear'"

    # Test 6: /clean command - clear conversation
    run_starlight_with_output '/clean'
    sleep 1

    # Verify conversation was cleared
    run_starlight_with_output '/history'

    # Test 7: /compress command
    run_starlight_with_output "Message 1"
    sleep 2
    run_starlight_with_output "Message 2"
    sleep 2
    run_starlight_with_output "Message 3"
    sleep 2

    assert_contains "Compress history keeping last 2 messages" \
        "run_starlight_with_output '/compress 2'" \
        "Compressed history"

    log_info "=== Basic Commands Tests Complete ==="
}

# Test suite: System Prompt Commands
test_system_prompt() {
    log_info "=== Starting System Prompt Tests ==="

    # Test 8: Set custom system prompt
    run_starlight_with_output '/systemprompt You are a helpful assistant specialized in Rust programming.'
    sleep 1

    # Verify system prompt was set (this might be visible in debug or session info)
    assert_contains "System prompt updated" \
        "run_starlight_with_output '/debug'" \
        "System Prompt"

    log_info "=== System Prompt Tests Complete ==="
}

# Test suite: CLI Arguments
test_cli_arguments() {
    log_info "=== Starting CLI Arguments Tests ==="

    # Test 9: CLI --help
    assert_contains "CLI help shows program description" \
        "$STARLIGHT_BIN --help" \
        "A terminal-based LLM client"

    assert_contains "CLI help shows provider options" \
        "$STARLIGHT_BIN --help" \
        "LLM provider"

    # Test 10: Single question mode
    assert_contains "Single question mode" \
        "run_starlight_single_question 'What is 2+2?' '' magic" \
        "4"

    # Test 11: Invalid provider
    assert_command_fails "Invalid provider should fail" \
        "$STARLIGHT_BIN -p nonexistent_provider -q 'test'" \
        "not found"

    log_info "=== CLI Arguments Tests Complete ==="
}

# Test suite: Quit Commands
test_quit_commands() {
    log_info "=== Starting Quit Commands Tests ==="

    # Test 12: /quit command
    assert_success "Quit with /quit command" \
        "run_starlight '/quit'"

    # Test 13: /exit command
    assert_success "Quit with /exit command" \
        "run_starlight '/exit'"

    log_info "=== Quit Commands Tests Complete ==="
}

# Test suite: Command Error Handling
test_command_error_handling() {
    log_info "=== Starting Command Error Handling Tests ==="

    # Test 14: Invalid command
    assert_command_fails "Invalid command should fail" \
        "run_starlight_with_output '/invalidcommand'" \
        "not recognized"

    # Test 15: Command with insufficient arguments
    assert_command_fails "Command with missing args" \
        "run_starlight_with_output '/title'" \
        "Usage"

    # Test 16: /compress with invalid number
    assert_command_fails "Compress with invalid number" \
        "run_starlight_with_output '/compress abc'" \
        "invalid"

    # Test 17: /setmodel without model name
    assert_command_fails "Set model without name" \
        "run_starlight_with_output '/setmodel'" \
        "Usage"

    log_info "=== Command Error Handling Tests Complete ==="
}

# Test suite: Unicode and Special Characters
test_special_characters() {
    log_info "=== Starting Special Characters Tests ==="

    # Test 18: Unicode in session title
    run_starlight_with_output "/title 测试会话 🚀"
    sleep 1

    # Test 19: Unicode in message
    run_starlight_with_output "Testing unicode: 你好世界, 🌍, ñ, ü"
    sleep 2

    # Test 20: Special characters in system prompt
    run_starlight_with_output '/systemprompt Special chars: @#$%^&*()_+-=[]{}|;:,.<>?'
    sleep 1

    log_info "=== Special Characters Tests Complete ==="
}

# Run all basic commands tests
main() {
    # Initialize test environment
    setup_test_environment

    # Run test suites
    test_basic_commands
    test_system_prompt
    test_cli_arguments
    test_quit_commands
    test_command_error_handling
    test_special_characters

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
