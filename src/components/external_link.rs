use leptos::prelude::*;

#[cfg(feature = "tauri")]
#[component]
pub fn ExternalLink(href: &'static str, children: Children) -> impl IntoView {
    view! {
        <a
            class="link"
            href=href
            target="_blank"
            on:click=move |event| {
                event.prevent_default();
                leptos::task::spawn_local(async move {
                    let _ = crate::tauri_client::opener::open_url(href, Some("inAppBrowser")).await;
                });
            }
        >
            {children()}
        </a>
    }
}

#[cfg(not(feature = "tauri"))]
#[component]
pub fn ExternalLink(href: &'static str, children: Children) -> impl IntoView {
    view! {
        <a class="link" href=href target="_blank">
            {children()}
        </a>
    }
}
