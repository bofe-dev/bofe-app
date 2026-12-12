use std::marker::PhantomData;

use serde::de::DeserializeOwned;
use tauri::{AppHandle, Runtime, plugin::PluginApi};

use crate::{Error, Result};

pub fn init<R: Runtime, C: DeserializeOwned>(
    _app: &AppHandle<R>,
    _api: PluginApi<R, C>,
) -> Result<BofeAppTauriPlugin<R>> {
    Ok(BofeAppTauriPlugin(PhantomData))
}

/// Status bar control and downloads are only implemented on Android.
pub struct BofeAppTauriPlugin<R: Runtime>(PhantomData<fn() -> R>);

impl<R: Runtime> BofeAppTauriPlugin<R> {
    pub fn set_light_status_bar(&self, _light: bool) {}

    /// Saving to the public Downloads folder is only implemented on Android.
    pub async fn download(&self, _url: &str, _file_name: &str) -> Result<()> {
        Err(Error::UnsupportedPlatform)
    }
}
