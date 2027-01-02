use cynic::{GraphQlResponse, MutationBuilder, QueryBuilder};
use leptos::either::Either;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_use_clipboard::{UseClipboardReturn, use_clipboard};
use url::Url;
use web_sys::MouseEvent;

use bofe_components::icons;

use crate::constants::APP_BASE_URL;
use crate::graphql::fragments::{FileNodePreviewFragment, UserFileNodeUrlFragment, UserFragment};
use crate::graphql::mutations::{CreateFavoriteMutation, DeleteFavoriteMutation};
use crate::graphql::queries::{FileNodeUrlQuery, UserByUsernameFileNodeUrlQuery};
use crate::graphql::variables::{
    CreateFavoriteMutationVariables, DeleteFavoriteMutationVariables, FileNodeVariables,
    UserByUsernameFileNodeVariables,
};
use crate::graphql::{IdExt, send_graphql_request};
use crate::hooks::{use_file_manager_context, use_graphql_action, use_toast_context};
use crate::icons::lucide;
use crate::utils::UrlExt;

#[cfg(feature = "tauri")]
use crate::tauri_client;

#[cfg(feature = "tauri")]
async fn download_file_node(mut file_node_url: Url, file_name: &str) {
    file_node_url.set_query(Some("download=true"));

    let _ = tauri_client::download(file_node_url.with_app_token().as_str(), file_name).await;
}

#[cfg(not(feature = "tauri"))]
async fn download_file_node(mut file_node_url: Url, _file_name: &str) {
    file_node_url.set_query(Some("download=true"));

    let _ = window().location().set_href(file_node_url.with_app_token().as_str());
}

#[component]
pub fn FileNodeMenuItems(#[prop(into)] file_node: FileNodePreviewFragment) -> impl IntoView {
    let file_manager_context = use_file_manager_context();
    let file_node_id = file_node.id.into_uuid();

    view! {
        <Show when=move || file_node.is_file>
            <li>
                <DownloadButton on_click=move |_| {
                    let query = FileNodeUrlQuery::build(FileNodeVariables {
                        id: file_node_id,
                    });
                    spawn_local(async move {
                        let result = send_graphql_request(query).await;
                        if let Ok(
                            GraphQlResponse { data: Some(FileNodeUrlQuery { file_node: Some(file_node), .. }), .. },
                        ) = result && let Some(file_node_url) = file_node.url
                        {
                            download_file_node(file_node_url, &file_node.name).await;
                        }
                    });
                } />
            </li>
        </Show>

        <li>
            <FavoriteButton
                file_node=file_node.clone()
                on_update={
                    let file_node = file_node.clone();
                    move |_| {
                        file_manager_context.set_updated_file_node(file_node.clone().into());
                    }
                }
            />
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
    #[prop(into)] on_update: Callback<()>,
) -> impl IntoView {
    let UseClipboardReturn {
        is_supported,
        text: _,
        copied,
        copy,
    } = use_clipboard();
    let toast_context = use_toast_context();
    let file_node_id = file_node.id.into_uuid();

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
                            ) = result && let Some(file_node_url) = file_node.url
                            {
                                download_file_node(file_node_url, &file_node.name).await;
                            }
                        });
                    }
                } />
            </li>
        </Show>

        <li>
            <FavoriteButton file_node=file_node.clone() on_update=on_update />
        </li>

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
            <icons::Download />

            "Download"
        </button>
    }
}

#[component]
fn FavoriteButton(file_node: FileNodePreviewFragment, #[prop(into)] on_update: Callback<()>) -> impl IntoView {
    let toast_context = use_toast_context();
    let create_favorite_action = use_graphql_action(CreateFavoriteMutation::build);
    let create_favorite_action_value = create_favorite_action.value();
    let delete_favorite_action = use_graphql_action(DeleteFavoriteMutation::build);
    let delete_favorite_action_value = delete_favorite_action.value();

    Effect::watch(
        move || create_favorite_action_value.get(),
        move |action_value, _, _| {
            if let Some(result) = action_value {
                match result {
                    Ok(GraphQlResponse { data: Some(_), .. }) => {
                        on_update.run(());
                        toast_context.success("Added to favorites");
                    }
                    Ok(GraphQlResponse {
                        errors: Some(error), ..
                    }) => {
                        toast_context.error(
                            error
                                .first()
                                .map_or_else(|| "Failed to add to favorites".to_owned(), |e| e.message.clone()),
                        );
                    }
                    Ok(_) => {}
                    Err(error) => toast_context.error(error.to_string()),
                }
            }
        },
        false,
    );

    Effect::watch(
        move || delete_favorite_action_value.get(),
        move |action_value, _, _| {
            if let Some(result) = action_value {
                match result {
                    Ok(GraphQlResponse { data: Some(_), .. }) => {
                        on_update.run(());
                        toast_context.success("Removed from favorites");
                    }
                    Ok(GraphQlResponse {
                        errors: Some(error), ..
                    }) => {
                        toast_context.error(
                            error
                                .first()
                                .map_or_else(|| "Failed to remove from favorites".to_owned(), |e| e.message.clone()),
                        );
                    }
                    Ok(_) => {}
                    Err(error) => toast_context.error(error.to_string()),
                }
            }
        },
        false,
    );

    view! {
        <button
            role="button"
            on:click={
                let favorite = file_node.favorite;
                move |_| {
                    if let Some(favorite) = &favorite {
                        delete_favorite_action
                            .dispatch(DeleteFavoriteMutationVariables {
                                id: favorite.id.into_uuid(),
                            });
                    } else {
                        create_favorite_action
                            .dispatch(CreateFavoriteMutationVariables {
                                file_node_id: file_node.id.into_uuid(),
                            });
                    }
                }
            }
        >
            {if file_node.favorite.is_some() {
                Either::Left(
                    view! {
                        <lucide::StarX />
                        "Remove from favorites"
                    },
                )
            } else {
                Either::Right(
                    view! {
                        <lucide::StarPlus />
                        "Add to favorites"
                    },
                )
            }}
        </button>

    }
}
