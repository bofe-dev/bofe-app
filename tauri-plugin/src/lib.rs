use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Runtime};

mod error;

#[cfg(not(target_os = "android"))]
mod desktop;
#[cfg(target_os = "android")]
mod mobile;

pub use error::{Error, Result};

#[cfg(not(target_os = "android"))]
pub use desktop::BofeAppTauriPlugin;
#[cfg(target_os = "android")]
pub use mobile::BofeAppTauriPlugin;

/// Extensions to [`tauri::App`], [`tauri::AppHandle`] and [`tauri::Window`] to access the status bar APIs.
pub trait BofeAppTauriPluginExt<R: Runtime> {
    fn bofe_app_tauri_plugin(&self) -> &BofeAppTauriPlugin<R>;
}

impl<R: Runtime, T: Manager<R>> BofeAppTauriPluginExt<R> for T {
    fn bofe_app_tauri_plugin(&self) -> &BofeAppTauriPlugin<R> {
        self.state::<BofeAppTauriPlugin<R>>().inner()
    }
}

/// Initializes the plugin.
pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("bofe-app-tauri-plugin")
        .setup(|app, api| {
            #[cfg(target_os = "android")]
            let tauri_plugin = mobile::init(app, api)?;
            #[cfg(not(target_os = "android"))]
            let tauri_plugin = desktop::init(app, api)?;
            app.manage(tauri_plugin);
            Ok(())
        })
        .build()
}
