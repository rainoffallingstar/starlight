#!/bin/bash

# Image Processing Tests
# Tests for /image, /imageinfo, /imagedir, /generate commands

# Source test helpers
source "$(dirname "${BASH_SOURCE[0]}")/../lib/test_helpers.sh"
source "$(dirname "${BASH_SOURCE[0]}")/../lib/assertions.sh"

# Create test images if they don't exist
create_test_images() {
    # Create a simple test image using base64 encoded 1x1 PNG
    local test_image="$TEST_DATA_DIR/test_image.png"

    if [ ! -f "$test_image" ]; then
        log_info "Creating test image..."

        # Create a minimal 1x1 PNG (red pixel)
        echo "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8/5+hHgAHggJ/PchI7wAAAABJRU5ErkJggg==" | \
            base64 -d > "$test_image"

        # Create a test JPEG (1x1 black pixel)
        local test_jpeg="$TEST_DATA_DIR/test_image.jpg"
        echo "/9j/4AAQSkZJRgABAQEAYABgAAD/2wBDAAEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQH/2wBDAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQH/wAARCAABAAEDASIAAhEBAxEB/8QAFQABAQAAAAAAAAAAAAAAAAAAAAv/xAAUEAEAAAAAAAAAAAAAAAAAAAAA/8QAFQEBAQAAAAAAAAAAAAAAAAAAAAX/xAAUEQEAAAAAAAAAAAAAAAAAAAAA/9oADAMBAAIRAxEAPwA/8A8A==" | \
            base64 -d > "$test_jpeg"
    fi
}

# Test suite: Image Loading
test_image_loading() {
    log_info "=== Starting Image Loading Tests ==="

    create_test_images

    # Test 1: /imageinfo when no image has been processed
    assert_contains "Image info when no image" \
        "run_starlight_with_output '/imageinfo'" \
        "No image"

    # Test 2: /image with PNG file
    if [ -f "$TEST_DATA_DIR/test_image.png" ]; then
        assert_contains "Load PNG image" \
            "run_starlight_with_output '/image $TEST_DATA_DIR/test_image.png'" \
            "Image loaded"

        # Test 3: /imageinfo after loading
        assert_contains "Image info shows details" \
            "run_starlight_with_output '/imageinfo'" \
            "PNG"

        # Test 4: Verify image metadata
        assert_contains "Image info shows dimensions" \
            "run_starlight_with_output '/imageinfo'" \
            "Size:"
    fi

    # Test 5: /image with JPEG file
    if [ -f "$TEST_DATA_DIR/test_image.jpg" ]; then
        assert_contains "Load JPEG image" \
            "run_starlight_with_output '/image $TEST_DATA_DIR/test_image.jpg'" \
            "Image loaded"

        assert_contains "Image info shows JPEG type" \
            "run_starlight_with_output '/imageinfo'" \
            "JPEG"
    fi

    log_info "=== Image Loading Tests Complete ==="
}

# Test suite: Image Directory Management
test_image_directory() {
    log_info "=== Starting Image Directory Tests ==="

    # Test 6: /imagedir without argument (show current)
    assert_contains "Show current image directory" \
        "run_starlight_with_output '/imagedir'" \
        "Image directory"

    # Test 7: /imagedir with custom path
    local custom_dir="/tmp/starlight_test_images"
    mkdir -p "$custom_dir"

    assert_contains "Set custom image directory" \
        "run_starlight_with_output '/imagedir $custom_dir'" \
        "Image directory set"

    # Verify directory was set
    assert_contains "Verify custom directory set" \
        "run_starlight_with_output '/imagedir'" \
        "$custom_dir"

    # Test 8: Reset to default
    assert_contains "Reset to default image directory" \
        "run_starlight_with_output '/imagedir'" \
        "Image directory"

    # Clean up
    rm -rf "$custom_dir"

    log_info "=== Image Directory Tests Complete ==="
}

# Test suite: Image Generation
test_image_generation() {
    log_info "=== Starting Image Generation Tests ==="

    # Test 9: /generate command with simple prompt
    if [ -f "$TEST_CONFIG" ] && grep -q "imagegen" "$TEST_CONFIG"; then
        log_info "Testing image generation with configured API..."

        # Generate image - this may take time
        run_starlight_with_output '/generate A simple red circle'

        # Wait for image generation (may take up to 30 seconds)
        sleep 15

        # Test 10: Check if image was generated
        # Note: Image might be generated asynchronously
        assert_image_generated "Image generation" "*.png"

        # Test 11: /generate with more complex prompt
        run_starlight_with_output '/generate A blue square on white background'
        sleep 15

        # Test 12: Generate with specific style
        run_starlight_with_output '/generate Test image in cartoon style'
        sleep 15
    else
        log_warning "Image generation not configured, skipping generation tests"
        SKIP_COUNT=$((SKIP_COUNT + 3))
    fi

    log_info "=== Image Generation Tests Complete ==="
}

# Test suite: Image Error Handling
test_image_error_handling() {
    log_info "=== Starting Image Error Handling Tests ==="

    # Test 13: /image with non-existent file
    assert_command_fails "Load non-existent image" \
        "run_starlight_with_output '/image non_existent_image.png'" \
        "not found"

    # Test 14: /image with directory instead of file
    assert_command_fails "Load directory as image" \
        "run_starlight_with_output '/image $TEST_DATA_DIR'" \
        "not a file"

    # Test 15: /image without filename
    assert_command_fails "Image command without filename" \
        "run_starlight_with_output '/image'" \
        "Usage"

    # Test 16: /generate without prompt
    assert_command_fails "Generate without prompt" \
        "run_starlight_with_output '/generate'" \
        "Usage"

    # Test 17: /imagedir with invalid path
    assert_command_fails "Set invalid image directory" \
        "run_starlight_with_output '/imagedir /non/existent/path'" \
        "not found"

    # Test 18: Try to load non-image file
    local text_file="$TEST_DATA_DIR/not_an_image.txt"
    echo "This is not an image" > "$text_file"
    assert_command_fails "Load text file as image" \
        "run_starlight_with_output '/image $text_file'" \
        "not a valid image"
    rm -f "$text_file"

    log_info "=== Image Error Handling Tests Complete ==="
}

# Test suite: Image in Conversation Context
test_image_in_conversation() {
    log_info "=== Starting Image in Conversation Tests ==="

    # Test 19: Load image and ask question about it
    if [ -f "$TEST_DATA_DIR/test_image.png" ]; then
        run_starlight_with_output "/image $TEST_DATA_DIR/test_image.png"
        sleep 2

        # Ask about the image
        run_starlight_with_output "What do you see in this image?"
        sleep 5

        # Verify response mentions image
        assert_conversation_contains "Response acknowledges image" \
            "image" "assistant"
    fi

    # Test 20: Multiple images in conversation
    if [ -f "$TEST_DATA_DIR/test_image.png" ] && [ -f "$TEST_DATA_DIR/test_image.jpg" ]; then
        run_starlight_with_output "/image $TEST_DATA_DIR/test_image.png"
        sleep 2

        run_starlight_with_output "/image $TEST_DATA_DIR/test_image.jpg"
        sleep 2

        run_starlight_with_output "How many images have I shown you?"
        sleep 5

        assert_conversation_contains "Response counts images" \
            "images" "assistant"
    fi

    log_info "=== Image in Conversation Tests Complete ==="
}

# Run all image processing tests
main() {
    # Initialize test environment
    setup_test_environment

    # Run test suites
    test_image_loading
    test_image_directory
    test_image_generation
    test_image_error_handling
    test_image_in_conversation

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
