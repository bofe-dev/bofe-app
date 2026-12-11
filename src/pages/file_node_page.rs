use cynic::QueryBuilder;
use leptos::either::{Either, EitherOf3};
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::{use_navigate, use_params};
use leptos_router::params::Params;
use uuid::Uuid;

use crate::components::*;
use crate::graphql::IdExt;
use crate::graphql::enums::BlobFileType;
use crate::graphql::queries::{FileNodeQuery, FileNodesQuery};
use crate::graphql::variables::{FileNodeVariables, FileNodesVariables};
use crate::hooks::{use_file_manager_context, use_graphql_local_resource};
use crate::utils::{OrRequestError, UrlExt};

#[derive(Params, PartialEq)]
struct FileNodeParams {
    id: Uuid,
}

#[component]
pub fn FileNodePage() -> impl IntoView {
    let params = use_params::<FileNodeParams>();
    let id = Memo::new(move |_| params.read().as_ref().map(|params| params.id).ok());

    move || {
        if let Some(id) = *id.read() {
            Either::Left(view! { <FileNodeById id=id /> })
        } else {
            Either::Right(NotFound)
        }
    }
}

#[component]
fn FileNodeById(id: Uuid) -> impl IntoView {
    let navigate = use_navigate();
    let file_manager_context = use_file_manager_context();
    let file_node_resource = use_graphql_local_resource(
        move || FileNodeQuery::build(FileNodeVariables { id }),
        |response| response.data.and_then(|data| data.file_node).or_request_error(),
    );
    let file_nodes_resource = use_graphql_local_resource(
        move || FileNodesQuery::build(FileNodesVariables { parent_id: Some(id) }),
        |response| response.data.map(|data| data.file_nodes).or_request_error(),
    );

    Effect::new(move |_| match file_node_resource.read().as_ref() {
        Some(Ok(file_node)) if file_node.is_folder => {
            file_manager_context
                .destination_folder
                .set(Some(file_node.clone().into()));
            file_manager_context.destination_is_valid.set(true);
        }
        _ => file_manager_context.destination_is_valid.set(false),
    });

    Effect::new(move || {
        let Some(edited_file_node) = &*file_manager_context.edited_file_node.read() else {
            return;
        };

        if edited_file_node.id.into_uuid() == id {
            file_node_resource.refetch();
        } else {
            file_nodes_resource.refetch();
        }
    });

    Effect::new(move || {
        if file_manager_context.moved_file_node.read().is_some() {
            file_nodes_resource.refetch();
        };
    });

    Effect::new(move || {
        let Some(trashed_file_node) = &*file_manager_context.trashed_file_node.read() else {
            return;
        };

        if trashed_file_node.id.into_uuid() == id {
            let parent_path = trashed_file_node
                .parent
                .as_ref()
                .map(|parent| format!("/f/{}", parent.id.inner()))
                .unwrap_or_else(|| "/".to_owned());

            navigate(&parent_path, Default::default());
        } else {
            file_nodes_resource.refetch();
        }
    });

    view! {
        <Transition>
            {move || {
                match &*file_node_resource.read() {
                    Some(Ok(file_node)) => {
                        let file_node_name = file_node.name.clone();
                        let file_node_url = file_node.url.clone();
                        let file_node_file_type = file_node.file_type;
                        let file_node_for_image = file_node.clone();
                        let file_node_parents = {
                            if let Some(mut current_parent) = file_node.parent.clone() {
                                let mut parents = vec![current_parent.clone()];
                                while let Some(parent) = current_parent.parent {
                                    parents.insert(0, *parent.clone());
                                    current_parent = *parent;
                                }
                                parents
                            } else {
                                vec![]
                            }
                        };
                        let title_text = {
                            let mut title = "Home > ".to_owned();
                            for parent in &file_node_parents {
                                title += &format!("{} > ", parent.name);
                            }
                            if let Some(Ok(file_node)) = &*file_node_resource.read() {
                                title += &file_node.name;
                            }
                            title
                        };
                        EitherOf3::A(

                            view! {
                                <Title text=title_text />

                                <Breadcrumbs class="text-lg font-bold mb-2">
                                    <BreadcrumbsItem href="/">"Home"</BreadcrumbsItem>

                                    <For
                                        each=move || file_node_parents.clone()
                                        key=|parent| parent.id.inner().to_owned()
                                        let(parent)
                                    >
                                        <BreadcrumbsItem href=format!(
                                            "/f/{}",
                                            parent.id.inner(),
                                        )>{parent.name.clone()}</BreadcrumbsItem>
                                    </For>

                                    <BreadcrumbsItem href="#">{file_node_name.clone()}</BreadcrumbsItem>
                                </Breadcrumbs>

                                <FileNodeMenubar
                                    resource=file_node_resource
                                    on_change=move |_| {
                                        file_nodes_resource.refetch();
                                    }
                                />

                                {if file_node.is_folder {
                                    Either::Left(
                                        view! {
                                            <FileNodesGrid
                                                resource=file_nodes_resource
                                                disable_dropdowns={
                                                    let file_manager_context = file_manager_context.clone();
                                                    move || file_manager_context.disable_actions()
                                                }
                                                href_fn=move |file_node| format!("/f/{}", file_node.id.inner())
                                                menu_items_fn=move |file_node| {
                                                    view! { <FileNodeMenuItems file_node=file_node /> }
                                                }
                                            />
                                        },
                                    )
                                } else {
                                    let file_node_url = file_node_url.unwrap();
                                    Either::Right(
                                        view! {
                                            <div class="mt-4">
                                                {match file_node_file_type.unwrap() {
                                                    BlobFileType::ApplicationPdf | BlobFileType::TextPlain => {
                                                        EitherOf3::A(
                                                            view! {
                                                                <embed
                                                                    class="file-viewer-embed"
                                                                    src=file_node_url.with_app_token().to_string()
                                                                    type=file_node_file_type.unwrap().to_string()
                                                                />
                                                            },
                                                        )
                                                    }
                                                    BlobFileType::ImageApng
                                                    | BlobFileType::ImageAvif
                                                    | BlobFileType::ImageBmp
                                                    | BlobFileType::ImageGif
                                                    | BlobFileType::ImageIco
                                                    | BlobFileType::ImageJpeg
                                                    | BlobFileType::ImagePng
                                                    | BlobFileType::ImageSvgXml
                                                    | BlobFileType::ImageWebp => {
                                                        EitherOf3::B(
                                                            view! {
                                                                <FileNodeImageViewer
                                                                    class="file-viewer-media"
                                                                    file_node=file_node_for_image.clone()
                                                                />
                                                            },
                                                        )
                                                    }
                                                    BlobFileType::VideoMp4
                                                    | BlobFileType::VideoOgg
                                                    | BlobFileType::VideoWebm => {
                                                        EitherOf3::C(
                                                            view! {
                                                                <video
                                                                    class="file-viewer-media"
                                                                    src=file_node_url.with_app_token().to_string()
                                                                    controls=true
                                                                />
                                                            },
                                                        )
                                                    }
                                                }}
                                            </div>
                                        },
                                    )
                                }}
                            },
                        )
                    }
                    Some(Err(_)) => EitherOf3::B(NotFound),
                    _ => EitherOf3::C(()),
                }
            }}
        </Transition>
    }
}
