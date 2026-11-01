use cynic::{GraphQlResponse, MutationBuilder};
use leptos::prelude::*;

use crate::components::{FileNodeVisibilityField, FormProvider, H2, Modal, TextField};
use crate::graphql::fragments::FileNodePreviewFragment;
use crate::graphql::mutations::UpdateFileNodeMutation;
use crate::graphql::variables::UpdateFileNodeMutationVariables;
use crate::graphql::{IdExt, send_graphql_request};
use crate::hooks::use_toast_context;

#[component]
pub fn EditFileNodeModal(
    file_node: RwSignal<Option<FileNodePreviewFragment>>,
    #[prop(into, optional_no_strip)] parent: Signal<Option<FileNodePreviewFragment>>,
    #[prop(into)] on_success: Callback<()>,
) -> impl IntoView {
    let toast_context = use_toast_context();
    let is_open = RwSignal::new(false);
    let is_folder = Memo::new(move |_| file_node.with(|f| f.as_ref().map(|f| f.is_folder).unwrap_or_default()));

    Effect::new(move || {
        is_open.set(file_node.read().is_some());
    });

    view! {
        <Modal is_open=is_open>
            <H2>"Edit "{move || if *is_folder.read() { "folder" } else { "file" }}</H2>

            <FormProvider on_action={
                let toast_context = toast_context.clone();
                move |form_context, params| {
                    let toast_context = toast_context.clone();
                    let id = file_node.with_untracked(|f| f.as_ref().unwrap().id.into_uuid());
                    async move {
                        let variables = UpdateFileNodeMutationVariables {
                            id,
                            params,
                        };
                        let mutation = UpdateFileNodeMutation::build(variables);
                        let result = send_graphql_request(mutation).await;
                        match result {
                            Ok(GraphQlResponse { data: Some(_), .. }) => {
                                on_success.run(());
                                toast_context
                                    .success(
                                        &format!(
                                            "{} updated successfully",
                                            if *is_folder.read_untracked() { "Folder" } else { "File" },
                                        ),
                                    );
                                file_node.set(None);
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
                    value=file_node.with(|f| f.as_ref().map(|f| f.name.clone()))
                />

                <FileNodeVisibilityField file_node=file_node parent=parent />
            </FormProvider>
        </Modal>
    }
}
