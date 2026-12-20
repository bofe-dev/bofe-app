use cynic::{GraphQlResponse, MutationBuilder, QueryBuilder};
use leptos::prelude::*;
use leptos_meta::Title;

use crate::components::{Breadcrumbs, BreadcrumbsItem, ConfirmationModal, FileNodesGrid, Menubar};
use crate::graphql::IdExt;
use crate::graphql::fragments::FileNodePreviewFragment;
use crate::graphql::mutations::{DeleteFileNodeMutation, EmptyTrashMutation, RestoreFileNodeFromTrashMutation};
use crate::graphql::queries::TrashedFileNodesQuery;
use crate::graphql::variables::FileNodeVariables;
use crate::hooks::{use_file_manager_context, use_graphql_action, use_graphql_local_resource, use_toast_context};
use crate::icons::lucide;
use crate::utils::OrRequestError;

#[component]
pub fn TrashPage() -> impl IntoView {
    let file_manager_context = use_file_manager_context();

    let file_nodes_resource = use_graphql_local_resource(
        || TrashedFileNodesQuery::build(()),
        |response| response.data.map(|data| data.trashed_file_nodes).or_request_error(),
    );
    let is_empty = Memo::new(move |_| {
        file_nodes_resource
            .get()
            .and_then(|nodes| nodes.ok())
            .is_none_or(|nodes| nodes.is_empty())
    });
    let open_empty_trash_modal = RwSignal::new(false);
    let restoring_file_node = RwSignal::new(None);
    let deleting_file_node = RwSignal::new(None);

    let empty_trash_disabled_context = file_manager_context.clone();

    Effect::new(move || {
        file_manager_context.moving_file_node.set(None);
        file_manager_context.destination_folder.set(None);
        file_manager_context.destination_is_valid.set(false);
    });

    view! {
        <Title text="Trash" />

        <Breadcrumbs class="text-lg font-bold mb-2">
            <BreadcrumbsItem href="#">"Trash"</BreadcrumbsItem>
        </Breadcrumbs>

        <Menubar class="justify-end">
            <li role="menuitem">
                <button
                    role="button"
                    disabled=move || is_empty.get() || empty_trash_disabled_context.disable_actions()
                    on:click=move |event| {
                        event.prevent_default();
                        open_empty_trash_modal.set(true);
                    }
                >
                    <lucide::BrushCleaning />

                    <span class="max-sm:hidden">"Empty trash"</span>
                </button>
            </li>
        </Menubar>

        <FileNodesGrid
            disable_dropdowns={
                let file_manager_context = file_manager_context.clone();
                move || file_manager_context.disable_actions()
            }
            disable_links=true
            href_fn=move |_| "#"
            menu_items_fn=move |file_node| {
                view! {
                    <li>
                        <button
                            role="button"
                            on:click={
                                let file_node = file_node.clone();
                                move |_| {
                                    restoring_file_node.set(Some(file_node.clone()));
                                }
                            }
                        >
                            <lucide::Undo />

                            "Restore"
                        </button>
                    </li>

                    <li>
                        <button
                            role="button"
                            on:click=move |_| {
                                deleting_file_node.set(Some(file_node.clone()));
                            }
                        >
                            <lucide::X />

                            "Delete"
                        </button>
                    </li>
                }
            }
            resource=file_nodes_resource
        />

        <EmptyTrashConfirmationModal
            is_open=open_empty_trash_modal
            on_success=move |_| {
                file_nodes_resource.refetch();
            }
        />

        <RestoreConfirmationModal
            file_node=restoring_file_node
            on_success=move |_| {
                file_nodes_resource.refetch();
            }
        />

        <DeleteConfirmationModal
            file_node=deleting_file_node
            on_success=move |_| {
                file_nodes_resource.refetch();
            }
        />
    }
}

#[component]
pub fn EmptyTrashConfirmationModal(is_open: RwSignal<bool>, #[prop(into)] on_success: Callback<()>) -> impl IntoView {
    let toast_context = use_toast_context();
    let action = use_graphql_action(EmptyTrashMutation::build);
    let action_value = action.value();

    Effect::new(move || {
        if let Some(Ok(value)) = &*action_value.read() {
            match value {
                GraphQlResponse { data: Some(_), .. } => {
                    on_success.run(());
                    toast_context.success("Trash emptied successfully");
                }
                GraphQlResponse {
                    errors: Some(error), ..
                } => {
                    toast_context.error(
                        error
                            .first()
                            .map_or_else(|| "Failed to empty trash".to_owned(), |e| e.message.clone()),
                    );
                }
                _ => {}
            }

            is_open.set(false);
        }
    });

    view! {
        <ConfirmationModal
            is_open=is_open
            on_accept=move |_| {
                action.dispatch(());
            }
        >
            "Are you sure you want to empty the trash?"
        </ConfirmationModal>
    }
}

#[component]
pub fn RestoreConfirmationModal(
    file_node: RwSignal<Option<FileNodePreviewFragment>>,
    #[prop(into)] on_success: Callback<()>,
) -> impl IntoView {
    let toast_context = use_toast_context();
    let is_open = RwSignal::new(false);
    let action = use_graphql_action(RestoreFileNodeFromTrashMutation::build);
    let action_value = action.value();

    Effect::new(move || {
        is_open.set(file_node.read().is_some());
    });

    Effect::new(move || {
        if let Some(Ok(value)) = &*action_value.read() {
            match value {
                GraphQlResponse { data: Some(_), .. } => {
                    on_success.run(());
                    toast_context.success("Restored successfully");
                    file_node.set(None);
                }
                GraphQlResponse {
                    errors: Some(error), ..
                } => {
                    toast_context.error(
                        error
                            .first()
                            .map_or_else(|| "Failed to restore".to_owned(), |e| e.message.clone()),
                    );
                }
                _ => {}
            }

            is_open.set(false);
        }
    });

    view! {
        <ConfirmationModal
            is_open=is_open
            on_accept=move |_| {
                if let Some(file_node) = &*file_node.read_untracked() {
                    action
                        .dispatch(FileNodeVariables {
                            id: file_node.id.into_uuid(),
                        });
                }
            }
        >
            "Are you sure you want to restore this file node?"
        </ConfirmationModal>
    }
}

#[component]
pub fn DeleteConfirmationModal(
    file_node: RwSignal<Option<FileNodePreviewFragment>>,
    #[prop(into)] on_success: Callback<()>,
) -> impl IntoView {
    let toast_context = use_toast_context();
    let is_open = RwSignal::new(false);
    let action = use_graphql_action(DeleteFileNodeMutation::build);
    let action_value = action.value();

    Effect::new(move || {
        is_open.set(file_node.read().is_some());
    });

    Effect::new(move || {
        if let Some(Ok(value)) = &*action_value.read() {
            match value {
                GraphQlResponse { data: Some(_), .. } => {
                    on_success.run(());
                    toast_context.success("Deleted successfully");
                    file_node.set(None);
                }
                GraphQlResponse {
                    errors: Some(error), ..
                } => {
                    toast_context.error(
                        error
                            .first()
                            .map_or_else(|| "Failed to delete".to_owned(), |e| e.message.clone()),
                    );
                }
                _ => {}
            }

            is_open.set(false);
        }
    });

    view! {
        <ConfirmationModal
            is_open=is_open
            on_accept=move |_| {
                if let Some(file_node) = &*file_node.read_untracked() {
                    action
                        .dispatch(FileNodeVariables {
                            id: file_node.id.into_uuid(),
                        });
                }
            }
        >
            "Are you sure you want to delete this file node?"
        </ConfirmationModal>
    }
}
