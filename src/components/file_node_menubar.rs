use cynic::{GraphQlResponse, MutationBuilder};
use leptos::prelude::*;

use crate::graphql::fragments::{FileNodeFragment, FileNodePreviewFragment};
use crate::graphql::mutations::CreateFolderMutation;
use crate::graphql::send_graphql_request;
use crate::graphql::variables::CreateFolderMutationVariables;
use crate::hooks::use_toast_context;
use crate::icons::lucide;
use crate::utils::RequestResult;

use super::{FileNodeVisibilityField, FormProvider, H2, Modal, TextField};

#[component]
pub fn FileNodeMenubar(
    #[prop(optional)] resource: Option<LocalResource<RequestResult<FileNodeFragment>>>,
    #[prop(into)] on_change: Callback<()>,
) -> impl IntoView {
    let open_new_folder_modal = RwSignal::new(false);

    let is_file = Memo::new(move |_| {
        let Some(resource) = resource else {
            return false;
        };

        if let Some(Ok(file_node)) = &*resource.read() {
            file_node.is_file
        } else {
            false
        }
    });

    view! {
        <ul class="menu menu-horizontal bg-base-200 rounded-box w-full justify-end" role="menu">
            <Show when=move || !*is_file.read()>
                <li role="menuitem">
                    <button
                        role="button"
                        on:click=move |event| {
                            event.prevent_default();
                            open_new_folder_modal.set(true);
                        }
                    >
                        <lucide::FolderPlus />

                        <span class="max-sm:hidden">"New Folder"</span>
                    </button>
                </li>
            </Show>
        </ul>

        <NewFolderModal is_open=open_new_folder_modal parent_resource=resource on_success=on_change />
    }
}

#[component]
pub fn NewFolderModal(
    is_open: RwSignal<bool>,
    parent_resource: Option<LocalResource<RequestResult<FileNodeFragment>>>,
    #[prop(into)] on_success: Callback<()>,
) -> impl IntoView {
    let toast_context = use_toast_context();
    let parent: Memo<Option<FileNodePreviewFragment>> = Memo::new(move |_| {
        parent_resource
            .and_then(|resource| resource.read().as_ref().and_then(|file_node| file_node.clone().ok()))
            .map(|parent| parent.into())
    });

    view! {
        <Modal is_open>
            <H2>"New Folder"</H2>

            <FormProvider on_action={
                let toast_context = toast_context.clone();
                move |form_context, params| {
                    let toast_context = toast_context.clone();
                    async move {
                        let variables = CreateFolderMutationVariables {
                            params,
                        };
                        let mutation = CreateFolderMutation::build(variables);
                        let result = send_graphql_request(mutation).await;
                        match result {
                            Ok(GraphQlResponse { data: Some(_), .. }) => {
                                on_success.run(());
                                toast_context.success("Folder created successfully");
                                is_open.set(false);
                            }
                            Ok(GraphQlResponse { errors: Some(errors), .. }) => {
                                form_context.register_graphql_errors(errors);
                            }
                            _ => form_context.set_error("Failed to create folder"),
                        }
                    }
                }
            }>
                {move || {
                    parent
                        .read()
                        .as_ref()
                        .map(|parent| {
                            view! { <input type="hidden" name="parent_id" value=parent.id.inner().to_owned() /> }
                        })
                }} <TextField id="name" label="Name" required=true /> <FileNodeVisibilityField parent=parent />
            </FormProvider>
        </Modal>
    }
}
