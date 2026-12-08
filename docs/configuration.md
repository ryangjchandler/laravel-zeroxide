# Configuration

## Environment variables

Laravel Rust reads its settings from environment variables, and from a `.env` file in the directory the binary runs in. Variables set in the shell take precedence over `.env`. The [configuration guide](https://laravel.com/rust/docs/configuration) lists every setting.

`.env.example` starts with settings that need no database or other services:

| Variable | Value | Why |
| --- | --- | --- |
| `LOG_CHANNEL` | `stderr` | Logs go to stderr, apart from your command's output. |
| `LOG_LEVEL` | `warn` | Keeps the framework's routine logs out of the terminal. Set `debug` while you investigate a problem. |
| `CACHE_STORE` | `memory` | The cache lives for one run of the binary. |
| `QUEUE_CONNECTION` | `sync` | Queued jobs run straight away, inside the command that dispatched them. |
| `MAIL_MAILER` | `log` | Mail is written to the log instead of sent. |

Without a `.env` file, the framework's defaults apply. They match the table above except for two: `LOG_LEVEL` defaults to `info`, and `QUEUE_CONNECTION` defaults to `database`. Set any of these in the environment where your binary runs, or switch to a shared store, such as `redis` or `database`, when you need state to last between runs.

## Ignoring `.env` in a distributed binary

A binary you hand to other people still reads `.env` from whatever directory it runs in. If someone runs your tool inside another project, such as a Laravel PHP application, that project's `.env` changes your tool's settings.

To read real environment variables only, replace the environment in `src/app.rs`:

```rust
use laravel::Application;
use laravel::config::Env;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure().replace_env(Env::from_iter(std::env::vars()))
}
```

Tests are unaffected, because `src/testing.rs` builds its own environment.

## The base path

Laravel Rust resolves `storage/` and other application paths against the directory the binary runs in. A tool that writes files, such as logs from the `daily` log channel, writes them under that directory. Set `APP_BASE_PATH` in the environment to choose a fixed directory, or build absolute paths yourself.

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
