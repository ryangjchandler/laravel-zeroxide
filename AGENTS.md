# Laravel Rust Console Application

This is a console-only application built on Laravel Rust (`laravel-rust`). It compiles to a single binary with no HTTP server and no frontend. Running the binary with no command lists the available commands.

## Project Layout

- `src/main.rs` runs the application with `zeroxide::run!`.
- `src/app.rs` configures it, starting from `zeroxide::configure!()`: providers, services, config overrides.
- `src/console/` holds commands, one per file; `src/console/mod.rs` declares them and holds the schedule.
- The `zeroxide` crate (https://github.com/ryangjchandler/laravel-zeroxide-framework) makes the bare binary list commands, makes `--version` print the app's version, adds the `about` and `app:rename` commands, and provides the `file` cache store, which is the default store and holds the scheduler's overlap locks. Change its behavior through `src/app.rs`, not by copying its code.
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
