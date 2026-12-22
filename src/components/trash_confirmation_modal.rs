use cynic::{GraphQlResponse, MutationBuilder};
use leptos::prelude::*;

use crate::graphql::IdExt;
use crate::graphql::mutations::MoveFileNodeToTrashMutation;
use crate::graphql::variables::FileNodeVariables;
use crate::hooks::{use_file_manager_context, use_graphql_action, use_toast_context};

use super::ConfirmationModal;

#[component]
pub fn TrashConfirmationModal() -> impl IntoView {
    let file_manager_context = use_file_manager_context();
    let toast_context = use_toast_context();
    let is_open = RwSignal::new(false);
    let action = use_graphql_action(MoveFileNodeToTrashMutation::build);
    let action_value = action.value();

    Effect::watch(
        move || file_manager_context.trashing_file_node.get(),
        move |trashing_file_node, _, _| {
            if trashing_file_node.is_some() {
                is_open.set(true);
            }
        },
        true,
    );

    Effect::new(move || {
        if let Some(Ok(value)) = &*action_value.read() {
            match value {
                GraphQlResponse { data: Some(_), .. } => {
                    if let Some(trashing_file_node) = file_manager_context.trashing_file_node.get_untracked() {
                        file_manager_context.set_trashed_file_node(trashing_file_node);
                    }

                    toast_context.success("Moved to trash successfully");
                }
                GraphQlResponse {
                    errors: Some(error), ..
                } => {
                    toast_context.error(
                        error
                            .first()
                            .map_or_else(|| "Failed to move to trash".to_owned(), |e| e.message.clone()),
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
            on_close=move |_| {
                file_manager_context.trashing_file_node.set(None);
            }
            on_accept=move |_| {
                if let Some(file_node) = &*file_manager_context.trashing_file_node.read_untracked() {
                    action
                        .dispatch(FileNodeVariables {
                            id: file_node.id.into_uuid(),
                        });
                }
            }
        >
            "Are you sure you want to move this file node to the trash?"
        </ConfirmationModal>
    }
}
