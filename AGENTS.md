# Laravel Rust Console Application

This is a console-only application built on Laravel Rust (`laravel-rust`). It compiles to a single binary with no HTTP server and no frontend. Running the binary with no command lists the available commands.

## Project Layout

- `src/main.rs` runs the application.
- `src/app.rs` configures it (`Application::configure()`): providers, services, config overrides.
- `src/console/` holds commands, one per file; `src/console/mod.rs` declares them and holds the schedule.
- `src/console/default.rs` replaces the framework's `serve` default so the bare binary lists commands. Keep it.
- `src/internal/file_store.rs` is the `file` cache store that `src/app.rs` registers. The scheduler uses it for overlap locks.
- `src/testing.rs` builds the application for tests.
- `tests/` holds command tests (`#[laravel::test]`).

## Commands

- Run a command: `cargo run -- <command>` (for example `cargo run -- inspire`, `cargo run -- list`)
- Run tests: `cargo test`
- Lint: `cargo clippy --all-targets -- -D warnings`
- Format: `cargo fmt`
- Build a release binary: `cargo build --release`

## Conventions

- Check the installed framework docs before using a framework API. Load the `writing-laravel-rust-apps` skill to find them; `console.md` covers commands, prompts, output, and testing.
- Match the existing commands' shape. Keep commands thin and move reusable logic into `src/actions/` or `src/services/`.
- Write results to stdout and status messages to stderr so the binary works in pipes.
- Test command behavior with `app.command(..)`, not framework behavior.

## Skills

Load the relevant skill under `.agents/skills/`:

- `writing-laravel-rust-apps` for locating version-matched docs, writing commands, and project structure.
- `upgrading-laravel-rust` for upgrading `laravel-rust` and applying its upgrade guide.
- `updating-zeroxide` for bringing the app's structure up to date with the latest Zeroxide template.
