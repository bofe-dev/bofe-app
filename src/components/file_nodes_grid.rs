use std::sync::Arc;

use leptos::either::{EitherOf3, EitherOf5};
use leptos::prelude::*;
use leptos_router::components::{A, ToHref};

use bofe_components::components::{Dropdown, DropdownContent};
use bofe_components::icons;

use crate::constants::VISIBILITY_LABELS;
use crate::graphql::enums::{BlobKind, FileNodeVisibility};
use crate::graphql::fragments::FileNodePreviewFragment;
use crate::icons::lucide;

use super::FileNodeThumbnailViewer;

#[component]
pub fn FileNodesGrid<H, TH, M, MV>(
    #[prop(into)] file_nodes: Signal<Option<Vec<FileNodePreviewFragment>>>,
    #[prop(into)] disable_dropdowns: Signal<bool>,
    #[prop(optional)] disable_links: bool,
    href_fn: H,
    menu_items_fn: M,
) -> impl IntoView
where
    H: Fn(FileNodePreviewFragment) -> TH + Send + Sync + 'static,
    TH: ToHref + Send + Sync + 'static,
    M: Fn(FileNodePreviewFragment) -> MV + Send + Sync + 'static,
    MV: IntoView + 'static,
{
    let href_fn = Arc::new(href_fn);
    let menu_items_fn = Arc::new(menu_items_fn);

    view! {
        <Show when=move || file_nodes.with(|nodes| nodes.is_none())>
            <div class="loading loading-spinner loading-lg block m-auto" />
        </Show>

        <Show when=move || file_nodes.with(|nodes| nodes.as_ref().is_some_and(|nodes| nodes.is_empty()))>
            <div class="file-nodes-grid-empty">"No items found"</div>
        </Show>

        <div
            class="file-nodes-grid"
            class:hidden=move || { file_nodes.with(|nodes| nodes.as_ref().is_none_or(|nodes| nodes.is_empty())) }
        >
            <For
                each=move || file_nodes.with(|nodes| nodes.clone().unwrap_or_default())
                key=|file_node| file_node.id.clone().into_inner()
                let(file_node)
            >
                <FileNodeItem
                    file_node=file_node.clone()
                    disable_dropdown=disable_dropdowns
                    disable_link=disable_links
                    href=href_fn(file_node.clone())
                    menu_items={
                        let menu_items_fn = menu_items_fn.clone();
                        move || menu_items_fn(file_node.clone())
                    }
                />
            </For>
        </div>
    }
}

#[component]
fn FileNodeItem<H>(
    file_node: FileNodePreviewFragment,
    #[prop(into)] disable_dropdown: Signal<bool>,
    disable_link: bool,
    href: H,
    #[prop(into)] menu_items: ViewFn,
) -> impl IntoView
where
    H: ToHref + Send + Sync + 'static,
{
    let file_node_name = file_node.name.clone();
    let file_node_visibility = file_node.visibility;
    let file_node_favorite = file_node.favorite.clone();

    view! {
        <div class="file-node-item">
            <A
                attr:class=format!(
                    "file-node-item-btn{}",
                    if disable_link { " cursor-default pointer-events-none" } else { "" },
                )
                href=href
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

                <div class="flex w-full items-center gap-2">
                    {file_node
                        .blob_kind
                        .as_ref()
                        .map(|blob_kind| {
                            view! {
                                <div>
                                    {match blob_kind {
                                        BlobKind::Audio => EitherOf5::C(view! { <lucide::FileMusic class="size-4" /> }),
                                        BlobKind::Document => {
                                            EitherOf5::A(view! { <lucide::FileText class="size-4" /> })
                                        }
                                        BlobKind::Image => EitherOf5::B(view! { <lucide::FileImage class="size-4" /> }),
                                        BlobKind::Text => EitherOf5::D(view! { <lucide::File class="size-4" /> }),
                                        BlobKind::Video => EitherOf5::E(view! { <lucide::FilePlay class="size-4" /> }),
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
                        {file_node.blob_file_type.map(|t| t.to_string()).unwrap_or_else(|| "Folder".to_owned()).clone()}
                    </p>
                </div>
            </A>

            <div class="pointer-events-none absolute flex gap-2 top-2 left-2">
                {match file_node_visibility {
                    FileNodeVisibility::Public => EitherOf3::A(view! { <lucide::Globe class="size-5" /> }),
                    FileNodeVisibility::Users => EitherOf3::B(view! { <lucide::UsersRound class="size-5" /> }),
                    FileNodeVisibility::Private => EitherOf3::C(view! { <lucide::UserRoundKey class="size-5" /> }),
                }}
                {file_node_favorite
                    .map(|_| {
                        view! { <lucide::StarCheck class="size-5" /> }
                    })}
            </div>

            <div class="absolute top-1 right-1">
                <Dropdown class="dropdown-end">
                    <button class="btn btn-sm btn-outline btn-square" disabled=disable_dropdown>
                        <icons::EllipsisVertical />
                    </button>

                    <DropdownContent class="mt-3">
                        <ul class="menu menu-sm">{menu_items.run()}</ul>
                    </DropdownContent>
                </Dropdown>
            </div>
        </div>
    }
}
