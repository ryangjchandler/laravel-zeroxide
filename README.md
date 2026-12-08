# Zeroxide

A starter template for console applications built with [Laravel Rust](https://laravel.com/rust). It's Laravel Zero for Rust: the framework's commands, prompts, progress bars, scheduler, container, config, cache, queues, and HTTP client, compiled into one standalone binary with no web server or frontend.

## Getting started

<!-- app:rename -->
Create a repository from this template, then give your application its name. The command renames the package and binary and updates `APP_NAME`, then leaves the command list:

```shell
cargo run -- app:rename acme
```
<!-- /app:rename -->

You need Rust 1.99 or newer.

```shell
cargo run              # list the available commands
cargo run -- inspire   # run a command
cargo test
```

Copy `.env.example` to `.env` if you want to change settings locally. The binary runs without a `.env` file.

The [docs](docs/README.md) cover commands, configuration, scheduling, testing, distribution, and updating.

## Writing commands

Add a file under `src/console/`, declare it in `src/console/mod.rs`, and annotate an async function with `#[command]`:

```rust
use laravel::console::{Console, command};

/// Greet someone.
#[command("greet")]
async fn greet(
    /// Who to greet.
    name: String,
    /// Shout the greeting.
    #[arg(long)]
    shout: bool,
    console: &mut Console,
) {
    let greeting = format!("Hello, {name}!");

    console.line(if shout { greeting.to_uppercase() } else { greeting });
}
```

```shell
cargo run -- greet Taylor --shout
```

The [console guide](https://laravel.com/rust/docs/console) covers arguments, styled output, tables, prompts, progress bars, signals, and testing. The same guide ships inside the crate for your installed version; `node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs` prints its location.

## Scheduling

`src/console/mod.rs` holds the schedule. Run due tasks from cron with `your-app schedule:run`, or keep `your-app schedule:work` running.

## Optional features

The template depends on `laravel-rust` without its web defaults. Enable what you need in `Cargo.toml`, for example a SQLite database:

```toml
laravel-rust = { version = "0.3", default-features = false, features = ["database-sqlite"] }
```

Other features include `database-postgres`, `database-mysql`, `redis`, `sqs`, `s3`, `ses`, and `opentelemetry`.

## Releasing

Push a tag such as `v1.0.0` and the release workflow builds binaries for Linux (x86_64 and arm64), macOS (Apple silicon), and Windows, and attaches them to a GitHub release.

```shell
cargo build --release   # build one locally at target/release/<name>
```

## Working with agents

`AGENTS.md` and the skills in `.agents/skills/` point coding agents at the framework docs bundled with your installed `laravel-rust` version.

To pull in later changes to this template, ask your agent to update the app to the latest Zeroxide template. The `updating-zeroxide` skill replays the template's changes since your app was created and keeps your own edits. It records the template commit it reached in `Cargo.toml`, so the next update starts from there.

## License

MIT.
