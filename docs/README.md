# Zeroxide Documentation

Zeroxide is a starter template for console applications built with [Laravel Rust](https://laravel.com/rust). Your application compiles into one standalone binary with Laravel Rust's commands, prompts, scheduler, container, configuration, cache, queues, and HTTP client, and without a web server or frontend.

These pages cover what's specific to Zeroxide. For the framework itself, read the [Laravel Rust documentation](https://laravel.com/rust/docs). The same guides also ship inside the `laravel-rust` crate, matched to your installed version. Run `node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs` to print where they are.

- [Getting started](getting-started.md): create an application, rename it, and run your first command.
- [Commands](commands.md): write commands and see how the binary picks one.
- [Configuration](configuration.md): `.env`, config sections, and optional framework features.
- [Scheduling](scheduling.md): run commands on a schedule.
- [Testing](testing.md): test commands and their prompts.
- [Distribution](distribution.md): build release binaries and publish them.
- [Updating](updating.md): pull in later template changes and upgrade Laravel Rust.
