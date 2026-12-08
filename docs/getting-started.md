# Getting Started

## Requirements

You need Rust 1.99 or newer. Install it with [rustup](https://rustup.rs), or run `rustup update` if it's already installed.

## Creating your application

On GitHub, click **Use this template** on the Zeroxide repository to create your own repository, then clone it. You may also clone Zeroxide directly and start a fresh history.

## Naming your application

Your binary takes the package name in `Cargo.toml`, so rename the package first:

```toml
[package]
name = "acme"

# Keep `app` as the library name when renaming the package...
[lib]
name = "app"
```

Keep the `[lib]` name `app`. Laravel Rust and your tests import your code under that name, as in `use app::testing`.

Then set `APP_NAME` in `.env.example` to your application's name.

## Running commands

During development, run your application through Cargo, putting the command after `--`:

```shell
cargo run                 # list the available commands
cargo run -- inspire      # run a command
cargo run -- help inspire # show a command's help
```

The first build takes a minute or two while Cargo compiles the framework. Later builds only recompile your code.

Your application runs without a `.env` file. Copy `.env.example` to `.env` when you want to change settings locally. [Configuration](configuration.md) covers which settings apply.

## What's in the template

| Path | What it holds |
| --- | --- |
| `src/main.rs` | The binary's entry point, which runs your application. |
| `src/app.rs` | Your application's configuration: providers, services, and config overrides. |
| `src/console/` | Your commands, one per file. `mod.rs` declares them and holds your schedule. |
| `src/console/default.rs` | The command that runs when the binary gets no command. See [Commands](commands.md#running-without-a-command). |
| `src/testing.rs` | Builds your application for tests. |
| `tests/` | Your tests. |
| `.github/workflows/` | CI, and a release workflow that builds binaries when you push a tag. |
| `AGENTS.md`, `.agents/skills/` | Guidance for coding agents. |

The template includes an example `inspire` command and a schedule that runs it every hour. Delete them once you've written your own commands: remove `src/console/inspire.rs`, its `mod` line and schedule entry in `src/console/mod.rs`, and its test in `tests/console.rs`.
