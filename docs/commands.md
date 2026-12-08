# Commands

## Writing a command

Add a file under `src/console/`, declare it in `src/console/mod.rs`, and annotate an async function with `#[command]`:

```rust
// src/console/greet.rs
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

```rust
// src/console/mod.rs
mod greet;
```

```shell
cargo run -- greet Taylor --shout
```

Laravel finds every `#[command]` function in a declared module, so you don't register it anywhere else. If you forget the `mod` line, Rust skips the file without a warning and the command doesn't exist.

The function's doc comment becomes its description in the command list, and each parameter's doc comment documents that argument. Parameters become arguments and options through [clap](https://docs.rs/clap/latest/clap/_derive/). A command may also take `&mut Console`, services through `Inject<T>`, and config sections through `Section<T>`.

The [console guide](https://laravel.com/rust/docs/console) covers arguments, exit codes, styled output, tables, prompts, progress bars, spinners, and signal handling.

## Naming commands

Group related commands under a namespace with a colon, such as `users:import` and `users:prune`. The command list groups them under the namespace's heading.

## Output

Write results to stdout with `line`, `table`, and `markup`, and status messages to stderr with `info`, `success`, `warn`, and `error`. People can then pipe your command's results into other programs without the status messages getting in the way:

```shell
acme users:export > users.csv
```

Laravel Rust leaves out colors when output is redirected, when `NO_COLOR` is set, or when `TERM=dumb`.

## Running without a command

A Laravel Rust binary normally starts its web server when it gets no command. Zeroxide replaces that in `src/console/default.rs`, which registers a hidden `serve` command that prints the command list instead. Keep that file. Without it, running your binary with no arguments starts Laravel Rust's HTTP server.

To run something else by default, such as an interactive menu, change the body of `list_commands` in that file.

## Framework commands

Your command list includes the framework's own commands, such as `cache:clear`, `queue:work`, and the `schedule:*` commands. To replace one, register a command with the same name. A [command struct](https://laravel.com/rust/docs/console#command-structs) registered with `commands.add` in `src/app.rs` replaces a framework command of the same name.

## Version

`--version` (`-V`) prints your package's name and version from `Cargo.toml`, such as `acme 1.2.0`. Laravel Rust's own `--version` prints the framework's version, so `src/main.rs` answers the flag before the framework runs. The command list's heading still shows the Laravel Rust version, because the framework sets it.
