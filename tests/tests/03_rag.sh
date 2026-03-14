#!/bin/bash

# RAG (Retrieval-Augmented Generation) Tests
# Tests for /addpdf, /unloadpdf, /listpdf commands and PDF processing

# Source test helpers
source "$(dirname "${BASH_SOURCE[0]}")/../lib/test_helpers.sh"
source "$(dirname "${BASH_SOURCE[0]}")/../lib/assertions.sh"

# Create a simple test PDF if it doesn't exist
create_test_pdf() {
    local test_pdf="$TEST_DATA_DIR/test_document.pdf"

    if [ ! -f "$test_pdf" ]; then
        log_info "Creating test PDF file..."

        # Create a simple PDF using text2pdf if available, otherwise create a text file
        # For testing purposes, we'll create a text file and assume PDF processing can handle it
        # In a real scenario, you'd convert text to PDF
        cat > "$TEST_DATA_DIR/test_document.txt" << 'EOF'
%PDF-1.4
1 0 obj
<<
/Type /Catalog
/Pages 2 0 R
>>
endobj

2 0 obj
<<
/Type /Pages
/Kids [3 0 R]
/Count 1
>>
endobj

3 0 obj
<<
/Type /Page
/Parent 2 0 R
/MediaBox [0 0 612 792]
/Contents 4 0 R
/Resources << /Font << /F1 5 0 R >> >>
>>
endobj

4 0 obj
<<
/Length 44
>>
stream
BT
/F1 12 Tf
100 700 Td
(Hello World) Tj
ET
endstream
endobj

5 0 obj
<<
/Type /Font
/Subtype /Type1
/BaseFont /Helvetica
>>
endobj

xref
0 6
0000000000 65535 f
0000000009 00000 n
0000000058 00000 n
0000000115 00000 n
0000000260 00000 n
0000000348 00000 n
trailer
<<
/Size 6
/Root 1 0 R
>>
startxref
416
%%EOF
EOF

        # Copy as PDF for testing (in real scenario, this would be a proper PDF)
        cp "$TEST_DATA_DIR/test_document.txt" "$test_pdf"
        log_warning "Created placeholder test PDF. For full testing, use a real PDF file."
    fi
}

# Test suite: PDF Processing
test_pdf_processing() {
    log_info "=== Starting PDF Processing Tests ==="

    # Create test PDF
    create_test_pdf

    # Test 1: /listpdf when no PDFs loaded
    assert_contains "List PDFs when empty" \
        "run_starlight_with_output '/listpdf'" \
        "No PDFs loaded"

    # Test 2: /addpdf with non-existent file
    assert_command_fails "Add non-existent PDF" \
        "run_starlight_with_output '/addpdf non_existent.pdf'" \
        "not found"

    # Test 3: /addpdf with valid file
    if [ -f "$TEST_DATA_DIR/test_document.txt" ]; then
        assert_contains "Add PDF to RAG system" \
            "run_starlight_with_output '/addpdf $TEST_DATA_DIR/test_document.txt'" \
            "added to RAG"

        # Give it time to process
        sleep 5

        # Test 4: /listpdf after adding PDF
        assert_contains "List PDFs after adding" \
            "run_starlight_with_output '/listpdf'" \
            "test_document"

        # Test 5: Verify PDF is loaded in session
        assert_pdf_loaded "PDF loaded in session" "test_document.txt"
    else
        log_warning "Test PDF not available, skipping PDF loading tests"
    fi

    log_info "=== PDF Processing Tests Complete ==="
}

# Test suite: RAG Query and Context
test_rag_query() {
    log_info "=== Starting RAG Query Tests ==="

    # Test 6: Query with loaded PDF context
    if [ -f "$TEST_DATA_DIR/test_document.txt" ]; then
        # Query that should use the loaded document
        run_starlight_with_output "What does the document say about Hello World?"
        sleep 5

        # Verify response contains relevant information
        assert_conversation_contains "Response includes document context" \
            "Hello" "assistant"

        # Test 7: Multiple queries
        run_starlight_with_output "Can you explain the content in detail?"
        sleep 5

        assert_conversation_contains "Multiple queries work" \
            "content" "assistant"
    else
        log_warning "No test document available for RAG query tests"
    fi

    log_info "=== RAG Query Tests Complete ==="
}

# Test suite: PDF Unloading
test_pdf_unloading() {
    log_info "=== Starting PDF Unloading Tests ==="

    # Test 8: /unloadpdf with loaded PDF
    if [ -f "$TEST_DATA_DIR/test_document.txt" ]; then
        assert_contains "Unload PDF from RAG" \
            "run_starlight_with_output '/unloadpdf $TEST_DATA_DIR/test_document.txt'" \
            "removed from RAG"

        # Test 9: /listpdf after unloading
        assert_contains "List PDFs after unloading" \
            "run_starlight_with_output '/listpdf'" \
            "No PDFs loaded"
    fi

    # Test 10: /unloadpdf with non-loaded file
    assert_command_fails "Unload non-loaded PDF" \
        "run_starlight_with_output '/unloadpdf not_loaded.pdf'" \
        "not found"

    log_info "=== PDF Unloading Tests Complete ==="
}

# Test suite: PDF Error Handling
test_pdf_error_handling() {
    log_info "=== Starting PDF Error Handling Tests ==="

    # Test 11: Try to add directory instead of file
    assert_command_fails "Add directory as PDF" \
        "run_starlight_with_output '/addpdf $TEST_DATA_DIR'" \
        "not a file"

    # Test 12: Try to add empty file
    local empty_file="$TEST_DATA_DIR/empty.txt"
    touch "$empty_file"
    assert_command_fails "Add empty file as PDF" \
        "run_starlight_with_output '/addpdf $empty_file'" \
        "empty"
    rm -f "$empty_file"

    # Test 13: /unloadpdf without filename
    assert_command_fails "Unload PDF without filename" \
        "run_starlight_with_output '/unloadpdf'" \
        "Usage"

    # Test 14: /addpdf without filename
    assert_command_fails "Add PDF without filename" \
        "run_starlight_with_output '/addpdf'" \
        "Usage"

    log_info "=== PDF Error Handling Tests Complete ==="
}

# Test suite: Multiple PDFs
test_multiple_pdfs() {
    log_info "=== Starting Multiple PDFs Tests ==="

    # Create a second test document
    cat > "$TEST_DATA_DIR/test_document2.txt" << 'EOF'
This is a second test document.
It contains different content for testing multiple PDFs.

Topics covered:
- Multiple document handling
- Document switching
- Context from multiple sources

This document is for testing how Starlight CLI handles multiple loaded PDFs.
EOF

    # Test 15: Add multiple PDFs
    if [ -f "$TEST_DATA_DIR/test_document.txt" ] && [ -f "$TEST_DATA_DIR/test_document2.txt" ]; then
        run_starlight_with_output "/addpdf $TEST_DATA_DIR/test_document.txt"
        sleep 3

        run_starlight_with_output "/addpdf $TEST_DATA_DIR/test_document2.txt"
        sleep 3

        # Test 16: Verify multiple PDFs are listed
        assert_contains "List multiple PDFs" \
            "run_starlight_with_output '/listpdf'" \
            "test_document2"

        # Test 17: Query that might use both documents
        run_starlight_with_output "What information do you have from the loaded documents?"
        sleep 5

        # Test 18: Unload one PDF
        run_starlight_with_output "/unloadpdf $TEST_DATA_DIR/test_document.txt"
        sleep 1

        # Verify one PDF remains
        assert_contains "List PDFs after unloading one" \
            "run_starlight_with_output '/listpdf'" \
            "test_document2"

        # Clean up second PDF
        run_starlight_with_output "/unloadpdf $TEST_DATA_DIR/test_document2.txt"
    else
        log_warning "Could not create test documents for multiple PDF tests"
    fi

    # Clean up test files
    rm -f "$TEST_DATA_DIR/test_document2.txt"

    log_info "=== Multiple PDFs Tests Complete ==="
}

# Run all RAG tests
main() {
    # Initialize test environment
    setup_test_environment

    # Run test suites
    test_pdf_processing
    test_rag_query
    test_pdf_unloading
    test_pdf_error_handling
    test_multiple_pdfs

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
