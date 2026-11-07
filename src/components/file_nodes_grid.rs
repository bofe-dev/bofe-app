use std::sync::Arc;

use leptos::either::{EitherOf3, EitherOf4};
use leptos::prelude::*;
use leptos_router::components::A;

use crate::constants::VISIBILITY_LABELS;
use crate::graphql::enums::{BlobFileType, FileNodeVisibility};
use crate::graphql::fragments::FileNodePreviewFragment;
use crate::hooks::use_file_manager_context;
use crate::icons::lucide;
use crate::utils::RequestResult;

use super::{Dropdown, DropdownContent, FileNodeThumbnailViewer};

#[component]
pub fn FileNodesGrid<M, MV>(
    resource: LocalResource<RequestResult<Vec<FileNodePreviewFragment>>>,
    #[prop(optional)] disable_links: bool,
    menu_items: M,
) -> impl IntoView
where
    M: Fn(FileNodePreviewFragment) -> MV + Send + Sync + 'static,
    MV: IntoView + 'static,
{
    view! {
        <Transition>
            {
                let menu_items = Arc::new(menu_items);
                move || {
                    if let Some(Ok(file_nodes)) = resource.get() {
                        if file_nodes.is_empty() {
                            EitherOf3::A(view! { <div class="file-nodes-grid-empty">"No items found"</div> })
                        } else {
                            let menu_items = menu_items.clone();
                            let file_nodes = Arc::new(file_nodes);
                            EitherOf3::B(
                                view! {
                                    <div class="file-nodes-grid">
                                        <For
                                            each=move || file_nodes.to_vec()
                                            key=|file_node| file_node.id.inner().to_owned()
                                            children=move |file_node| {
                                                let menu_items = menu_items.clone();
                                                view! {
                                                    <FileNodeItem
                                                        file_node=file_node.clone()
                                                        disable_link=disable_links
                                                        menu_items=move |f| menu_items(f)
                                                    />
                                                }
                                            }
                                        />
                                    </div>
                                },
                            )
                        }
                    } else {
                        EitherOf3::C(())
                    }
                }
            }
        </Transition>
    }
}

#[component]
fn FileNodeItem<M, MV>(
    #[prop(into)] file_node: FileNodePreviewFragment,
    disable_link: bool,
    menu_items: M,
) -> impl IntoView
where
    M: Fn(FileNodePreviewFragment) -> MV + Send + 'static,
    MV: IntoView + 'static,
{
    let file_manager_context = use_file_manager_context();
    let file_node_name = file_node.name.clone();
    let file_node_visibility = file_node.visibility;
    let file_node_for_menu = file_node.clone();

    view! {
        <div class="file-node-item">
            <A
                attr:class=format!(
                    "file-node-item-btn{}",
                    if disable_link { " cursor-default pointer-events-none" } else { "" },
                )
                href=format!("/f/{}", file_node.id.inner())
            >
                {if file_node.is_folder {
                    EitherOf3::A(view! { <lucide::Folder class="file-node-item-icon" is_filled=true /> })
                } else if file_node.thumbnail_url.is_some() {
                    EitherOf3::B(
                        view! {
                            <FileNodeThumbnailViewer class="file-node-item-thumbnail" file_node=file_node.clone() />
                        },
                    )
                } else {
                    EitherOf3::C(view! { <lucide::FileQuestionMark class="file-node-item-icon" /> })
                }}

                <div class="flex w-full gap-2">
                    {file_node
                        .file_type
                        .as_ref()
                        .map(|file_type| {
                            view! {
                                <div>
                                    {match file_type {
                                        BlobFileType::ApplicationPdf => EitherOf4::A(lucide::FileText),
                                        BlobFileType::ImageGif
                                        | BlobFileType::ImageJpeg
                                        | BlobFileType::ImagePng
                                        | BlobFileType::ImageSvgXml
                                        | BlobFileType::ImageWebp => EitherOf4::B(lucide::FileImage),
                                        BlobFileType::TextPlain => EitherOf4::C(lucide::File),
                                        BlobFileType::VideoMp4 | BlobFileType::VideoOgg | BlobFileType::VideoWebm => {
                                            EitherOf4::D(lucide::FilePlay)
                                        }
                                    }}
                                </div>
                            }
                        })} <div class="text-left truncate w-full">{file_node_name.clone()}</div>
                </div>

                <div class="tooltip-content text-left font-normal text-xs">
                    <p class="truncate">"Name: " {file_node_name}</p>

                    <p>"Visibility: " {VISIBILITY_LABELS[&file_node_visibility]}</p>

                    <p>
                        "Type: "
                        {file_node.file_type.map(|t| t.to_string()).unwrap_or_else(|| "Folder".to_owned()).clone()}
                    </p>
                </div>
            </A>

            <div class="pointer-events-none absolute top-2 left-2">
                {match file_node_visibility {
                    FileNodeVisibility::Public => EitherOf3::A(lucide::Globe),
                    FileNodeVisibility::Users => EitherOf3::B(lucide::UsersRound),
                    FileNodeVisibility::Private => EitherOf3::C(lucide::UserRoundKey),
                }}
            </div>

            <div class="absolute top-1 right-1">
                <Dropdown class="dropdown-end">
                    <button
                        class="btn btn-sm btn-outline btn-square"
                        disabled=move || file_manager_context.disable_actions()
                    >
                        <lucide::EllipsisVertical />
                    </button>

                    <DropdownContent class="mt-3">
                        <ul class="menu menu-sm">{menu_items(file_node_for_menu)}</ul>
                    </DropdownContent>
                </Dropdown>
            </div>
        </div>
    }
}
