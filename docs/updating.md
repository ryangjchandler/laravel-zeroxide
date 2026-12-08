# Updating

Your application can fall behind in three ways: the `zeroxide` crate releases a fix or feature, the Zeroxide template changes, or Laravel Rust releases a new version.

## Updating the `zeroxide` crate

Most of Zeroxide's behavior lives in the `zeroxide` crate, so updating it is a Cargo command:

```shell
cargo update -p zeroxide
```

Each `zeroxide` release works with one minor version of Laravel Rust, listed in [its README](https://github.com/ryangjchandler/laravel-zeroxide-framework#versions). When you upgrade Laravel Rust to a new minor version, update `zeroxide` with it.

## Pulling in template changes

The template's own files, such as the CI workflows, agent skills, and example code, change less often. To pull those in, ask your coding agent to update your application to the latest Zeroxide template. The `updating-zeroxide` skill:


1. Fetches the template's history from GitHub.
2. Finds the template commit your application was created from.
3. Applies only the template's changes since then, with a three-way merge, so your own changes stay.
4. Records the template commit it reached in `Cargo.toml`, so the next update starts from there:

```toml
[package.metadata.zeroxide]
template-commit = "..."
```

The first time, your application has no recorded commit, so the skill estimates one from the date of your repository's first commit and asks you to confirm it. The skill leaves your `README.md` alone, and skips template changes to files you've deleted, such as the example `inspire` command. Review the result before you commit it.

## Upgrading Laravel Rust

Patch releases within the same minor version, such as 0.3.0 to 0.3.1, need only:

```shell
cargo update -p laravel-rust
```

Moving to a new minor version, such as 0.3 to 0.4, means changing the version in `Cargo.toml` and applying the changes listed in the framework's upgrade guide. Ask your agent to upgrade Laravel Rust and the `upgrading-laravel-rust` skill does both, updates `zeroxide` to a matching release, then runs your tests. The guide also ships in the crate, at `docs/upgrade.md` in the directory the docs-path script prints.
