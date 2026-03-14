#!/bin/bash

# Integration Workflow Tests
# Tests for complete end-to-end workflows combining multiple features

# Source test helpers
source "$(dirname "${BASH_SOURCE[0]}")/../lib/test_helpers.sh"
source "$(dirname "${BASH_SOURCE[0]}")/../lib/assertions.sh"

# Test suite: Complete RAG Workflow
test_rag_workflow() {
    log_info "=== Starting RAG Integration Workflow ==="

    # Create test document
    cat > "$TEST_DATA_DIR/workflow_doc.txt" << 'EOF'
Rust Programming Language Guide

Rust is a systems programming language that runs blazingly fast, prevents segfaults, and guarantees thread safety.

Key Features:
1. Memory safety without garbage collection
2. Concurrency without data races
3. Zero-cost abstractions
4. Pattern matching
5. Type inference

Getting Started:
- Install Rust: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
- Create new project: cargo new my_project
- Build project: cargo build
- Run project: cargo run

This guide helps developers get started with Rust programming.
EOF

    # Step 1: Create session with custom title
    run_starlight_with_output '/title Rust Programming Assistant'
    sleep 1

    # Step 2: Set system prompt for RAG context
    run_starlight_with_output '/systemprompt You are a Rust programming expert helping users learn Rust.'
    sleep 1

    # Step 3: Add document to RAG
    run_starlight_with_output "/addpdf $TEST_DATA_DIR/workflow_doc.txt"
    sleep 5

    # Verify PDF loaded
    assert_pdf_loaded "Document loaded for workflow" "workflow_doc.txt"

    # Step 4: Query about document content
    run_starlight_with_output "What are the key features of Rust mentioned in the document?"
    sleep 5

    # Verify response includes document content
    assert_conversation_contains "RAG response includes features" \
        "Memory safety" "assistant"

    # Step 5: Follow-up question
    run_starlight_with_output "How do I create a new Rust project according to the guide?"
    sleep 5

    assert_conversation_contains "RAG response includes cargo new" \
        "cargo new" "assistant"

    # Step 6: Query outside document scope
    run_starlight_with_output "What is the capital of France?"
    sleep 5

    assert_conversation_contains "General knowledge query" \
        "Paris" "assistant"

    log_info "=== RAG Integration Workflow Complete ==="
}

# Test suite: Image + Conversation Workflow
test_image_conversation_workflow() {
    log_info "=== Starting Image Conversation Workflow ==="

    # Create test images if needed
    if [ ! -f "$TEST_DATA_DIR/test_image.png" ]; then
        echo "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8/5+hHgAHggJ/PchI7wAAAABJRU5ErkJggg==" | \
            base64 -d > "$TEST_DATA_DIR/test_image.png"
    fi

    # Step 1: Set up session for image analysis
    run_starlight_with_output '/title Image Analysis Session'
    sleep 1

    # Step 2: Load image
    run_starlight_with_output "/image $TEST_DATA_DIR/test_image.png"
    sleep 2

    # Step 3: Ask about image
    run_starlight_with_output "Describe what you see in this image."
    sleep 5

    # Step 4: Generate related image
    run_starlight_with_output '/generate A colorful circle similar to the image'
    sleep 15

    # Step 5: Ask comparison question
    run_starlight_with_output "How does the generated image compare to what I showed you?"
    sleep 5

    # Verify conversation includes both images
    assert_conversation_contains "Conversation includes image analysis" \
        "image" "assistant"

    log_info "=== Image Conversation Workflow Complete ==="
}

# Test suite: Multi-Session Workflow
test_multi_session_workflow() {
    log_info "=== Starting Multi-Session Workflow ==="

    # Session 1: General chat
    run_starlight_with_output '/new'
    sleep 1
    run_starlight_with_output '/title General Chat'
    sleep 1

    run_starlight_with_output "Hello, I need help with programming."
    sleep 3

    # Session 2: RAG session
    run_starlight_with_output '/new'
    sleep 1
    run_starlight_with_output '/title Documentation Session'
    sleep 1

    # Add simple document
    echo "API Reference: function calculate(x, y) returns x + y" > "$TEST_DATA_DIR/api_doc.txt"
    run_starlight_with_output "/addpdf $TEST_DATA_DIR/api_doc.txt"
    sleep 3

    run_starlight_with_output "What does the calculate function do?"
    sleep 3

    # Session 3: Model-specific session
    run_starlight_with_output '/new'
    sleep 1
    run_starlight_with_output '/title Different Model Test'
    sleep 1

    run_starlight_with_output '/setmodel Qwen/Qwen2.5-7B-Instruct'
    sleep 1

    run_starlight_with_output "Explain quantum computing in simple terms."
    sleep 5

    # Switch back to first session
    assert_contains "Switch to general chat session" \
        "run_starlight_with_output '/sessions'" \
        "General Chat"

    # List all sessions
    run_starlight_with_output '/sessions'

    log_info "=== Multi-Session Workflow Complete ==="
}

# Test suite: Memory + RAG + Image Workflow
test_complex_workflow() {
    log_info "=== Starting Complex Integration Workflow ==="

    # Step 1: Set up user memory
    run_starlight_with_output '/new'
    sleep 1
    run_starlight_with_output '/title Personal Assistant'
    sleep 1

    run_starlight_with_output '/setmemory 1 User is a software developer'
    run_starlight_with_output '/setmemory 2 User prefers Python and Rust'
    run_starlight_with_output '/setmemory 3 User is working on a machine learning project'
    sleep 2

    # Step 2: Load technical document
    cat > "$TEST_DATA_DIR/ml_guide.txt" << 'EOF'
Machine Learning Basics

Machine learning is a subset of artificial intelligence that enables systems to learn from data.

Common Algorithms:
- Linear Regression
- Decision Trees
- Neural Networks
- Random Forest

Python Libraries:
- TensorFlow
- PyTorch
- scikit-learn
- NumPy

This guide provides an introduction to ML concepts.
EOF

    run_starlight_with_output "/addpdf $TEST_DATA_DIR/ml_guide.txt"
    sleep 5

    # Step 3: Complex query combining memory and RAG
    run_starlight_with_output "Based on the document and what you know about me, which Python ML library would you recommend for my project?"
    sleep 5

    # Verify response uses both memory and document
    assert_conversation_contains "Response uses memory context" \
        "developer" "assistant"

    assert_conversation_contains "Response uses RAG context" \
        "TensorFlow" "assistant"

    # Step 4: Add image for visual explanation
    if [ ! -f "$TEST_DATA_DIR/test_image.png" ]; then
        echo "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8/5+hHgAHggJ/PchI7wAAAABJRU5ErkJggg==" | \
            base64 -d > "$TEST_DATA_DIR/test_image.png"
    fi

    run_starlight_with_output "/image $TEST_DATA_DIR/test_image.png"
    sleep 2

    run_starlight_with_output "Can you create a simple diagram explaining how neural networks work?"
    sleep 5

    # Step 5: Test model switching within session
    run_starlight_with_output '/setmodel Qwen/Qwen2.5-7B-Instruct'
    sleep 1

    run_starlight_with_output "Now explain the same concept but for a beginner."
    sleep 5

    # Step 6: Clean up but preserve important memory
    run_starlight_with_output '/clean'
    sleep 1

    # Verify memory is preserved after clean
    assert_memory_slot "Memory preserved after clean" "1" "User is a software developer"

    log_info "=== Complex Integration Workflow Complete ==="
}

# Test suite: Error Recovery Workflow
test_error_recovery_workflow() {
    log_info "=== Starting Error Recovery Workflow ==="

    # Step 1: Attempt to load non-existent file
    assert_command_fails "Load non-existent file" \
        "run_starlight_with_output '/addpdf non_existent_file.pdf'" \
        "not found"

    # Step 2: Continue with valid operation after error
    echo "Valid content for testing" > "$TEST_DATA_DIR/valid_file.txt"
    run_starlight_with_output "/addpdf $TEST_DATA_DIR/valid_file.txt"
    sleep 3

    # Step 3: Generate prompt error and recover
    assert_command_fails "Generate without prompt" \
        "run_starlight_with_output '/generate'" \
        "Usage"

    # Step 4: Continue with valid generation
    run_starlight_with_output '/generate A simple test image'
    sleep 10

    # Step 5: Try invalid model then continue
    assert_command_fails "Set invalid model" \
        "run_starlight_with_output '/setmodel invalid-model-12345'" \
        "not found"

    # Step 6: Continue with valid model
    run_starlight_with_output '/setmodel MagicZotero/magic-thinking-gpt'
    sleep 1

    run_starlight_with_output "Continue conversation after error recovery."
    sleep 3

    # Verify conversation continued successfully
    assert_conversation_contains "Conversation recovered from errors" \
        "conversation" "assistant"

    log_info "=== Error Recovery Workflow Complete ==="
}

# Test suite: Performance Workflow
test_performance_workflow() {
    log_info "=== Starting Performance Workflow ==="

    # Measure time for operations
    local start_time end_time duration

    # Test 1: Quick command response time
    start_time=$(date +%s%N)
    run_starlight_with_output '/help'
    end_time=$(date +%s%N)
    duration=$(( (end_time - start_time) / 1000000 ))

    if [ $duration -lt 1000 ]; then
        log_success "Help command response time: ${duration}ms (< 1000ms)"
        PASS_COUNT=$((PASS_COUNT + 1))
    else
        log_warning "Help command response time: ${duration}ms (>= 1000ms)"
    fi
    TEST_COUNT=$((TEST_COUNT + 1))

    # Test 2: Session creation time
    start_time=$(date +%s%N)
    run_starlight_with_output '/new'
    end_time=$(date +%s%N)
    duration=$(( (end_time - start_time) / 1000000 ))

    if [ $duration -lt 2000 ]; then
        log_success "Session creation time: ${duration}ms (< 2000ms)"
        PASS_COUNT=$((PASS_COUNT + 1))
    else
        log_warning "Session creation time: ${duration}ms (>= 2000ms)"
    fi
    TEST_COUNT=$((TEST_COUNT + 1))

    # Test 3: Memory operations time
    start_time=$(date +%s%N)
    run_starlight_with_output '/setmemory 1 Performance test content'
    end_time=$(date +%s%N)
    duration=$(( (end_time - start_time) / 1000000 ))

    if [ $duration -lt 500 ]; then
        log_success "Memory set time: ${duration}ms (< 500ms)"
        PASS_COUNT=$((PASS_COUNT + 1))
    else
        log_warning "Memory set time: ${duration}ms (>= 500ms)"
    fi
    TEST_COUNT=$((TEST_COUNT + 1))

    log_info "=== Performance Workflow Complete ==="
}

# Run all integration workflow tests
main() {
    # Initialize test environment
    setup_test_environment

    # Run test suites
    test_rag_workflow
    test_image_conversation_workflow
    test_multi_session_workflow
    test_complex_workflow
    test_error_recovery_workflow
    test_performance_workflow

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
