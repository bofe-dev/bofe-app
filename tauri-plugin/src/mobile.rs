use serde::Serialize;
use serde::de::DeserializeOwned;
use tauri::plugin::{PluginApi, PluginHandle};
use tauri::{AppHandle, Runtime};

use crate::Result;

pub fn init<R: Runtime, C: DeserializeOwned>(
    _app: &AppHandle<R>,
    api: PluginApi<R, C>,
) -> Result<BofeAppTauriPlugin<R>> {
    let handle = api.register_android_plugin("app.bofe.tauri_plugin", "BofeAppTauriPlugin")?;
    Ok(BofeAppTauriPlugin(handle))
}

/// Access to the status bar APIs.
pub struct BofeAppTauriPlugin<R: Runtime>(PluginHandle<R>);

impl<R: Runtime> BofeAppTauriPlugin<R> {
    /// Sets whether the status bar draws light (white) icons.
    ///
    /// Android's `isAppearanceLightStatusBars` is the inverse: light icons require it to be `false`.
    pub fn set_light_status_bar(&self, light: bool) {
        let _ = self
            .0
            .run_mobile_plugin::<()>("setLightStatusBar", SetLightStatusBarArgs { light });
    }

    /// Asks Android's download manager to save `url` into the public Downloads folder as `file_name`.
    pub async fn download(&self, url: &str, file_name: &str) -> Result<()> {
        self.0
            .run_mobile_plugin_async::<()>("download", DownloadArgs { url, file_name })
            .await?;

        Ok(())
    }
}

#[derive(Debug, Serialize)]
struct SetLightStatusBarArgs {
    light: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DownloadArgs<'a> {
    url: &'a str,
    file_name: &'a str,
}
