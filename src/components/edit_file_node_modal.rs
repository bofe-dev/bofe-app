use cynic::{GraphQlResponse, MutationBuilder};
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::components::{FileNodeVisibilityField, FormProvider, H2, Modal, TextField};
use crate::graphql::mutations::UpdateFileNodeMutation;
use crate::graphql::variables::UpdateFileNodeMutationVariables;
use crate::graphql::{IdExt, send_graphql_request};
use crate::hooks::{use_file_manager_context, use_toast_context};
use crate::utils::sleep;

#[component]
pub fn EditFileNodeModal() -> impl IntoView {
    let file_manager_context = use_file_manager_context();
    let toast_context = use_toast_context();
    let is_open = RwSignal::new(false);
    let editing_file_node = Memo::new(move |_| file_manager_context.editing_file_node.get());
    let parent =
        Memo::new(move |_| editing_file_node.with(|f| f.as_ref().and_then(|f| f.parent.clone()).map(|p| p.into())));

    let is_folder = Memo::new(move |_| editing_file_node.with(|f| f.as_ref().map(|f| f.is_folder).unwrap_or_default()));

    Effect::new(move || {
        is_open.set(editing_file_node.read().is_some());
    });

    Effect::new(move || {
        if file_manager_context.edited_file_node.read().is_some() {
            spawn_local(async move {
                sleep(250).await;
                file_manager_context.edited_file_node.set(None);
            });
        }
    });

    view! {
        <Modal
            is_open=is_open
            on_close=move || {
                file_manager_context.editing_file_node.set(None);
            }
        >
            <H2>"Edit "{move || if *is_folder.read() { "folder" } else { "file" }}</H2>

            <FormProvider on_action={
                let file_manager_context = file_manager_context.clone();
                let toast_context = toast_context.clone();
                move |form_context, params| {
                    let file_manager_context = file_manager_context.clone();
                    let toast_context = toast_context.clone();
                    let id = editing_file_node.with_untracked(|f| f.as_ref().unwrap().id.into_uuid());
                    async move {
                        let variables = UpdateFileNodeMutationVariables {
                            id,
                            params,
                        };
                        let mutation = UpdateFileNodeMutation::build(variables);
                        let result = send_graphql_request(mutation).await;
                        match result {
                            Ok(GraphQlResponse { data: Some(_), .. }) => {
                                file_manager_context.edited_file_node.set(editing_file_node.get_untracked());
                                file_manager_context.editing_file_node.set(None);
                                toast_context
                                    .success(
                                        format!(
                                            "{} updated successfully",
                                            if *is_folder.read_untracked() { "Folder" } else { "File" },
                                        ),
                                    );
                            }
                            Ok(GraphQlResponse { errors: Some(errors), .. }) => {
                                form_context.register_graphql_errors(errors);
                            }
                            _ => {
                                form_context
                                    .set_error(
                                        &format!(
                                            "Failed to update {}",
                                            if *is_folder.read_untracked() { "folder" } else { "file" },
                                        ),
                                    )
                            }
                        }
                    }
                }
            }>
                <TextField
                    id="name"
                    label="Name"
                    required=true
                    value=move || editing_file_node.with(|f| f.as_ref().map(|f| f.name.clone()))
                />

                <FileNodeVisibilityField file_node=editing_file_node parent=parent />
            </FormProvider>
        </Modal>
    }
}
