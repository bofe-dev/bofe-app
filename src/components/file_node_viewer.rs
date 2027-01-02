use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use leptos::either::{EitherOf3, EitherOf5};
use leptos::prelude::*;
use reqwest::header::CONTENT_TYPE;
use url::Url;

use bofe_components::icons;

use crate::graphql::enums::BlobKind;
use crate::graphql::fragments::{FileNodeFragment, FileNodeIdFragment, FileNodePreviewFragment};
use crate::hooks::use_local_resource_with_loader;
use crate::utils::{OrRequestError, RequestResult, UrlExt, api_get_request_builder};

use super::AppletViewer;

#[component]
pub fn FileNodeThumbnailViewer(
    #[prop(optional)] class: &'static str,
    file_node: FileNodePreviewFragment,
) -> impl IntoView {
    view! { <ImageViewer class=class url=file_node.thumbnail_url /> }
}

#[component]
pub fn ImageViewer(#[prop(optional)] class: &'static str, url: Option<Url>) -> impl IntoView {
    let data_url_resource: LocalResource<RequestResult<String>> = use_local_resource_with_loader(move || {
        let url = url.clone();

        async move {
            let request = api_get_request_builder(url.or_request_error()?);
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

    move || match data_url_resource.get() {
        Some(Ok(data_url)) => EitherOf3::A(view! { <img class=class loading="lazy" src=data_url /> }),
        Some(Err(_)) => EitherOf3::B(view! { <icons::CircleX /> }),
        _ => EitherOf3::C(view! { <div class="loading loading-spinner block m-auto" /> }),
    }
}

#[component]
pub fn FileNodeViewer<F, FV>(
    #[prop(into)] file_node: FileNodeFragment,
    #[prop(default = true)] read_only: bool,
    #[prop(into, optional)] on_saved: Option<Callback<()>>,
    #[prop(into, optional)] on_saved_as: Option<Callback<FileNodeIdFragment>>,
    folder_viewer_fn: F,
) -> impl IntoView
where
    F: Fn(FileNodeFragment) -> FV + Send + Sync + 'static,
    FV: IntoView + 'static,
{
    match file_node.blob_kind {
        Some(BlobKind::Audio) => EitherOf5::A(
            view! { <audio class="file-viewer-media" src=file_node.url.unwrap().with_app_token().to_string() controls=true /> },
        ),
        Some(BlobKind::Image) => {
            EitherOf5::B(view! { <ImageViewer class="file-viewer-media" url=Some(file_node.url.unwrap()) /> })
        }
        Some(BlobKind::Video) => EitherOf5::C(
            view! { <video class="file-viewer-media" src=file_node.url.unwrap().with_app_token().to_string() controls=true /> },
        ),
        Some(_) => EitherOf5::D(view! {
            <AppletViewer
                file_node=file_node
                read_only=read_only
                on_saved=move |_| {
                    if let Some(on_saved) = on_saved {
                        on_saved.run(());
                    }
                }
                on_saved_as=move |file_node| {
                    if let Some(on_saved_as) = on_saved_as {
                        on_saved_as.run(file_node);
                    }
                }
            />
        }),
        None => EitherOf5::E(folder_viewer_fn(file_node)),
    }
}
