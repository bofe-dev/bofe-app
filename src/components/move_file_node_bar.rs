use cynic::GraphQlResponse;
use cynic::MutationBuilder;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::graphql::IdExt;
use crate::graphql::fragments::FileNodePreviewFragment;
use crate::graphql::mutations::UpdateFileNodeParentMutation;
use crate::graphql::variables::UpdateFileNodeParentMutationVariables;
use crate::hooks::{use_file_manager_context, use_graphql_action, use_toast_context};
use crate::icons::lucide;
use crate::utils::sleep;

#[component]
pub fn MoveFileNodeBar() -> impl IntoView {
    let file_manager_context = use_file_manager_context();
    let toast_context = use_toast_context();
    let move_action = use_graphql_action(UpdateFileNodeParentMutation::build);
    let move_action_value = move_action.value();
    let can_accept = Memo::new(move |_| {
        if !file_manager_context.destination_is_valid.get() {
            return false;
        }

        let Some(file_node) = file_manager_context.moving_file_node.get() else {
            return false;
        };
        let destination = file_manager_context.destination_folder.get();
        let current_parent_id = file_node.parent.as_ref().map(|parent| parent.id.clone());
        let destination_id = destination.as_ref().map(|folder| folder.id.clone());

        current_parent_id != destination_id
            && destination
                .as_ref()
                .is_none_or(|folder| !is_same_or_descendant(folder, &file_node.id))
    });

    Effect::new({
        let file_manager_context = file_manager_context.clone();
        move |_| {
            if let Some(result) = &*move_action_value.read() {
                match result {
                    Ok(GraphQlResponse {
                        data:
                            Some(UpdateFileNodeParentMutation {
                                update_file_node_parent,
                            }),
                        ..
                    }) => {
                        file_manager_context
                            .moved_file_node
                            .set(Some(update_file_node_parent.clone()));
                        file_manager_context.moving_file_node.set(None);
                        toast_context.success("Moved successfully");

                        spawn_local(async move {
                            sleep(250).await;
                            file_manager_context.moved_file_node.set(None);
                        });
                    }
                    Ok(GraphQlResponse { errors, .. }) => {
                        let message = errors
                            .as_ref()
                            .and_then(|errors| errors.first())
                            .map_or_else(|| "Failed to move item".to_owned(), |error| error.message.clone());
                        toast_context.error(message);
                    }
                    Err(error) => toast_context.error(error.to_string()),
                }
            }
        }
    });

    view! {
        {move || {
            file_manager_context
                .moving_file_node
                .with(|moving_file_node| {
                    moving_file_node
                        .clone()
                        .map(|file_node| {
                            view! {
                                <div class="move-file-node-bar" role="alert">
                                    <div class="flex grow items-center gap-4 min-w-0">
                                        <lucide::Folder />

                                        <span class="flex-1 min-w-0 truncate">
                                            {move || {
                                                if !file_manager_context.destination_is_valid.get() {
                                                    format!("Navigate to a folder to move {}", file_node.name)
                                                } else {
                                                    let destination = file_manager_context
                                                        .destination_folder
                                                        .get()
                                                        .map(|folder| folder.name)
                                                        .unwrap_or_else(|| "Home".to_owned());
                                                    format!("Move {} to {destination}?", file_node.name)
                                                }
                                            }}
                                        </span>
                                    </div>

                                    <div class="flex gap-2 ml-auto">
                                        <button
                                            class="btn btn-sm"
                                            on:click=move |_| {
                                                file_manager_context.moving_file_node.set(None);
                                                file_manager_context.destination_folder.set(None);
                                                file_manager_context.destination_is_valid.set(false);
                                            }
                                        >
                                            "Cancel"
                                        </button>

                                        <button
                                            class="btn btn-primary btn-sm"
                                            disabled=move || !can_accept.get() || move_action.pending().get()
                                            on:click=move |_| {
                                                if !can_accept.get_untracked() || move_action.pending().get_untracked()
                                                {
                                                    return;
                                                }
                                                let parent_id = file_manager_context
                                                    .destination_folder
                                                    .with_untracked(|folder| {
                                                        folder.as_ref().map(|folder| folder.id.into_uuid())
                                                    });
                                                move_action
                                                    .dispatch(UpdateFileNodeParentMutationVariables {
                                                        id: file_node.id.into_uuid(),
                                                        parent_id,
                                                    });
                                            }
                                        >
                                            "Accept"
                                        </button>
                                    </div>
                                </div>
                            }
                        })
                })
        }}
    }
}

fn is_same_or_descendant(folder: &FileNodePreviewFragment, file_node_id: &cynic::Id) -> bool {
    if &folder.id == file_node_id {
        return true;
    }

    let mut parent = folder.parent.as_ref();

    while let Some(ancestor) = parent {
        if &ancestor.id == file_node_id {
            return true;
        }

        parent = ancestor.parent.as_deref();
    }

    false
}
