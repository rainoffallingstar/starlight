#!/bin/bash

# Model Management Tests
# Tests for /model, /setmodel, /listmodels, /setprovider, /clearprovider, /testprovider commands

# Source test helpers
source "$(dirname "${BASH_SOURCE[0]}")/../lib/test_helpers.sh"
source "$(dirname "${BASH_SOURCE[0]}")/../lib/assertions.sh"

# Test suite: Model Information
test_model_info() {
    log_info "=== Starting Model Information Tests ==="

    # Test 1: /model command shows current model
    assert_contains "Show current model" \
        "run_starlight_with_output '/model'" \
        "Current Model"

    # Test 2: Model info includes provider
    assert_contains "Model info includes provider" \
        "run_starlight_with_output '/model'" \
        "Provider"

    # Test 3: Model info includes model name
    assert_contains "Model info includes model name" \
        "run_starlight_with_output '/model'" \
        "Model:"

    log_info "=== Model Information Tests Complete ==="
}

# Test suite: Model Listing
test_model_listing() {
    log_info "=== Starting Model Listing Tests ==="

    # Test 4: /listmodels without provider (uses current provider)
    assert_contains "List models for current provider" \
        "run_starlight_with_output '/listmodels'" \
        "Available Models"

    # Test 5: /listmodels with specific provider (magic)
    assert_contains "List magic models" \
        "run_starlight_with_output '/listmodels magic'" \
        "Models"

    # Test 6: /listmodels with invalid provider
    assert_command_fails "List models for invalid provider" \
        "run_starlight_with_output '/listmodels invalid_provider'" \
        "not found"

    # Test 7: /listmodels with mock provider
    assert_contains "List mock models" \
        "run_starlight_with_output '/listmodels mock'" \
        "mock-model"

    log_info "=== Model Listing Tests Complete ==="
}

# Test suite: Model Switching
test_model_switching() {
    log_info "=== Starting Model Switching Tests ==="

    # Test 8: /setmodel with valid model
    # Using the title model from config
    run_starlight_with_output '/setmodel Qwen/Qwen2.5-7B-Instruct'
    sleep 1

    # Verify model was set
    assert_model_set "Model switched successfully" "Qwen/Qwen2.5-7B-Instruct"

    # Test 9: Verify /model shows new model
    assert_contains "Model info shows updated model" \
        "run_starlight_with_output '/model'" \
        "Qwen2.5-7B-Instruct"

    # Test 10: /setmodel with another model
    run_starlight_with_output '/setmodel MagicZotero/magic-thinking-gpt'
    sleep 1

    assert_model_set "Model switched again" "MagicZotero/magic-thinking-gpt"

    # Test 11: /setmodel without model name
    assert_command_fails "Set model without name" \
        "run_starlight_with_output '/setmodel'" \
        "Usage"

    # Test 12: /setmodel with non-existent model
    assert_command_fails "Set non-existent model" \
        "run_starlight_with_output '/setmodel non-existent-model-12345'" \
        "not found"

    log_info "=== Model Switching Tests Complete ==="
}

# Test suite: Provider Override
test_provider_override() {
    log_info "=== Starting Provider Override Tests ==="

    # Test 13: /setprovider with minimal args
    assert_contains "Set provider with API key" \
        "run_starlight_with_output '/setprovider test-provider test-api-key'" \
        "Provider override set"

    # Verify provider override
    assert_provider_override "Provider override set" "test-provider"

    # Test 14: Provider override with all args
    run_starlight_with_output '/setprovider full-provider full-api-key https://api.example.com/v1/chat/completions full-model'
    sleep 1

    assert_provider_override "Full provider override set" "full-provider" "full-model"

    # Test 15: /clearprovider
    assert_contains "Clear provider override" \
        "run_starlight_with_output '/clearprovider'" \
        "Provider override cleared"

    # Test 16: /setprovider without arguments
    assert_command_fails "Set provider without args" \
        "run_starlight_with_output '/setprovider'" \
        "Usage"

    # Test 17: /setprovider with only provider name
    assert_command_fails "Set provider without API key" \
        "run_starlight_with_output '/setprovider only-provider'" \
        "API key"

    log_info "=== Provider Override Tests Complete ==="
}

# Test suite: Provider Testing
test_provider_testing() {
    log_info "=== Starting Provider Testing Tests ==="

    # Test 18: /testprovider with magic provider
    assert_contains "Test magic provider connection" \
        "run_starlight_with_output '/testprovider'" \
        "Connection test"

    # Test 19: /testprovider with mock provider
    # Switch to mock first
    run_starlight_with_output '/setprovider mock mock-key'
    sleep 1

    assert_contains "Test mock provider" \
        "run_starlight_with_output '/testprovider'" \
        "successful"

    # Test 20: /testprovider with invalid API
    run_starlight_with_output '/setprovider invalidprovider invalidkey'
    sleep 1

    # This might fail or succeed depending on implementation
    run_starlight_with_output '/testprovider'

    log_info "=== Provider Testing Tests Complete ==="
}

# Test suite: Model in Conversation
test_model_in_conversation() {
    log_info "=== Starting Model in Conversation Tests ==="

    # Test 21: Use specific model in conversation
    run_starlight_with_output '/setmodel MagicZotero/magic-thinking-gpt'
    sleep 1

    run_starlight_with_output "What is 2+2?"
    sleep 5

    # Verify response
    assert_conversation_contains "Model responds to query" \
        "4" "assistant"

    # Test 22: Switch model mid-conversation
    run_starlight_with_output '/setmodel Qwen/Qwen2.5-7B-Instruct'
    sleep 1

    run_starlight_with_output "What is the capital of France?"
    sleep 5

    assert_conversation_contains "Second model responds" \
        "Paris" "assistant"

    log_info "=== Model in Conversation Tests Complete ==="
}

# Test suite: Model Configuration Persistence
test_model_persistence() {
    log_info "=== Starting Model Persistence Tests ==="

    # Set specific model and provider
    run_starlight_with_output '/setmodel MagicZotero/magic-thinking-gpt'
    run_starlight_with_output '/setprovider persist-test persist-key'
    sleep 2

    # Save session and create new one
    run_starlight_with_output '/new'
    sleep 1
    run_starlight_with_output '/title Persistence Test'

    # Check if model persisted from global config
    assert_contains "Model persistence in new session" \
        "run_starlight_with_output '/model'" \
        "MagicZotero"

    log_info "=== Model Persistence Tests Complete ==="
}

# Run all model management tests
main() {
    # Initialize test environment
    setup_test_environment

    # Run test suites
    test_model_info
    test_model_listing
    test_model_switching
    test_provider_override
    test_provider_testing
    test_model_in_conversation
    test_model_persistence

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
