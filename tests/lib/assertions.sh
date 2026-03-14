#!/bin/bash

# Additional assertion functions for Starlight CLI tests
# Extends the basic test_helpers.sh with more specific assertions

# Source the base helpers
source "$(dirname "${BASH_SOURCE[0]}")/test_helpers.sh"

# Assert that a session exists with specific properties
assert_session_exists() {
    local test_name="$1"
    local session_id="$2"
    local expected_title="${3:-}"

    TEST_COUNT=$((TEST_COUNT + 1))

    log_info "Testing: $test_name"

    local session_file="$CHAT_LOGS_DIR/chat_${session_id}.json"

    if [ ! -f "$session_file" ]; then
        log_error "$test_name - Session file not found: $session_file"
        FAIL_COUNT=$((FAIL_COUNT + 1))
        ERRORS="$ERRORS\n$test_name: Session file not found"
        return 1
    fi

    if [ -n "$expected_title" ]; then
        local actual_title
        if command -v jq &> /dev/null; then
            actual_title=$(jq -r '.title' "$session_file" 2>/dev/null)
        else
            local json_content=$(cat "$session_file" 2>/dev/null)
            actual_title=$(json_get "$json_content" "title")
        fi
        if [ "$actual_title" != "$expected_title" ]; then
            log_error "$test_name - Expected title '$expected_title', found '$actual_title'"
            FAIL_COUNT=$((FAIL_COUNT + 1))
            ERRORS="$ERRORS\n$test_name: Title mismatch"
            return 1
        fi
    fi

    log_success "$test_name"
    PASS_COUNT=$((PASS_COUNT + 1))
    return 0
}

# Assert that a PDF is loaded in RAG system
assert_pdf_loaded() {
    local test_name="$1"
    local pdf_filename="$2"
    local session_id="${3:-}"

    TEST_COUNT=$((TEST_COUNT + 1))

    log_info "Testing: $test_name"

    if [ -n "$session_id" ]; then
        local session_file="$CHAT_LOGS_DIR/chat_${session_id}.json"
    else
        # Find most recent session file
        local session_file=$(ls -t "$CHAT_LOGS_DIR"/chat_*.json 2>/dev/null | head -1)
    fi

    if [ ! -f "$session_file" ]; then
        log_error "$test_name - No session file found"
        FAIL_COUNT=$((FAIL_COUNT + 1))
        ERRORS="$ERRORS\n$test_name: No session file found"
        return 1
    fi

    local pdf_count
    if command -v jq &> /dev/null; then
        pdf_count=$(jq ".pdf_vectors | with_entries(select(.value.filename == \"$pdf_filename\")) | length" "$session_file" 2>/dev/null)
    else
        # Simple check: see if filename exists in JSON
        local json_content=$(cat "$session_file" 2>/dev/null)
        if echo "$json_content" | grep -q "\"$pdf_filename\""; then
            pdf_count=1
        else
            pdf_count=0
        fi
    fi

    if [ "$pdf_count" -gt 0 ]; then
        log_success "$test_name"
        PASS_COUNT=$((PASS_COUNT + 1))
        return 0
    else
        log_error "$test_name - PDF not loaded in RAG system: $pdf_filename"
        FAIL_COUNT=$((FAIL_COUNT + 1))
        ERRORS="$ERRORS\n$test_name: PDF not loaded"
        return 1
    fi
}

# Assert that memory slot contains specific content
assert_memory_slot() {
    local test_name="$1"
    local slot="$2"
    local expected_content="$3"
    local session_id="${4:-}"

    TEST_COUNT=$((TEST_COUNT + 1))

    log_info "Testing: $test_name"

    if [ -n "$session_id" ]; then
        local session_file="$CHAT_LOGS_DIR/chat_${session_id}.json"
    else
        # Find most recent session file
        local session_file=$(ls -t "$CHAT_LOGS_DIR"/chat_*.json 2>/dev/null | head -1)
    fi

    if [ ! -f "$session_file" ]; then
        log_error "$test_name - No session file found"
        FAIL_COUNT=$((FAIL_COUNT + 1))
        ERRORS="$ERRORS\n$test_name: No session file found"
        return 1
    fi

    local actual_content
    if command -v jq &> /dev/null; then
        actual_content=$(jq -r ".memory[\"slot_$slot\"] // empty" "$session_file" 2>/dev/null)
    else
        local json_content=$(cat "$session_file" 2>/dev/null)
        actual_content=$(echo "$json_content" | sed -n "s/.*\"slot_$slot\":[[:space:]]*\"\([^\"]*\)\".*/\1/p" | head -1)
    fi

    if [ "$actual_content" = "$expected_content" ] || printf '%s' "$actual_content" | grep -Fq -- "$expected_content"; then
        log_success "$test_name"
        PASS_COUNT=$((PASS_COUNT + 1))
        return 0
    else
        log_error "$test_name - Expected memory slot '$slot' to contain '$expected_content', found '$actual_content'"
        FAIL_COUNT=$((FAIL_COUNT + 1))
        ERRORS="$ERRORS\n$test_name: Memory slot content mismatch"
        return 1
    fi
}

# Assert that model is set correctly in session
assert_model_set() {
    local test_name="$1"
    local expected_model="$2"
    local session_id="${3:-}"

    TEST_COUNT=$((TEST_COUNT + 1))

    log_info "Testing: $test_name"

    if [ -n "$session_id" ]; then
        local session_file="$CHAT_LOGS_DIR/chat_${session_id}.json"
    else
        # Find most recent session file
        local session_file=$(ls -t "$CHAT_LOGS_DIR"/chat_*.json 2>/dev/null | head -1)
    fi

    if [ ! -f "$session_file" ]; then
        log_error "$test_name - No session file found"
        FAIL_COUNT=$((FAIL_COUNT + 1))
        ERRORS="$ERRORS\n$test_name: No session file found"
        return 1
    fi

    local actual_model
    if command -v jq &> /dev/null; then
        actual_model=$(jq -r '.model' "$session_file" 2>/dev/null)
    else
        local json_content=$(cat "$session_file" 2>/dev/null)
        actual_model=$(json_get "$json_content" "model")
    fi

    if [ "$actual_model" = "$expected_model" ]; then
        log_success "$test_name"
        PASS_COUNT=$((PASS_COUNT + 1))
        return 0
    else
        log_error "$test_name - Expected model '$expected_model', found '$actual_model'"
        FAIL_COUNT=$((FAIL_COUNT + 1))
        ERRORS="$ERRORS\n$test_name: Model mismatch"
        return 1
    fi
}

# Assert that provider override is set
assert_provider_override() {
    local test_name="$1"
    local expected_provider="$2"
    local expected_model="${3:-}"
    local session_id="${4:-}"

    TEST_COUNT=$((TEST_COUNT + 1))

    log_info "Testing: $test_name"

    if [ -n "$session_id" ]; then
        local session_file="$CHAT_LOGS_DIR/chat_${session_id}.json"
    else
        # Find most recent session file
        local session_file=$(ls -t "$CHAT_LOGS_DIR"/chat_*.json 2>/dev/null | head -1)
    fi

    if [ ! -f "$session_file" ]; then
        log_error "$test_name - No session file found"
        FAIL_COUNT=$((FAIL_COUNT + 1))
        ERRORS="$ERRORS\n$test_name: No session file found"
        return 1
    fi

    local provider_exists
    local actual_provider
    if command -v jq &> /dev/null; then
        provider_exists=$(jq '.provider_override' "$session_file" 2>/dev/null)
        actual_provider=$(jq -r '.provider_override.provider_name' "$session_file" 2>/dev/null)
    else
        local json_content=$(cat "$session_file" 2>/dev/null)
        if echo "$json_content" | grep -q "provider_override"; then
            provider_exists="found"
            actual_provider=$(echo "$json_content" | sed -n 's/.*"provider_name":[[:space:]]*"\([^"]*\)".*/\1/p' | head -1)
        else
            provider_exists="null"
            actual_provider=""
        fi
    fi

    if [ "$provider_exists" = "null" ]; then
        log_error "$test_name - No provider override found"
        FAIL_COUNT=$((FAIL_COUNT + 1))
        ERRORS="$ERRORS\n$test_name: No provider override"
        return 1
    fi

    if [ "$actual_provider" != "$expected_provider" ]; then
        log_error "$test_name - Expected provider '$expected_provider', found '$actual_provider'"
        FAIL_COUNT=$((FAIL_COUNT + 1))
        ERRORS="$ERRORS\n$test_name: Provider mismatch"
        return 1
    fi

    if [ -n "$expected_model" ]; then
        local actual_model
        if command -v jq &> /dev/null; then
            actual_model=$(jq -r '.provider_override.model' "$session_file" 2>/dev/null)
        else
            if command -v python3 &> /dev/null; then
                actual_model=$(python3 -c 'import json,sys; v=json.load(open(sys.argv[1])); print((v.get("provider_override") or {}).get("model",""))' "$session_file" 2>/dev/null)
            else
                local json_content=$(cat "$session_file" 2>/dev/null)
                actual_model=$(echo "$json_content" | awk '
                    /"provider_override"[[:space:]]*:/ {in=1}
                    in && /"model"[[:space:]]*:/ {gsub(/.*"model"[[:space:]]*:[[:space:]]*"/,""); gsub(/".*/,""); print; exit}
                    in && /^[[:space:]]*}[[:space:]]*,?[[:space:]]*$/ {in=0}
                ' | head -1)
            fi
        fi
        if [ "$actual_model" != "$expected_model" ]; then
            log_error "$test_name - Expected model '$expected_model', found '$actual_model'"
            FAIL_COUNT=$((FAIL_COUNT + 1))
            ERRORS="$ERRORS\n$test_name: Provider model mismatch"
            return 1
        fi
    fi

    log_success "$test_name"
    PASS_COUNT=$((PASS_COUNT + 1))
    return 0
}

# Assert that image file exists in image generation directory
assert_image_generated() {
    local test_name="$1"
    local image_pattern="$2"

    TEST_COUNT=$((TEST_COUNT + 1))

    log_info "Testing: $test_name"

    # Find image matching pattern
    local image_files=$(find "$IMAGE_GEN_DIR" -name "$image_pattern" -type f 2>/dev/null)

    if [ -n "$image_files" ]; then
        log_success "$test_name"
        PASS_COUNT=$((PASS_COUNT + 1))
        return 0
    else
        log_error "$test_name - No image found matching pattern: $image_pattern"
        FAIL_COUNT=$((FAIL_COUNT + 1))
        ERRORS="$ERRORS\n$test_name: Image not generated"
        return 1
    fi
}

# Assert conversation contains specific message
assert_conversation_contains() {
    local test_name="$1"
    local expected_content="$2"
    local role="${3:-assistant}"
    local session_id="${4:-}"

    TEST_COUNT=$((TEST_COUNT + 1))

    log_info "Testing: $test_name"

    if [ -n "$session_id" ]; then
        local session_file="$CHAT_LOGS_DIR/chat_${session_id}.json"
    else
        # Find most recent session file
        local session_file=$(ls -t "$CHAT_LOGS_DIR"/chat_*.json 2>/dev/null | head -1)
    fi

    if [ ! -f "$session_file" ]; then
        log_error "$test_name - No session file found"
        FAIL_COUNT=$((FAIL_COUNT + 1))
        ERRORS="$ERRORS\n$test_name: No session file found"
        return 1
    fi

    local content_found
    if command -v jq &> /dev/null; then
        content_found=$(jq ".conversations[] | select(.role == \"$role\" and (.content | contains(\"$expected_content\")))" "$session_file" 2>/dev/null)
    else
        # Simple check: look for role and expected content in JSON
        local json_content=$(cat "$session_file" 2>/dev/null)
        if echo "$json_content" | grep -q "\"role\": \"$role\"" && echo "$json_content" | grep -q "$expected_content"; then
            content_found="found"
        else
            content_found=""
        fi
    fi

    if [ -n "$content_found" ]; then
        log_success "$test_name"
        PASS_COUNT=$((PASS_COUNT + 1))
        return 0
    else
        log_error "$test_name - Conversation does not contain expected content from $role: $expected_content"
        FAIL_COUNT=$((FAIL_COUNT + 1))
        ERRORS="$ERRORS\n$test_name: Conversation content not found"
        return 1
    fi
}

# Assert that command fails with specific error pattern
assert_command_fails() {
    local test_name="$1"
    local command="$2"
    local expected_error_pattern="${3:-}"

    TEST_COUNT=$((TEST_COUNT + 1))

    log_info "Testing: $test_name (expected to fail or show error)"

    # Run command with timeout and capture output
    output=$(timeout 30s bash -c "$command" 2>&1)
    local exit_code=$?

    if [ $exit_code -eq 0 ] && [ -z "$expected_error_pattern" ]; then
        # Command succeeded when no error pattern was expected
        log_error "$test_name - Command succeeded when it should have failed"
        FAIL_COUNT=$((FAIL_COUNT + 1))
        ERRORS="$ERRORS\n$test_name: Command should have failed"
        return 1
    elif [ $exit_code -eq 0 ] && [ -n "$expected_error_pattern" ]; then
        # Command succeeded but we expect an error message in output
        if echo "$output" | grep -q "$expected_error_pattern"; then
            log_success "$test_name"
            PASS_COUNT=$((PASS_COUNT + 1))
            return 0
        else
            log_error "$test_name - Expected error pattern not found: $expected_error_pattern"
            log_error "Output: $output"
            FAIL_COUNT=$((FAIL_COUNT + 1))
            ERRORS="$ERRORS\n$test_name: Expected error pattern not found"
            return 1
        fi
    elif [ $exit_code -ne 0 ]; then
        # Command failed as expected
        if [ -n "$expected_error_pattern" ]; then
            if echo "$output" | grep -q "$expected_error_pattern"; then
                log_success "$test_name"
                PASS_COUNT=$((PASS_COUNT + 1))
                return 0
            else
                log_warning "$test_name - Command failed but error pattern not matched"
                PASS_COUNT=$((PASS_COUNT + 1))
                return 0
            fi
        else
            log_success "$test_name"
            PASS_COUNT=$((PASS_COUNT + 1))
            return 0
        fi
    else
        log_success "$test_name"
        PASS_COUNT=$((PASS_COUNT + 1))
        return 0
    fi
}

# Export additional assertion functions
export -f assert_session_exists assert_pdf_loaded assert_memory_slot
export -f assert_model_set assert_provider_override assert_image_generated
export -f assert_conversation_contains assert_command_fails
