use cynic::{GraphQlResponse, MutationBuilder};
use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::graphql::IdExt;
use crate::graphql::mutations::MoveFileNodeToTrashMutation;
use crate::graphql::variables::FileNodeVariables;
use crate::hooks::{use_file_manager_context, use_graphql_action, use_toast_context};
use crate::utils::sleep;

use super::ConfirmationModal;

#[component]
pub fn TrashConfirmationModal() -> impl IntoView {
    let file_manager_context = use_file_manager_context();
    let toast_context = use_toast_context();
    let trashing_file_node = Memo::new(move |_| file_manager_context.trashing_file_node.get());
    let is_open = RwSignal::new(false);
    let action = use_graphql_action(MoveFileNodeToTrashMutation::build);
    let action_value = action.value();

    Effect::new(move || {
        is_open.set(trashing_file_node.read().is_some());
    });

    Effect::new(move || {
        if let Some(Ok(value)) = &*action_value.read() {
            match value {
                GraphQlResponse { data: Some(_), .. } => {
                    file_manager_context
                        .trashed_file_node
                        .set(trashing_file_node.get_untracked());
                    file_manager_context.trashing_file_node.set(None);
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
        }
    });

    Effect::new(move || {
        if file_manager_context.trashed_file_node.read().is_some() {
            spawn_local(async move {
                sleep(250).await;
                file_manager_context.trashed_file_node.set(None);
            });
        }
    });

    view! {
        <ConfirmationModal
            is_open=is_open
            on_accept=move |_| {
                if let Some(file_node) = &*trashing_file_node.read_untracked() {
                    action
                        .dispatch(FileNodeVariables {
                            id: file_node.id.into_uuid(),
                        });
                }
            }
            on_cancel=move |_| {
                file_manager_context.trashing_file_node.set(None);
            }
        >
            "Are you sure you want to move this file node to the trash?"
        </ConfirmationModal>
    }
}
