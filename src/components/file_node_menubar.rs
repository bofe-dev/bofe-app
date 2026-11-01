use cynic::{GraphQlResponse, MutationBuilder};
use leptos::either::EitherOf3;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_navigate;
use web_sys::wasm_bindgen::JsCast;
use web_sys::{File, HtmlInputElement, MouseEvent};

use crate::components::{Dropdown, DropdownContent, EditFileNodeModal, FileNodeMenuItems, TrashConfirmationModal};
use crate::constants::ACCEPTED_FILE_TYPES;
use crate::graphql::fragments::{FileNodeFragment, FileNodePreviewFragment};
use crate::graphql::mutations::{CreateFolderMutation, UploadFileMutation};
use crate::graphql::variables::{CreateFolderMutationVariables, UploadFileMutationVariables};
use crate::graphql::{IdExt, Upload, send_graphql_multipart_request, send_graphql_request};
use crate::hooks::use_toast_context;
use crate::icons::lucide;
use crate::utils::RequestResult;

use super::{FileNodeVisibilityField, FormProvider, H2, Modal, TextField};

#[component]
pub fn FileNodeMenubar(
    #[prop(optional)] resource: Option<LocalResource<RequestResult<FileNodeFragment>>>,
    #[prop(into)] on_change: Callback<()>,
) -> impl IntoView {
    let navigate = use_navigate();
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
    let (pending_files, set_pending_files) = signal(vec![]);
    let editing_file_node = RwSignal::new(None);
    let trashing_file_node = RwSignal::new(None);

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

                <li role="menuitem">
                    <label role="button">
                        <lucide::Upload />

                        <span class="max-sm:hidden">"Upload Files"</span>

                        <input
                            accept=ACCEPTED_FILE_TYPES.clone()
                            class="hidden"
                            type="file"
                            multiple=true
                            on:change=move |event| {
                                event.prevent_default();
                                let element: HtmlInputElement = event
                                    .target()
                                    .expect("Could not get event target")
                                    .unchecked_into();
                                if let Some(file_list) = element.files() {
                                    let mut files = vec![];
                                    for i in 0..file_list.length() {
                                        if let Some(file) = file_list.get(i) {
                                            files.push(file);
                                        }
                                    }
                                    set_pending_files.set(files);
                                }
                            }
                        />
                    </label>
                </li>
            </Show>

            {move || {
                file_node
                    .with(|f| {
                        f.as_ref()
                            .map(|file_node| {
                                let file_node_for_edit = file_node.clone();
                                let file_node_for_trash = file_node.clone();
                                view! {
                                    <li role="menuitem">
                                        <FileNodeMenubarDropdown
                                            on_click_edit=move |_| {
                                                editing_file_node.set(Some(file_node_for_edit.clone().into()));
                                            }
                                            on_click_trash=move |_| {
                                                trashing_file_node.set(Some(file_node_for_trash.clone().into()));
                                            }
                                        />
                                    </li>
                                }
                            })
                    })
            }}
        </ul>

        <NewFolderModal is_open=open_new_folder_modal parent_resource=resource on_success=on_change />

        <UploadFilesModal
            parent_resource=resource
            files=pending_files
            on_close=move |_| {
                set_pending_files.set(vec![]);
                on_change.run(());
            }
        />

        <EditFileNodeModal
            file_node=editing_file_node
            parent=file_node
                .with(|f| {
                    f.as_ref().and_then(|file_node| file_node.parent.as_ref()).map(|parent| parent.clone().into())
                })
            on_success=move |_| {
                on_change.run(());
            }
        />

        <TrashConfirmationModal
            file_node=trashing_file_node
            on_success=move |_| {
                let parent_path = file_node
                    .with(|f| {
                        f.as_ref()
                            .and_then(|file_node| file_node.parent.as_ref())
                            .map(|parent| format!("/f/{}", parent.id.inner()))
                            .unwrap_or_else(|| "/".to_owned())
                    });
                navigate(&parent_path, Default::default());
            }
        />
    }
}

#[component]
fn FileNodeMenubarDropdown(
    #[prop(into)] on_click_edit: Callback<MouseEvent>,
    #[prop(into)] on_click_trash: Callback<MouseEvent>,
) -> impl IntoView {
    view! {
        <Dropdown class="dropdown-end">
            <button class="btn btn-sm btn-outline btn-square">
                <lucide::EllipsisVertical />
            </button>

            <DropdownContent class="mt-3">
                <ul>
                    <FileNodeMenuItems on_click_edit=on_click_edit on_click_trash=on_click_trash />
                </ul>
            </DropdownContent>
        </Dropdown>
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

#[component]
pub fn UploadFilesModal(
    parent_resource: Option<LocalResource<RequestResult<FileNodeFragment>>>,
    files: ReadSignal<Vec<File>>,
    #[prop(into)] on_close: Callback<()>,
) -> impl IntoView {
    let is_open = RwSignal::new(false);
    let uploads_result = RwSignal::new(vec![]);

    Effect::new(move || {
        if files.read().is_empty() {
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

            let file_list = files.read_untracked();

            for file in file_list.iter() {
                let variables = UploadFileMutationVariables {
                    parent_id,
                    file: Upload,
                };
                let mutation = UploadFileMutation::build(variables);
                let result = send_graphql_multipart_request(mutation, vec![("file", file.clone())]).await;

                uploads_result.write().push(result);
            }
        });
    });

    view! {
        <Modal is_open=is_open on_close=on_close>
            <H2>"Uploading files"</H2>

            <For each=move || files.get().into_iter().enumerate() key=|(index, _)| *index let((index, file))>
                <div class="card card-sm card-border">
                    <div class="card-body flex-row justify-between">
                        <div class="font-bold">{file.name()}</div>

                        {move || match uploads_result.read().get(index) {
                            Some(Ok(_)) => EitherOf3::A(lucide::Check),
                            Some(Err(_)) => EitherOf3::B(lucide::TriangleAlert),
                            _ => EitherOf3::C(view! { <div class="loading loading-spinner" /> }),
                        }}
                    </div>
                </div>
            </For>
        </Modal>
    }
}
