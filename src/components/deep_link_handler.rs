use leptos::prelude::*;

#[cfg(any(feature = "tauri", test))]
use url::Url;

#[cfg(feature = "tauri")]
use leptos::task::spawn_local;
#[cfg(feature = "tauri")]
use leptos_router::{NavigateOptions, hooks::use_navigate};

#[cfg(feature = "tauri")]
use crate::tauri_client;

/// Opens the path carried by a deep link in the app router.
///
/// The Tauri host delivers deep links as full URLs (for example `https://bofe.app/u/<username>`),
/// while app routes are path based, so only the path and query are forwarded to the router.
#[cfg(feature = "tauri")]
#[component]
pub fn DeepLinkHandler() -> impl IntoView {
    let navigate = use_navigate();

    Effect::new(move |_| {
        let navigate = navigate.clone();

        spawn_local(async move {
            if let Ok(urls) = tauri_client::deep_link::get_current().await
                && let Some(url) = urls.first()
            {
                navigate_from_deep_link(&navigate, url);
            }

            let _ = tauri_client::deep_link::on_open_url({
                let navigate = navigate.clone();
                move |urls| {
                    if let Some(url) = urls.first() {
                        navigate_from_deep_link(&navigate, url);
                    }
                }
            })
            .await;
        });
    });
}

/// Placeholder for builds without the `tauri` feature, where the browser or platform handles links.
#[cfg(not(feature = "tauri"))]
#[component]
pub fn DeepLinkHandler() -> impl IntoView {}

/// Host configured under `plugins.deep-link.mobile` in `tauri.conf.json`.
#[cfg(any(feature = "tauri", test))]
const DEEP_LINK_HOST: &str = "bofe.app";

#[cfg(any(feature = "tauri", test))]
fn path_from_deep_link(url: &str) -> Option<String> {
    let url = Url::parse(url).ok()?;

    if url.host_str() != Some(DEEP_LINK_HOST) {
        return None;
    }

    let mut path = url.path().to_owned();

    if let Some(query) = url.query() {
        path.push('?');
        path.push_str(query);
    }

    Some(path)
}

#[cfg(feature = "tauri")]
fn navigate_from_deep_link(navigate: &impl Fn(&str, NavigateOptions), url: &str) {
    if let Some(path) = path_from_deep_link(url) {
        navigate(&path, Default::default());
    }
}

#[cfg(test)]
mod tests {
    use super::path_from_deep_link;

    #[test]
    fn path_from_deep_link_returns_path_for_file_url() {
        assert_eq!(
            path_from_deep_link("https://bofe.app/f/7a3f0c1e-3b9d-4b0a-9f2e-5c1d9a8b7c6d"),
            Some("/f/7a3f0c1e-3b9d-4b0a-9f2e-5c1d9a8b7c6d".to_owned()),
        );
    }

    #[test]
    fn path_from_deep_link_preserves_query_string() {
        assert_eq!(
            path_from_deep_link("https://bofe.app/u/javier/f/7a3f0c1e-3b9d-4b0a-9f2e-5c1d9a8b7c6d?app_token=abc",),
            Some("/u/javier/f/7a3f0c1e-3b9d-4b0a-9f2e-5c1d9a8b7c6d?app_token=abc".to_owned()),
        );
    }

    #[test]
    fn path_from_deep_link_rejects_other_hosts() {
        assert_eq!(path_from_deep_link("https://example.com/f/7a3f0c1e"), None);
    }

    #[test]
    fn path_from_deep_link_returns_root_path() {
        assert_eq!(path_from_deep_link("https://bofe.app"), Some("/".to_owned()));
    }

    #[test]
    fn path_from_deep_link_rejects_invalid_urls() {
        assert_eq!(path_from_deep_link("not a url"), None);
    }
}
