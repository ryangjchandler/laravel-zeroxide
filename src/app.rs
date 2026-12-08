use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    zeroxide::configure!()
}

pub fn create() -> Application {
    configure().create()
}
