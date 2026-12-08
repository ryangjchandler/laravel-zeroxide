use std::path::PathBuf;

use laravel::Application;
use laravel::config::cache::StoreConfig;
use laravel::foundation::ApplicationBuilder;

use crate::internal::FileStore;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_config(|config, env| {
            let path = config.app.storage_path("framework/cache");
            config
                .cache
                .add_store("file", StoreConfig::custom("file").settings(path));

            // Laravel Rust falls back to `memory`, which forgets everything when the command exits...
            if env.get::<String>("CACHE_STORE").is_none() {
                config.cache.default = "file".into();
            }
        })
        .with_services(|app| {
            app.cache().extend("file", async |_, definition| {
                Ok(FileStore::new(definition.settings::<PathBuf>()?.clone()))
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
