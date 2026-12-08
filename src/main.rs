use std::process::ExitCode;

fn main() -> ExitCode {
    zeroxide::run!(app::configure())
}
