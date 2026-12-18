use cynic::{GraphQlResponse, MutationBuilder};
use leptos::either::EitherOf3;
use leptos::prelude::*;
use leptos::task::spawn_local;
use web_sys::FileList;

use crate::components::{Dropdown, DropdownContent, FileNodeMenuItems, InputFileHidden, UserFileNodeMenuItems};
use crate::constants::MAX_FILE_SIZE_BYTES;
use crate::graphql::fragments::{FileNodeFragment, FileNodePreviewFragment, UserFileNodeFragment};
use crate::graphql::mutations::{CreateFolderMutation, UploadFileMutation};
use crate::graphql::scalars::Upload;
use crate::graphql::variables::{CreateFolderMutationVariables, UploadFileMutationVariables};
use crate::graphql::{IdExt, send_graphql_multipart_request, send_graphql_request};
use crate::hooks::{use_file_manager_context, use_toast_context};
use crate::icons::lucide;
use crate::utils::RequestResult;

use super::{FileNodeVisibilityField, FormProvider, H2, Modal, TextField};

#[component]
pub fn FileNodeMenubar(
    #[prop(optional)] resource: Option<LocalResource<RequestResult<FileNodeFragment>>>,
) -> impl IntoView {
    let file_manager_context = use_file_manager_context();
    let file_node = Memo::new(move |_| {
        resource
            .and_then(|resource| resource.get())
            .and_then(|result| result.ok())
    });
    let is_file = Memo::new(move |_| {
        if let Some(file_node) = &*file_node.read() {
            file_node.is_file
        } else {
            false
        }
    });

    let open_new_folder_modal = RwSignal::new(false);
    let (pending_file_list, set_pending_file_list) = signal(None);

    view! {
        <ul class="menu menu-horizontal file-node-menubar" role="menu">
            <Show when=move || !*is_file.read()>
                <li role="menuitem">
                    <button
                        role="button"
                        disabled={
                            let file_manager_context = file_manager_context.clone();
                            move || file_manager_context.disable_actions()
                        }
                        on:click=move |_| {
                            open_new_folder_modal.set(true);
                        }
                    >
                        <lucide::FolderPlus />

                        <span class="max-sm:hidden">"New Folder"</span>
                    </button>
                </li>

                <li role="menuitem">
                    <label role="button">
                        <InputFileHidden
                            disabled={
                                let file_manager_context = file_manager_context.clone();
                                move || file_manager_context.disable_actions()
                            }
                            multiple=true
                            on_select=move |file_list: FileList| {
                                set_pending_file_list.set(Some(file_list));
                            }
                        />

                        <lucide::Upload />

                        <span class="max-sm:hidden">"Upload Files"</span>

                    </label>
                </li>
            </Show>

            {move || {
                file_node
                    .with(|f| {
                        f.clone()
                            .map(|file_node| {
                                view! {
                                    <li role="menuitem">
                                        <FileNodeDropdown file_node=file_node />
                                    </li>
                                }
                            })
                    })
            }}
        </ul>

        <NewFolderModal is_open=open_new_folder_modal parent_resource=resource />

        <UploadFilesModal
            parent_resource=resource
            file_list=pending_file_list
            on_close=move |_| {
                set_pending_file_list.set(None);
            }
        />
    }
}

#[component]
fn FileNodeDropdown(file_node: FileNodeFragment) -> impl IntoView {
    let file_manager_context = use_file_manager_context();

    view! {
        <Dropdown class="dropdown-end">
            <button class="btn btn-sm btn-outline btn-square" disabled=move || file_manager_context.disable_actions()>
                <lucide::EllipsisVertical />
            </button>

            <DropdownContent class="mt-5">
                <ul>
                    <FileNodeMenuItems file_node=file_node />
                </ul>
            </DropdownContent>
        </Dropdown>
    }
}

#[component]
fn NewFolderModal(
    is_open: RwSignal<bool>,
    parent_resource: Option<LocalResource<RequestResult<FileNodeFragment>>>,
) -> impl IntoView {
    let file_manager_context = use_file_manager_context();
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
                            Ok(GraphQlResponse { data: Some(CreateFolderMutation { create_folder }), .. }) => {
                                file_manager_context.created_file_nodes.set(vec![create_folder]);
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

#[component]
fn UploadFilesModal(
    parent_resource: Option<LocalResource<RequestResult<FileNodeFragment>>>,
    file_list: ReadSignal<Option<FileList>>,
    #[prop(into)] on_close: Callback<()>,
) -> impl IntoView {
    let file_manager_context = use_file_manager_context();
    let is_open = RwSignal::new(false);
    let pending_files = Memo::new(move |_| {
        file_list
            .get()
            .map(|file_list| {
                (0..file_list.length())
                    .filter_map(|index| file_list.get(index).map(|file| (index, file)))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    });
    let upload_results = RwSignal::new(vec![]);
    let is_closable = Memo::new(move |_| pending_files.read().len() <= upload_results.read().len());

    Effect::new(move || {
        if pending_files.read().is_empty() {
            return;
        }

        is_open.set(true);

        spawn_local(async move {
            let parent_id = if let Some(resource) = parent_resource
                && let Some(Ok(parent)) = &*resource.read_untracked()
            {
                Some(parent.id.into_uuid())
            } else {
                None
            };

            let mut results = vec![];

            for (_, file) in pending_files.get_untracked().into_iter() {
                if file.size() > *MAX_FILE_SIZE_BYTES as f64 {
                    results.push(Err(ServerFnError::Request(
                        "File exceeds the maximum allowed size".to_owned(),
                    )));

                    continue;
                }

                let variables = UploadFileMutationVariables {
                    parent_id,
                    file: Upload,
                };
                let mutation = UploadFileMutation::build(variables);

                results.push(send_graphql_multipart_request(mutation, vec![("file", file)]).await);
            }

            let created_file_nodes = results
                .iter()
                .filter_map(|result| result.as_ref().ok()?.data.as_ref().map(|data| data.upload_file.clone()))
                .collect();

            file_manager_context.created_file_nodes.set(created_file_nodes);
            upload_results.set(results);
        });
    });

    view! {
        <Modal
            is_open=is_open
            is_closable=false
            on_close=move |_| {
                upload_results.set(vec![]);
                on_close.run(())
            }
        >
            <H2>"Uploading files"</H2>

            <For each=move || pending_files.get() key=|(index, _)| *index let((index, file))>
                <div class="card card-sm card-border">
                    <div class="card-body flex-row justify-between">
                        <div class="font-bold">{file.name()}</div>

                        {move || match upload_results.read().get(index as usize) {
                            Some(Ok(GraphQlResponse { data: Some(_), .. })) => EitherOf3::A(lucide::Check),
                            Some(Ok(GraphQlResponse { errors: Some(_), .. })) | Some(Err(_)) => {
                                EitherOf3::B(lucide::TriangleAlert)
                            }
                            _ => EitherOf3::C(view! { <div class="loading loading-spinner" /> }),
                        }}
                    </div>
                </div>
            </For>

            <div class="modal-action">
                <button
                    class="btn"
                    disabled=move || !*is_closable.read()
                    on:click=move |event| {
                        event.prevent_default();
                        if *is_closable.read_untracked() {
                            is_open.set(false);
                        }
                    }
                >
                    "Close"
                </button>
            </div>
        </Modal>
    }
}

#[component]
pub fn UserFileNodeMenubar(user: UserFileNodeFragment) -> impl IntoView {
    view! {
        <ul class="menu menu-horizontal file-node-menubar" role="menu">
            <li role="menuitem">
                <UserFileNodeDropdown user=user />
            </li>
        </ul>
    }
}

#[component]
fn UserFileNodeDropdown(user: UserFileNodeFragment) -> impl IntoView {
    view! {
        <Dropdown class="dropdown-end">
            <button class="btn btn-sm btn-outline btn-square">
                <lucide::EllipsisVertical />
            </button>

            <DropdownContent class="mt-5">
                <ul>
                    <UserFileNodeMenuItems user=user.clone() file_node=user.file_node />
                </ul>
            </DropdownContent>
        </Dropdown>
    }
}
