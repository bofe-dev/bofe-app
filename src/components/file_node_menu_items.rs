use leptos::prelude::*;
use leptos_use_clipboard::{UseClipboardReturn, use_clipboard};

use crate::graphql::fragments::{FileNodePreviewFragment, UserFragment};
use crate::hooks::{use_file_manager_context, use_toast_context};
use crate::icons::lucide;
use crate::utils::APP_BASE_URL;

#[component]
pub fn FileNodeMenuItems(#[prop(into)] file_node: FileNodePreviewFragment) -> impl IntoView {
    let file_manager_context = use_file_manager_context();

    view! {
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
