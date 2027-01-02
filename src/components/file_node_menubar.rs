use cynic::{GraphQlResponse, MutationBuilder};
use leptos::either::{Either, EitherOf3};
use leptos::prelude::*;
use leptos::task::spawn_local;
use web_sys::FileList;

use bofe_components::components::{Dropdown, DropdownContent};
use bofe_components::icons;

use crate::components::{FileNodeMenuItems, InputFileHidden, UserFileNodeMenuItems};
use crate::constants::{MAX_FILE_SIZE_BYTES, VISIBILITY_LABELS};
use crate::graphql::enums::FileNodeVisibility;
use crate::graphql::fragments::{FileNodePreviewFragment, UserFileNodeFragment};
use crate::graphql::mutations::{CreateFolderMutation, UploadFileMutation};
use crate::graphql::scalars::Upload;
use crate::graphql::variables::{CreateFolderMutationVariables, UploadFileMutationVariables};
use crate::graphql::{IdExt, send_graphql_multipart_request, send_graphql_request};
use crate::hooks::{use_file_manager_context, use_toast_context};
use crate::icons::lucide;

use super::{FileNodeVisibilityField, FormProvider, H2, Menubar, Modal, TextField};

#[component]
pub fn FileNodeMenubar(#[prop(into, optional)] file_node: Option<FileNodePreviewFragment>) -> impl IntoView {
    let file_manager_context = use_file_manager_context();
    let open_new_folder_modal = RwSignal::new(false);
    let (pending_file_list, set_pending_file_list) = signal(None);
    let is_file = file_node.as_ref().is_some_and(|file_node| file_node.is_file);
    let modal_parent = file_node.clone();

    view! {
        <Menubar>
            {file_node
                .clone()
                .map(|file_node| {
                    view! {
                        <li class="menu-title text-inherit" role="menuitem">
                            <span
                                class="tooltip tooltip-bottom"
                                data-tip=format!("Visibility: {}", VISIBILITY_LABELS[&file_node.visibility])
                            >
                                {match file_node.visibility {
                                    FileNodeVisibility::Public => {
                                        EitherOf3::A(view! { <lucide::Globe class="size-5" /> })
                                    }
                                    FileNodeVisibility::Users => {
                                        EitherOf3::B(view! { <lucide::UsersRound class="size-5" /> })
                                    }
                                    FileNodeVisibility::Private => {
                                        EitherOf3::C(view! { <lucide::UserRoundKey class="size-5" /> })
                                    }
                                }}
                            </span>
                        </li>

                        {file_node
                            .favorite
                            .as_ref()
                            .map(|_| {
                                view! {
                                    <li class="menu-title text-inherit" role="menuitem">
                                        <span class="tooltip tooltip-bottom" data-tip="In favorites">
                                            <lucide::StarCheck class="size-5" />
                                        </span>
                                    </li>
                                }
                            })}
                    }
                })}
            {if !is_file {
                Either::Left(
                    view! {
                        <li class="ml-auto [.ml-auto+&]:ml-0" role="menuitem">
                            <button
                                role="button"
                                disabled=move || file_manager_context.disable_actions()
                                on:click=move |_| {
                                    open_new_folder_modal.set(true);
                                }
                            >
                                <lucide::FolderPlus />

                                <span class="max-sm:hidden">"New Folder"</span>
                            </button>
                        </li>

                        <li class="ml-auto [.ml-auto+&]:ml-0" role="menuitem">
                            <label role="button">
                                <InputFileHidden
                                    disabled=move || file_manager_context.disable_actions()
                                    multiple=true
                                    on_select=move |file_list: FileList| {
                                        set_pending_file_list.set(Some(file_list));
                                    }
                                />

                                <lucide::Upload />

                                <span class="max-sm:hidden">"Upload Files"</span>

                            </label>
                        </li>
                    },
                )
            } else {
                Either::Right(())
            }}
            {file_node
                .as_ref()
                .map(|file_node| {
                    view! {
                        <li class="ml-auto [.ml-auto+&]:ml-0" role="menuitem">
                            <FileNodeDropdown file_node=file_node.clone() />
                        </li>
                    }
                })}
        </Menubar>

        <NewFolderModal is_open=open_new_folder_modal parent=modal_parent.clone() />

        <UploadFilesModal
            parent=modal_parent
            file_list=pending_file_list
            on_close=move |_| {
                set_pending_file_list.set(None);
            }
        />
    }
}

#[component]
fn FileNodeDropdown(file_node: FileNodePreviewFragment) -> impl IntoView {
    let file_manager_context = use_file_manager_context();

    view! {
        <Dropdown class="dropdown-end">
            <button class="btn btn-sm btn-outline btn-square" disabled=move || file_manager_context.disable_actions()>
                <icons::EllipsisVertical />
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
fn NewFolderModal(is_open: RwSignal<bool>, parent: Option<FileNodePreviewFragment>) -> impl IntoView {
    let file_manager_context = use_file_manager_context();
    let toast_context = use_toast_context();
    let parent_id = parent.as_ref().map(|p| p.id.inner().to_owned());

    view! {
        <Modal is_open>
            {
                let parent_id = parent_id.clone();
                let parent = parent.clone();

                view! {
                    <H2>"New Folder"</H2>

                    <FormProvider on_action=move |form_context, params| {
                        async move {
                            let variables = CreateFolderMutationVariables {
                                params,
                            };
                            let mutation = CreateFolderMutation::build(variables);
                            let result = send_graphql_request(mutation).await;
                            match result {
                                Ok(GraphQlResponse { data: Some(_), .. }) => {
                                    file_manager_context.refresh_file_nodes();
                                    toast_context.success("Folder created successfully");
                                    is_open.set(false);
                                }
                                Ok(GraphQlResponse { errors: Some(errors), .. }) => {
                                    form_context.register_graphql_errors(errors);
                                }
                                _ => form_context.set_error("Failed to create folder"),
                            }
                        }
                    }>
                        {parent_id
                            .as_ref()
                            .map(|p_id| {
                                view! { <input type="hidden" name="parent_id" value=p_id.clone() /> }
                            })} <TextField id="name" label="Name" required=true />
                        <FileNodeVisibilityField parent=parent />
                    </FormProvider>
                }
            }
        </Modal>
    }
}

#[component]
fn UploadFilesModal(
    parent: Option<FileNodePreviewFragment>,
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

    Effect::watch(
        move || pending_files.get(),
        move |pending_files, _, _| {
            if pending_files.is_empty() {
                return;
            }

            is_open.set(true);

            let parent_id = parent.as_ref().map(|p| p.id.into_uuid());
            let pending_files = pending_files.clone();

            spawn_local(async move {
                for (_, file) in pending_files {
                    if file.size() > *MAX_FILE_SIZE_BYTES as f64 {
                        upload_results.write().push(Err(ServerFnError::Request(
                            "File exceeds the maximum allowed size".to_owned(),
                        )));

                        continue;
                    }

                    let variables = UploadFileMutationVariables {
                        parent_id,
                        file: Upload,
                    };
                    let mutation = UploadFileMutation::build(variables);

                    let result = send_graphql_multipart_request(mutation, vec![("file", file)]).await;
                    upload_results.write().push(result);
                }
            });
        },
        false,
    );

    view! {
        <Modal
            is_open=is_open
            is_closable=false
            on_close=move |_| {
                file_manager_context.refresh_file_nodes();
                upload_results.set(vec![]);
                on_close.run(())
            }
        >
            <H2>"Uploading files"</H2>

            <For each=move || pending_files.get() key=|(index, _)| *index let((index, file))>
                <div class="card card-sm card-border">
                    <div class="card-body flex-row justify-between">
                        <div class="font-bold truncate">{file.name()}</div>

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
pub fn UserFileNodeMenubar(user: UserFileNodeFragment, #[prop(into)] on_update: Callback<()>) -> impl IntoView {
    view! {
        <Menubar>
            <li
                class="menu-title text-inherit"
                role="menuitem"
                data-tip=format!("Visibility: {}", VISIBILITY_LABELS[&user.file_node.visibility])
            >
                <span
                    class="tooltip tooltip-bottom"
                    data-tip=format!("Visibility: {}", VISIBILITY_LABELS[&user.file_node.visibility])
                >
                    {match user.file_node.visibility {
                        FileNodeVisibility::Public => EitherOf3::A(view! { <lucide::Globe class="size-5" /> }),
                        FileNodeVisibility::Users => EitherOf3::B(view! { <lucide::UsersRound class="size-5" /> }),
                        FileNodeVisibility::Private => EitherOf3::C(view! { <lucide::UserRoundKey class="size-5" /> }),
                    }}
                </span>
            </li>

            {user
                .file_node
                .favorite
                .as_ref()
                .map(|_| {
                    view! {
                        <li class="menu-title text-inherit" role="menuitem">
                            <span class="tooltip tooltip-bottom" data-tip="In favorites">
                                <lucide::StarCheck class="size-5" />
                            </span>
                        </li>
                    }
                })}

            <li class="ml-auto [.ml-auto+&]:ml-0" role="menuitem">
                <UserFileNodeDropdown user=user on_update=on_update />
            </li>
        </Menubar>
    }
}

#[component]
fn UserFileNodeDropdown(user: UserFileNodeFragment, #[prop(into)] on_update: Callback<()>) -> impl IntoView {
    view! {
        <Dropdown class="dropdown-end">
            <button class="btn btn-sm btn-outline btn-square">
                <icons::EllipsisVertical />
            </button>

            <DropdownContent class="mt-5">
                <ul>
                    <UserFileNodeMenuItems user=user.clone() file_node=user.file_node on_update=on_update />
                </ul>
            </DropdownContent>
        </Dropdown>
    }
}
