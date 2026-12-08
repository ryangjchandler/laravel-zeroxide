use laravel::testing::prelude::*;

#[laravel::test]
async fn running_without_a_command_lists_the_commands(app: Application) {
    app.command_args(Vec::<&str>::new())
        .await
        .assert_successful()
        .assert_output_contains("inspire")
        .assert_output_missing("serve");
}

#[laravel::test]
async fn inspire_prints_a_quote(app: Application) {
    app.command("inspire")
        .await
        .assert_successful()
        .assert_output_contains(" - ");
}
