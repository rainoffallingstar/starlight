# Repository Guidelines

## Project Structure & Module Organization

- `src/`: Rust implementation (primary).
  - Entry point: `src/main.rs` (thin wrapper calling `starlight_minimal::app::run`).
  - App orchestration: `src/app/` (bootstrap, interactive loop, chat backend, mock/live behavior).
  - Core modules: `src/command_processor/`, `src/session_manager/`, `src/rag/`, `src/image/`, `src/services/`, `src/ui/`.
- `tests/`: Bash-based integration test suite and fixtures (see `tests/README.md`).
- `R/starlight.R`: Legacy R implementation (kept for reference/compatibility; Rust is the default).
- Runtime/user data (not committed; gitignored where applicable): `chat_logs/`, `image_gen/`, `document/`.

## Build, Test, and Development Commands

From repo root:

- `cargo build`: Debug build to `target/debug/starlight`.
- `cargo build --release`: Optimized build to `target/release/starlight`.
- `cargo test`: Runs Rust unit/integration tests (when present).
- `cargo fmt` / `cargo fmt --check`: Format/check formatting (rustfmt).
- `cargo clippy`: Lints Rust code.
- `./install.sh`: Builds and optionally installs `starlight` (may use `sudo`).
- `./tests/verify_tests.sh`: Sanity-checks the test harness (builds if needed).
- `./tests/comprehensive_test.sh -m -f`: Fast integration tests in mock mode.

## Coding Style & Naming Conventions

- Rust formatting is enforced by `rustfmt`; use standard Rust conventions:
  - 4-space indentation (rustfmt-controlled), `snake_case` for modules/functions, `PascalCase` for types.
- Prefer small, focused modules and explicit error contexts (`anyhow`/`thiserror` are used).
- Keep CLI/UI output stable: many integration tests assert on specific strings.
- Avoid committing local config/secrets: use env vars, and keep `test.yaml`/`config.yaml` local.

## Testing Guidelines

- Integration tests live under `tests/tests/` and are grouped by category (e.g., `01_session_mgmt.sh`).
- Use mock mode for routine changes: `./tests/comprehensive_test.sh -m`.
- Full API tests require a valid `test.yaml` plus tools like `jq` and `timeout`.

## Commit & Pull Request Guidelines

- Commit messages in this repo are simple, imperative summaries (e.g., “Add …”, “Update …”, “Enhance …”).
- PRs should include:
  - What changed + why, plus how you validated (`cargo test`, `cargo clippy`, `./tests/comprehensive_test.sh -m -f`).
  - Config or behavior changes called out explicitly; avoid committing secrets (API keys belong in env vars, not YAML).
