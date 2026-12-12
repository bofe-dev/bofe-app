use cynic::{GraphQlResponse, QueryBuilder};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_use_clipboard::{UseClipboardReturn, use_clipboard};
use web_sys::MouseEvent;

use crate::graphql::fragments::{FileNodePreviewFragment, UserFileNodeUrlFragment, UserFragment};
use crate::graphql::queries::{FileNodeUrlQuery, UserByUsernameFileNodeUrlQuery};
use crate::graphql::variables::{FileNodeVariables, UserByUsernameFileNodeVariables};
use crate::graphql::{IdExt, send_graphql_request};
use crate::hooks::{use_file_manager_context, use_toast_context};
use crate::icons::lucide;
use crate::utils::{APP_BASE_URL, UrlExt};

#[cfg(feature = "tauri")]
use crate::tauri_client;

#[component]
pub fn FileNodeMenuItems(#[prop(into)] file_node: FileNodePreviewFragment) -> impl IntoView {
    let file_manager_context = use_file_manager_context();

    view! {
        <li>
            <DownloadButton on_click={
                let file_node_id = file_node.id.into_uuid();
                move |_| {
                    let query = FileNodeUrlQuery::build(FileNodeVariables {
                        id: file_node_id,
                    });
                    spawn_local(async move {
                        let result = send_graphql_request(query).await;
                        if let Ok(
                            GraphQlResponse { data: Some(FileNodeUrlQuery { file_node: Some(file_node), .. }), .. },
                        ) = result && let Some(mut file_node_url) = file_node.url
                        {
                            file_node_url.set_query(Some("download=true"));
                            #[cfg(feature = "tauri")]
                            let _ = tauri_client::download(file_node_url.with_app_token().as_str(), &file_node.name)
                                .await;
                            #[cfg(not(feature = "tauri"))]
                            let _ = window().location().set_href(file_node_url.with_app_token().as_str());
                        }
                    });
                }
            } />
        </li>

        <li>
            <button
                role="button"
                on:click={
                    let file_node = file_node.clone();
                    move |event| {
                        event.prevent_default();
                        file_manager_context.editing_file_node.set(Some(file_node.clone()));
                    }
                }
            >
                <lucide::SquarePen />

                "Edit"
            </button>
        </li>

        <li>
            <button
                role="button"
                on:click={
                    let file_node = file_node.clone();
                    move |event| {
                        event.prevent_default();
                        file_manager_context.moving_file_node.set(Some(file_node.clone()));
                    }
                }
            >
                <lucide::FolderOutput />

                "Move"
            </button>
        </li>

        <li>
            <button
                role="button"
                on:click=move |event| {
                    event.prevent_default();
                    file_manager_context.trashing_file_node.set(Some(file_node.clone()));
                }
            >
                <lucide::Trash />

                "Move to trash"
            </button>
        </li>
    }
}

#[component]
pub fn UserFileNodeMenuItems(
    #[prop(into)] user: UserFragment,
    #[prop(into)] file_node: FileNodePreviewFragment,
) -> impl IntoView {
    let UseClipboardReturn {
        is_supported,
        text: _,
        copied,
        copy,
    } = use_clipboard();
    let toast_context = use_toast_context();

    let file_node_url = APP_BASE_URL
        .join(&format!("u/{}/f/{}", user.username, file_node.id.inner()))
        .expect("Could not get file node URL");

    Effect::new(move |_| {
        if copied.get() {
            toast_context.info("Link copied to clipboard");
        }
    });

    view! {
        <Show when=move || file_node.is_file>
            <li>
                <DownloadButton on_click={
                    let username = user.username.clone();
                    let file_node_id = file_node.id.into_uuid();
                    move |_| {
                        let query = UserByUsernameFileNodeUrlQuery::build(UserByUsernameFileNodeVariables {
                            username: username.clone(),
                            id: file_node_id,
                        });
                        spawn_local(async move {
                            let result = send_graphql_request(query).await;
                            if let Ok(
                                GraphQlResponse {
                                    data: Some(
                                        UserByUsernameFileNodeUrlQuery {
                                            user_by_username: UserFileNodeUrlFragment { file_node, .. },
                                            ..
                                        },
                                    ),
                                    ..
                                },
                            ) = result && let Some(mut file_node_url) = file_node.url
                            {
                                file_node_url.set_query(Some("download=true"));
                                #[cfg(feature = "tauri")]
                                let _ = tauri_client::download(file_node_url.with_app_token().as_str(), &file_node.name)
                                    .await;
                                #[cfg(not(feature = "tauri"))]
                                let _ = window().location().set_href(file_node_url.with_app_token().as_str());
                            }
                        });
                    }
                } />
            </li>
        </Show>

        <Show when=move || is_supported.get()>
            <li>
                <button
                    role="button"
                    on:click={
                        let copy = copy.clone();
                        let file_node_url = file_node_url.to_string();
                        move |_| {
                            copy(&file_node_url);
                        }
                    }
                >
                    <lucide::CopySlash />

                    "Copy link"
                </button>
            </li>
        </Show>
    }
}

#[component]
fn DownloadButton(#[prop(into)] on_click: Callback<MouseEvent>) -> impl IntoView {
    view! {
        <button
            role="button"
            on:click=move |event| {
                event.prevent_default();
                on_click.run(event);
            }
        >
            <lucide::Download />

            "Download"
        </button>
    }
}
