use js_sys::Array;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::Closure;
use wasm_bindgen_futures::JsFuture;

/// Deep links waiting for the app at startup, empty when there are none.
pub async fn get_current() -> anyhow::Result<Vec<String>> {
    let js_value = JsFuture::from(internal::get_current())
        .await
        .map_err(|err| anyhow::anyhow!("Could not get current deep link: {err:?}"))?;

    if js_value.is_null_or_undefined() {
        return Ok(Vec::new());
    }

    js_value
        .dyn_into::<Array>()
        .map_err(|err| anyhow::anyhow!("Could not cast to Array: {err:?}"))?
        .iter()
        .map(|value| value.as_string().ok_or_else(|| anyhow::anyhow!("Could not get URLs")))
        .collect()
}

/// Registers `handler_fn` for deep links opened while the app is running.
pub async fn on_open_url<F>(handler_fn: F) -> anyhow::Result<()>
where
    F: Fn(Vec<String>) + 'static,
{
    let callback = Closure::<dyn FnMut(Vec<String>)>::new(handler_fn);

    JsFuture::from(internal::on_open_url(callback.as_ref().unchecked_ref()))
        .await
        .map_err(|err| anyhow::anyhow!("Could not listen for deep links: {err:?}"))?;

    callback.forget();

    Ok(())
}

mod internal {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(inline_js = r#"
    const inTauri = () => typeof window !== "undefined" && "__TAURI__" in window;

    export function getCurrent() {
        if (!inTauri()) {
            return Promise.resolve(null);
        }

        return window.__TAURI__.deepLink.getCurrent();
    }

    export function onOpenUrl(callback) {
        if (!inTauri()) {
            return Promise.resolve();
        }

        return window.__TAURI__.deepLink.onOpenUrl(callback);
    }
    "#)]
    extern "C" {
        #[wasm_bindgen(js_name = getCurrent)]
        pub fn get_current() -> js_sys::Promise;

        #[wasm_bindgen(js_name = onOpenUrl)]
        pub fn on_open_url(callback: &js_sys::Function) -> js_sys::Promise;
    }
}
