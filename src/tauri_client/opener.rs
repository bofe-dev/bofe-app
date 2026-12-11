use wasm_bindgen_futures::JsFuture;

/// Opens `url` with `open_with` when given, or with the user's default handler otherwise.
#[allow(dead_code)]
pub async fn open_url(url: &str, open_with: Option<&str>) -> anyhow::Result<()> {
    JsFuture::from(internal::open_url(url, open_with))
        .await
        .map_err(|err| anyhow::anyhow!("Could not open URL: {err:?}"))?;

    Ok(())
}

mod internal {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(inline_js = r#"
    const inTauri = () => typeof window !== "undefined" && "__TAURI__" in window;

    export function openUrl(url, openWith) {
        if (!inTauri()) {
            return Promise.resolve();
        }

        return window.__TAURI__.opener.openUrl(url, openWith);
    }
    "#)]
    extern "C" {
        #[wasm_bindgen(js_name = openUrl)]
        pub fn open_url(url: &str, open_with: Option<&str>) -> js_sys::Promise;
    }
}
