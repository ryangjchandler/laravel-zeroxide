---
name: writing-laravel-rust-apps
description: Builds and refactors console commands, scheduled tasks, services, and other code in this console-only Laravel for Rust application, using the installed framework's Markdown documentation. Use when adding or changing commands, prompts, output, scheduling, HTTP client calls, cache, queues, config sections, or any application code.
---

# Writing Console Applications with Laravel for Rust

## 1. Consult the Installed Framework Docs

The `laravel-rust` crate bundles the Markdown documentation for the exact version this application depends on. Read the relevant guide before using or changing a framework API. Never guess from Laravel PHP, Laravel Zero, or other Rust CLI frameworks.

Locate the docs directory:

```sh
node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs
```

| Topic | Guide |
| --- | --- |
| Commands, arguments, output, prompts, progress, signals, testing commands | `console.md` |
| Scheduled tasks | `scheduling.md` |
| Config sections and `.env` | `configuration.md` |
| Services and `Inject<T>` | `container.md` |
| HTTP client | `http-client.md` |
| Cache, queues, events, processes, files | `cache.md`, `queues.md`, `events.md`, `processes.md`, `filesystem.md` |
| Time, strings, logging | `time.md`, `strings.md`, `logging.md` |
| Tests | `testing.md` (see "Testing console commands") |

The web guides (routing, handlers, Inertia, sessions) don't apply: this application has no HTTP server.

## 2. Where Things Live

| Thing | Location |
| --- | --- |
| Application configuration | `src/app.rs` |
| Commands | `src/console/`, one file per command, declared in `src/console/mod.rs` |
| The schedule | `src/console/mod.rs` |
| The bare-binary command list | `src/console/default.rs` (leave it in place) |
| Reusable domain operations | `src/actions/` |
| Services and API clients | `src/services/` |
| Config sections | `src/config/` |
| Tests | `tests/` |

Declare every new module with `mod`. Laravel discovers `#[command]` functions, schedules, and services in any declared module, but Rust skips undeclared files without a warning.

## 3. Writing Commands

- Prefer `#[command("namespace:name")]` functions. The doc comment becomes the description in `list`, and each parameter's doc comment documents that argument.
- Take `&mut Console` for output and prompts, `Inject<T>` for services, and `Section<T>` for config. Import `clap` from `laravel::console`, never as a separate dependency.
- Write results to stdout (`line`, `table`, `markup`) and status messages to stderr (`info`, `success`, `warn`, `error`) so piped output stays clean. Wrap user-supplied text with `escape_markup`.
- Give every prompt a `.default(..)` when the command may run unattended (`--no-interaction`, cron, CI).
- Return `laravel::Result<()>` and use `?`, or `laravel::Result<u8>` when the exit code matters.
- Mark commands that never exit with `long_running`, and use `console.trap_shutdown()` for graceful Ctrl+C handling.
- Move logic that other commands or the scheduler reuse into `src/actions/` or `src/services/`, keeping commands thin.

## 4. Style

- Name types with domain nouns and functions with verbs. Keep files short and cohesive; don't create `utils` or `helpers` modules.
- Use early returns and `?` to keep the main path flat.
- Comment only a non-obvious *why*, in one line ending with `...`.
- Read the current time with `laravel::now()` so tests can travel in time.
- Optional framework capabilities (`database-sqlite`, `database-postgres`, `database-mysql`, `redis`, `sqs`, `s3`, `ses`, `opentelemetry`) are Cargo features on `laravel-rust`. Enable one in `Cargo.toml` before using it.
- Keep `[lib] name = "app"` in `Cargo.toml`; tests import the application as `app`.

## 5. Testing

Test commands through `app.command("name args")` in `tests/`, asserting on `assert_successful`, `assert_output_contains` (stdout), and `assert_error_output_contains` (stderr). Script prompts with `expects_question`, `expects_confirmation`, and `expects_choice`. Commands run their real side effects in tests, so use fakes or temporary paths for anything that writes outside the test.
