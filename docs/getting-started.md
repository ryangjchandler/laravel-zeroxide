# Getting Started

## Requirements

You need Rust 1.99 or newer. Install it with [rustup](https://rustup.rs), or run `rustup update` if it's already installed.

## Creating your application

On GitHub, click **Use this template** on the Zeroxide repository to create your own repository, then clone it. You may also clone the Zeroxide repository directly and start a fresh history.

<!-- app:rename -->
## Naming your application

Your binary takes the package name in `Cargo.toml`. Rename the application once, right after you create it:

```shell
cargo run -- app:rename acme
```

`app:rename` changes the package name in `Cargo.toml` and `Cargo.lock`, sets `APP_NAME` in `.env.example` (and `.env`, if you've created one) to a title such as `Acme`, and changes the README's heading. Then it deletes its own file and its `mod` line in `src/console/mod.rs`, so it doesn't stay in your command list. Run `cargo run` again to build the binary under its new name, and commit the changes.

Leave out the name to be asked for one. Names may use letters, numbers, `-`, and `_`, and must start with a letter.

To rename by hand instead, change `name` under `[package]` in `Cargo.toml`. Keep the `[lib]` name `app`, because Laravel Rust and your tests import your code under that name, as in `use app::testing`.
<!-- /app:rename -->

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
| `src/main.rs` | The binary's entry point, which runs your application with `zeroxide::run!`. |
| `src/app.rs` | Your application's configuration, starting from `zeroxide::configure!()`: providers, services, and config overrides. |
| `src/console/` | Your commands, one per file. `mod.rs` declares them and holds your schedule. |
| `src/console/rename.rs` | The `app:rename` command, which deletes itself after it runs. |
| `src/testing.rs` | Builds your application for tests. |
| `tests/` | Your tests. |
| `.github/workflows/` | CI, and a release workflow that builds binaries when you push a tag. |
| `AGENTS.md`, `.agents/skills/` | Guidance for coding agents. |

The rest comes from the [`zeroxide` crate](https://github.com/ryangjchandler/laravel-zeroxide-framework), a Laravel Rust package that sets your application up as a console application. It lists your commands when the binary gets no command, prints your version for `--version`, and provides the [file cache store](configuration.md#the-file-cache-store). Updates to it arrive through Cargo, as [Updating](updating.md#updating-the-zeroxide-crate) describes.

The template includes an example `inspire` command and a schedule that runs it every hour. Delete them once you've written your own commands: remove `src/console/inspire.rs`, its `mod` line and schedule entry in `src/console/mod.rs`, and its test in `tests/console.rs`.
