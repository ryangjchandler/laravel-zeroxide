# Configuration

## Environment variables

Laravel Rust reads its settings from environment variables, and from a `.env` file in the directory the binary runs in. Variables set in the shell take precedence over `.env`. The [configuration guide](https://laravel.com/rust/docs/configuration) lists every setting.

`.env.example` starts with settings that need no database or other services:

| Variable | Value | Why |
| --- | --- | --- |
| `LOG_CHANNEL` | `stderr` | Logs go to stderr, apart from your command's output. |
| `LOG_LEVEL` | `warn` | Keeps the framework's routine logs out of the terminal. Set `debug` while you investigate a problem. |
| `CACHE_STORE` | `file` | The [file store](#the-file-cache-store) keeps values between runs. Set `memory` to keep them for one run only. |
| `QUEUE_CONNECTION` | `sync` | Queued jobs run straight away, inside the command that dispatched them. |
| `MAIL_MAILER` | `log` | Mail is written to the log instead of sent. |

Without a `.env` file, the defaults match the table above except for two: `LOG_LEVEL` defaults to `info`, and `QUEUE_CONNECTION` to `database`. `CACHE_STORE` still defaults to `file`, as [the file cache store](#the-file-cache-store) explains. Set any of these in the environment where your binary runs.

## The file cache store

The `zeroxide` crate adds a `file` cache store. It keeps each value and lock as a file, so values last between runs and separate processes on one machine share them.

Where the files go depends on the build:

| Build | Directory |
| --- | --- |
| Debug (`cargo run`, `cargo test`) | `storage/framework/cache` in the directory the binary runs from |
| Release on Linux | `$XDG_CACHE_HOME/<name>`, or `~/.cache/<name>` |
| Release on macOS | `~/Library/Caches/<name>` |
| Release on Windows | `%LOCALAPPDATA%\<name>` |

`<name>` is your package name from `Cargo.toml`. A release binary keeps one cache per user, wherever it runs, so it doesn't leave a `storage` directory in each project its users run it from. Every `schedule:run` that one user starts shares that cache, so the scheduler's overlap locks still work. If the release binary can't find the user's cache directory, such as when `HOME` isn't set, it falls back to `storage/framework/cache`. To store the files elsewhere, replace the store in `src/app.rs`:

```rust
use std::path::PathBuf;

use laravel::config::cache::StoreConfig;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    zeroxide::configure!().with_config(|config, _| {
        let path = PathBuf::from("/var/cache/acme");
        config.cache.add_store("file", StoreConfig::custom("file").settings(path));
    })
}
```

Each operation holds an operating-system file lock, so `cache::add`, increments, and locks stay atomic when several processes use the store at once.

It's your application's default store. Laravel Rust falls back to the `memory` store when `CACHE_STORE` isn't set, so the `zeroxide` crate changes that fallback to `file`. A binary you ship therefore keeps its cache between runs even without a `.env`. Setting `CACHE_STORE` in `.env` or the environment, such as `CACHE_STORE=memory` or `CACHE_STORE=redis`, picks that store instead. You may also name the file store for one call with `cache::store("file")`. The scheduler uses it for its overlap locks, as [Scheduling](scheduling.md#overlap-and-shared-state) describes. Run `cache:prune` now and then, such as from your schedule, to delete expired files.

The file store doesn't coordinate several machines, and network file systems may not honor its file locks. Use `redis` or a database store for that. It also reads the real clock, so tests that move time with `app.travel` don't expire its values. Tests use the `memory` store by default.

## Ignoring `.env` in a distributed binary

A binary you hand to other people still reads `.env` from whatever directory it runs in. If someone runs your tool inside another project, such as a Laravel PHP application, that project's `.env` changes your tool's settings.

To read real environment variables only, replace the environment in `src/app.rs`:

```rust
use laravel::config::Env;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    zeroxide::configure!().replace_env(Env::from_iter(std::env::vars()))
}
```

Tests are unaffected, because `src/testing.rs` builds its own environment.

## The base path

Laravel Rust resolves `storage/` and other application paths against the directory the binary runs in. A tool that writes files writes them under that directory. That includes logs from the `daily` log channel, and the file cache store in debug builds. Release builds keep the file cache in the user's cache directory instead, as [the file cache store](#the-file-cache-store) describes. Set `APP_BASE_PATH` in the environment to choose a fixed directory, or build absolute paths yourself.

## Your own settings

For settings of your own, such as an API key, define a config section in `src/config/` and take it in a command with `Section<T>`. The [configuration guide](https://laravel.com/rust/docs/configuration#your-own-config-sections) shows how. Declare the module in `src/lib.rs` with `mod config;`.

## Optional framework features

Zeroxide depends on `laravel-rust` without its default features, which only provide web pages. Turn on what your application needs in `Cargo.toml`:

```toml
laravel-rust = { version = "0.3", default-features = false, features = ["database-sqlite"] }
```

| Feature | What it adds |
| --- | --- |
| `database-sqlite`, `database-postgres`, `database-mysql` | Database connections, models, and migrations. |
| `redis` | Redis connections, and the Redis cache store and queue driver. |
| `sqs` | Amazon SQS queues. |
| `s3` | S3-compatible file storage. |
| `ses` | Sending mail through Amazon SES. |
| `opentelemetry` | Exporting traces over OTLP. |

Every feature you turn on adds compile time and binary size.
