use std::io::IsTerminal;

use laravel::console::{Console, command, commands};

/// List the available commands.
///
/// Laravel runs `serve` when the binary gets no command. This app has no HTTP server, so it takes
/// over that name and lists its commands instead, as `list` does.
#[command("serve", hide = true)]
async fn list_commands(console: &mut Console) {
    let help = commands().render_help();

    if shows_colors() {
        console.line(help.ansi().to_string().trim_end());
    } else {
        console.line(help.to_string().trim_end());
    }
}

/// Whether stdout shows colors, by the rules `list` follows...
fn shows_colors() -> bool {
    std::io::stdout().is_terminal()
        && std::env::var_os("NO_COLOR").is_none_or(|value| value.is_empty())
        && std::env::var_os("TERM").is_none_or(|term| term != "dumb")
}
