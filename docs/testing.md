# Testing

Run your tests with Cargo:

```shell
cargo test
cargo test greet   # only tests whose names contain "greet"
```

## Testing a command

Each test in `tests/` gets a fresh application. Run a command by name with `app.command`, then assert on its exit code and output:

```rust
use laravel::testing::prelude::*;

#[laravel::test]
async fn greet_shouts_when_asked(app: Application) {
    app.command("greet Taylor --shout")
        .await
        .assert_successful()
        .assert_output_contains("HELLO, TAYLOR!");
}
```

`assert_output_contains` checks stdout, where `line` and `table` write. `assert_error_output_contains` checks stderr, where status messages such as `info` and `success` go. `app.command` splits its string with shell-style quoting. Use `app.command_args(["greet", "Taylor"])` to pass exact arguments.

## Testing prompts

Script the answers to a command's prompts, in the order it asks them:

```rust
#[laravel::test]
async fn it_creates_a_user(app: Application) {
    app.command("users:create")
        .expects_question("What is the user's name?", "Taylor")
        .expects_confirmation("Create the user?", true)
        .await
        .assert_successful();
}
```

Once you script one answer, you must script every prompt the command asks.

## Test settings

`src/testing.rs` builds the application for tests. It reads `.env.testing`, or `.env` if that doesn't exist, then applies the overrides listed in the file. Add an override there to change a setting for every test.

Commands run their real side effects in tests, so point anything that writes files or calls other services at a temporary directory or a fake. The [testing guide](https://laravel.com/rust/docs/testing#testing-console-commands) covers fakes, time travel, and signals.
