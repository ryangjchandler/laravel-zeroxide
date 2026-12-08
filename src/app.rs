use std::path::PathBuf;

use laravel::Application;
use laravel::config::cache::StoreConfig;
use laravel::foundation::ApplicationBuilder;

use crate::internal::FileStore;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_config(|config, _| {
            let path = config.app.storage_path("framework/cache");
            config
                .cache
                .add_store("file", StoreConfig::custom("file").settings(path));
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
