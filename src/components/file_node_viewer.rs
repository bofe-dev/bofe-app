use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use leptos::either::{EitherOf3, EitherOf6};
use leptos::prelude::*;
use reqwest::header::CONTENT_TYPE;
use serde::{Deserialize, Serialize};
use url::Url;

use crate::constants::APPLETS_INDEX_URL;
use crate::graphql::enums::{BlobFileType, BlobKind};
use crate::graphql::fragments::{FileNodeFragment, FileNodePreviewFragment};
use crate::hooks::use_local_resource_with_loader;
use crate::icons::lucide;
use crate::utils::{OrRequestError, RequestResult, UrlExt, api_get_request_builder, get_request_builder};

#[derive(Default, Deserialize, Serialize)]
struct Applet {
    name: String,
    path: String,
    supported_files: Vec<AppletSupportedFile>,
}

#[derive(Deserialize)]
struct AppletsIndex {
    #[allow(dead_code)]
    version: String,
    list: Vec<Applet>,
}

#[derive(Deserialize, Serialize)]
struct AppletSupportedFile {
    r#type: String,
    #[serde(default)]
    extensions: Vec<String>,
    #[serde(default)]
    can_write: bool,
}

impl Applet {
    fn supports_file(&self, file_type: BlobFileType, extension: &str) -> bool {
        self.supported_files.iter().any(|supported_file| {
            supported_file.r#type.eq_ignore_ascii_case(&file_type.to_string())
                && (supported_file.extensions.is_empty()
                    || supported_file
                        .extensions
                        .iter()
                        .any(|supported_extension| supported_extension.eq_ignore_ascii_case(extension)))
        })
    }

    fn url(&self, file_url: &Url) -> Url {
        let mut applet_url = APPLETS_INDEX_URL.as_ref().unwrap().clone();

        applet_url.set_path(&self.path);
        applet_url.query_pairs_mut().append_pair("file_url", file_url.as_ref());

        applet_url
    }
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

    view! {
        {move || match data_url.get() {
            Some(Ok(data_url)) => EitherOf3::A(view! { <img class=class src=data_url /> }),
            Some(Err(_)) => EitherOf3::B(view! { <lucide::CircleX /> }),
            _ => EitherOf3::C(view! { <div class="loading loading-spinner block m-auto" /> }),
        }}
    }
}

#[component]
pub fn FileNodeViewer<F, FV>(#[prop(into)] file_node: FileNodeFragment, folder_viewer_fn: F) -> impl IntoView
where
    F: Fn(FileNodeFragment) -> FV + Send + Sync + 'static,
    FV: IntoView + 'static,
{
    let applets_list_resource: LocalResource<RequestResult<Vec<Applet>>> = use_local_resource_with_loader(|| async {
        let Some(applets_index_url) = APPLETS_INDEX_URL.as_ref() else {
            return Ok(vec![]);
        };

        let applets_index = get_request_builder(applets_index_url.clone())
            .send()
            .await?
            .json::<AppletsIndex>()
            .await?;

        Ok(applets_index.list)
    });

    view! {
        {match file_node.blob_kind {
            Some(BlobKind::Audio) => {
                EitherOf6::C(
                    view! {
                        <audio
                            class="file-viewer-media"
                            src=file_node.url.unwrap().with_app_token().to_string()
                            controls=true
                        />
                    },
                )
            }
            Some(BlobKind::Image) => {
                EitherOf6::B(view! { <ImageViewer class="file-viewer-media" url=Some(file_node.url.unwrap()) /> })
            }
            Some(BlobKind::Text) => {
                EitherOf6::A(
                    view! {
                        <embed
                            class="file-viewer-embed"
                            src=file_node.url.unwrap().with_app_token().to_string()
                            type=BlobFileType::TextPlain.to_string()
                        />
                    },
                )
            }
            Some(BlobKind::Video) => {
                EitherOf6::D(
                    view! {
                        <video
                            class="file-viewer-media"
                            src=file_node.url.unwrap().with_app_token().to_string()
                            controls=true
                        />
                    },
                )
            }
            Some(_) => {
                let file_type = file_node.blob_file_type.unwrap();
                let extension = file_node.extension.clone().unwrap_or_default();
                let file_url = file_node.url.as_ref().map(|url| url.clone().with_app_token());
                EitherOf6::E(
                    view! {
                        {move || {
                            let resource = applets_list_resource.read();
                            let Some(result) = resource.as_ref() else {
                                return EitherOf3::A(view! { <div class="loading loading-spinner block m-auto" /> });
                            };
                            let applet_url = result
                                .as_ref()
                                .ok()
                                .and_then(|applets| {
                                    let file_url = file_url.as_ref()?;
                                    Some(
                                        applets
                                            .iter()
                                            .find(|applet| applet.supports_file(file_type, &extension))?
                                            .url(file_url),
                                    )
                                });
                            match applet_url {
                                Some(applet_url) => {
                                    EitherOf3::B(

                                        view! { <iframe class="file-viewer-applet" src=applet_url.to_string() /> },
                                    )
                                }
                                None => {
                                    EitherOf3::C(
                                        view! {
                                            <div class="text-center my-6">"No applet found for this file type."</div>
                                        },
                                    )
                                }
                            }
                        }}
                    },
                )
            }
            None => EitherOf6::F(folder_viewer_fn(file_node)),
        }}

    }
}
