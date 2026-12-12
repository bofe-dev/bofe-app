pub mod deep_link;
pub mod opener;

use wasm_bindgen_futures::JsFuture;

/// Saves `url` as `file_name` in the device's Downloads folder.
pub async fn download(url: &str, file_name: &str) -> anyhow::Result<()> {
    JsFuture::from(internal::download(url, file_name))
        .await
        .map_err(|err| anyhow::anyhow!("Could not download file: {err:?}"))?;

    Ok(())
}

mod internal {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(inline_js = r#"
    const inTauri = () => typeof window !== "undefined" && "__TAURI__" in window;

    export function download(url, fileName) {
        if (!inTauri()) {
            return Promise.resolve();
        }

        return window.__TAURI__.core.invoke("download", { url, fileName });
    }
    "#)]
    extern "C" {
        #[wasm_bindgen(js_name = download)]
        pub fn download(url: &str, file_name: &str) -> js_sys::Promise;
    }
}
