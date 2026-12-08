use std::ffi::OsString;
use std::process::ExitCode;

fn main() -> ExitCode {
    let options: Vec<OsString> = std::env::args_os()
        .skip(1)
        .take_while(|argument| argument.to_str().is_some_and(|argument| argument.starts_with('-')))
        .collect();

    // Laravel Rust's own `--version` prints the framework's version, so answer it first...
    if options.iter().any(|option| option == "-V" || option == "--version") {
        if !options.iter().any(|option| option == "-q" || option == "--quiet") {
            println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        }

        return ExitCode::SUCCESS;
    }

    app::configure().run()
}
