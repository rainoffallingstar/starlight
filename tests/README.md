# Starlight CLI Test Suite

This directory contains a comprehensive automated test suite for the Starlight CLI application.

## Overview

The test suite covers all major functionality of Starlight CLI:

- **Session Management**: Create, switch, delete, and manage chat sessions
- **Basic Commands**: Help, debug, history, clean, clear, etc.
- **RAG Functionality**: PDF processing, document retrieval, context injection
- **Image Processing**: Image loading, display, and AI generation
- **Model Management**: Model switching, provider configuration, API testing
- **Memory Management**: Persistent memory slots for context
- **Integration Workflows**: End-to-end testing of combined features
- **Error Handling**: Graceful failure handling and recovery

## Quick Start

### Run All Tests
```bash
./comprehensive_test.sh
```

### Run Specific Test Categories
```bash
./comprehensive_test.sh session commands rag
```

### Run Tests with Options
```bash
# Verbose output
./comprehensive_test.sh -v

# Skip slow tests (image generation, API calls)
./comprehensive_test.sh -f

# Use mock provider instead of real API
./comprehensive_test.sh -m

# Generate HTML report
./comprehensive_test.sh -r report.html
```

## Test Categories

| Category | Test File | Description |
|----------|-----------|-------------|
| `session` | `01_session_mgmt.sh` | Session creation, switching, deletion, persistence |
| `commands` | `02_commands.sh` | Basic commands, CLI arguments, error cases |
| `rag` | `03_rag.sh` | PDF loading, vector search, context retrieval |
| `image` | `04_image.sh` | Image processing, generation, display |
| `model` | `05_model_mgmt.sh` | Model switching, provider configuration |
| `memory` | `06_memory.sh` | Memory slots, context persistence |
| `workflow` | `07_workflows.sh` | Integration tests, end-to-end workflows |
| `error` | `08_error_handling.sh` | Error conditions, edge cases |

## Test Structure

### Directory Layout
```
tests/
├── comprehensive_test.sh    # Main test runner
├── lib/                    # Test utilities
│   ├── test_helpers.sh     # Core test functions
│   └── assertions.sh       # Assertion helpers
├── tests/                  # Individual test suites
│   ├── 01_session_mgmt.sh
│   ├── 02_commands.sh
│   ├── ...
│   └── 08_error_handling.sh
├── data/                   # Test data files
│   ├── test_document.txt
│   ├── test_image.png
│   └── test_prompts.txt
└── reports/                # Test reports and output
```

### Test Helpers

The test suite provides several helper functions:

- `assert_success()` - Verify command succeeds
- `assert_contains()` - Verify output contains specific text
- `assert_command_fails()` - Verify command fails as expected
- `run_starlight()` - Execute Starlight CLI with commands
- `setup_test_environment()` - Prepare test environment
- `cleanup_test_environment()` - Clean up after tests

## Configuration

### Test Configuration
Tests use the `test.yaml` configuration file by default. This file contains:

- Magic provider API configuration
- Embedding service settings
- Image generation API settings

### Environment Variables
- `VERBOSE` - Enable verbose output
- `SKIP_SLOW_TESTS` - Skip time-consuming tests
- `USE_MOCK_PROVIDER` - Use mock instead of real API

## Running Individual Tests

You can run individual test suites directly:

```bash
# Run only session management tests
./tests/01_session_mgmt.sh

# Run with mock provider
USE_MOCK_PROVIDER=true ./tests/01_session_mgmt.sh

# Run with verbose output
VERBOSE=true ./tests/01_session_mgmt.sh
```

## Test Reports

After running tests, reports are generated in the `tests/reports/` directory:

- Text reports with detailed test results
- HTML reports (when requested with `-r` option)
- Backup of original chat logs and generated images

## Prerequisites

1. **Rust Toolchain**: Install Rust 1.70+ or later
2. **Starlight CLI**: Built from source (`cargo build --release`)
3. **Test Configuration**: Valid `test.yaml` with API credentials
4. **Test Data**: Sample PDF and image files for testing
5. **jq**: JSON processor for parsing session files
6. **Python3**: For some test data generation

### Install Dependencies
```bash
# Ubuntu/Debian
sudo apt-get install jq

# macOS
brew install jq

# Arch Linux
sudo pacman -S jq
```

## Mock vs Real API Testing

### Mock Provider Mode
- Faster execution
- No API costs
- Tests functionality without network dependencies
- Use `-m` flag

### Real API Mode
- Tests actual API integration
- Verifies streaming responses
- Tests error handling with real network conditions
- Requires valid API credentials

## Writing New Tests

To add new test cases:

1. **Choose appropriate test file** or create new one
2. **Use existing assertion helpers** for consistency
3. **Follow naming conventions** (`test_*` functions)
4. **Clean up test data** after each test
5. **Document test purpose** clearly

### Example Test
```bash
test_new_feature() {
    log_info "=== Starting New Feature Tests ==="

    assert_contains "New command works" \
        "run_starlight_with_output '/newcommand'" \
        "Expected output"

    log_info "=== New Feature Tests Complete ==="
}
```

## Troubleshooting

### Common Issues

1. **Permission Denied**
   ```bash
   chmod +x tests/comprehensive_test.sh
   ```

2. **Test Configuration Not Found**
   - Ensure `test.yaml` exists in project root
   - Check API credentials are valid

3. **Build Failure**
   ```bash
   cd /path/to/starlight
   cargo build --release
   ```

4. **jq Not Found**
   ```bash
   # Ubuntu/Debian
   sudo apt-get install jq

   # macOS
   brew install jq
   ```

### Debug Mode

Enable verbose output to see detailed test execution:
```bash
./comprehensive_test.sh -v
```

Or for individual tests:
```bash
VERBOSE=true ./tests/01_session_mgmt.sh
```

## Contributing

When contributing to the test suite:

1. Add tests for new features
2. Update existing tests if needed
3. Ensure all tests pass before submitting
4. Document any special test requirements
5. Keep test data files minimal

## Test Coverage

The test suite aims for comprehensive coverage:

- ✅ All 30+ slash commands
- ✅ Session persistence and management
- ✅ RAG document processing
- ✅ Image handling and generation
- ✅ Model and provider switching
- ✅ Error conditions and edge cases
- ✅ Integration workflows
- ✅ Performance benchmarks

## Continuous Integration

These tests are designed to run in CI/CD pipelines:

```yaml
# Example GitHub Actions
- name: Run Tests
  run: |
    cargo build --release
    ./tests/comprehensive_test.sh -m -f
```

Use `-m` (mock) and `-f` (fast) flags for CI environments.