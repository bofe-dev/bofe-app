use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use leptos::either::EitherOf3;
use leptos::prelude::*;
use reqwest::header::CONTENT_TYPE;
use url::Url;

use crate::graphql::fragments::{FileNodeFragment, FileNodePreviewFragment};
use crate::hooks::use_local_resource_with_loader;
use crate::icons::lucide;
use crate::utils::{OrRequestError, RequestResult, get_request_builder};

#[component]
pub fn FileNodeImageViewer(
    #[prop(optional)] class: &'static str,
    #[prop(into)] file_node: FileNodeFragment,
) -> impl IntoView {
    view! { <ImageViewer class=class url=file_node.url /> }
}

#[component]
pub fn FileNodeThumbnailViewer(
    #[prop(optional)] class: &'static str,
    #[prop(into)] file_node: FileNodePreviewFragment,
) -> impl IntoView {
    view! { <ImageViewer class=class url=file_node.thumbnail_url /> }
}

#[component]
pub fn ImageViewer(#[prop(optional)] class: &'static str, url: Option<Url>) -> impl IntoView {
    let data_url: LocalResource<RequestResult<String>> = use_local_resource_with_loader(move || {
        let url = url.clone();

        async move {
            let request = get_request_builder(url.or_request_error()?, None);
            let response = request.send().await?;
            let content_type = response
                .headers()
                .get(CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .or_request_error()?
                .to_owned();
            let bytes = response.bytes().await?;
            let data_base64 = STANDARD.encode(bytes);

            Ok(format!("data:{content_type};base64,{data_base64}"))
        }
    });

    view! {
        <Transition>
            {move || match data_url.get() {
                Some(Ok(data_url)) => EitherOf3::A(view! { <img class=class src=data_url /> }),
                Some(Err(_)) => EitherOf3::B(view! { <lucide::CircleX /> }),
                _ => EitherOf3::C(view! { <div class="loading loading-spinner block m-auto" /> }),
            }}
        </Transition>
    }
}
