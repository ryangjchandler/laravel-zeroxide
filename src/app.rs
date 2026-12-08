use std::path::PathBuf;

use laravel::Application;
use laravel::config::cache::StoreConfig;
use laravel::foundation::ApplicationBuilder;

use crate::internal::{FileStore, user_cache_directory};

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_config(|config, env| {
            // A shipped binary runs from any directory, so it keeps its cache in the user's...
            let path = user_cache_directory().filter(|_| !cfg!(debug_assertions)).map_or_else(
                || config.app.storage_path("framework/cache"),
                |directory| directory.join(env!("CARGO_PKG_NAME")),
            );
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
