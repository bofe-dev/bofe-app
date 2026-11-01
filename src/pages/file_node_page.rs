use cynic::QueryBuilder;
use leptos::either::{Either, EitherOf3};
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_params;
use leptos_router::params::Params;
use uuid::Uuid;

use crate::components::{
    Breadcrumbs, BreadcrumbsItem, FileNodeImageViewer, FileNodeMenuItems, FileNodeMenubar, FileNodesGrid, NotFound,
    TrashConfirmationModal,
};
use crate::graphql::enums::BlobFileType;
use crate::graphql::queries::{FileNodeQuery, FileNodesQuery};
use crate::graphql::variables::{FileNodeVariables, FileNodesVariables};
use crate::hooks::use_graphql_local_resource;
use crate::layouts::UserLayout;
use crate::utils::OrRequestError;

#[derive(Params, PartialEq)]
struct FileNodeParams {
    id: Uuid,
}

#[component]
pub fn FileNodePage() -> impl IntoView {
    let params = use_params::<FileNodeParams>();
    let id = Memo::new(move |_| params.read().as_ref().map(|params| params.id).ok());

    view! {
        <UserLayout>
            {move || {
                if let Some(id) = *id.read() {
                    Either::Left(view! { <FileNodeById id=id /> })
                } else {
                    Either::Right(NotFound)
                }
            }}
        </UserLayout>
    }
}

#[component]
fn FileNodeById(id: Uuid) -> impl IntoView {
    let file_node_resource = use_graphql_local_resource(
        move || FileNodeQuery::build(FileNodeVariables { id }),
        |response| response.data.and_then(|data| data.file_node).or_request_error(),
    );
    let file_nodes_resource = use_graphql_local_resource(
        move || FileNodesQuery::build(FileNodesVariables { parent_id: Some(id) }),
        |response| response.data.map(|data| data.file_nodes).or_request_error(),
    );
    let file_node_parents = Memo::new(move |_| {
        let Some(Ok(file_node)) = &*file_node_resource.read() else {
            return vec![];
        };

        let Some(mut current_parent) = file_node.parent.clone() else {
            return vec![];
        };

        let mut parents = vec![current_parent.clone()];

        while let Some(parent) = current_parent.parent {
            parents.insert(0, *parent.clone());
            current_parent = *parent;
        }

        parents
    });
    let title_text = Memo::new(move |_| {
        let mut title = "Home > ".to_owned();

        for parent in file_node_parents.read().iter() {
            title += &format!("{} > ", parent.name);
        }

        if let Some(Ok(file_node)) = &*file_node_resource.read() {
            title += &file_node.name;
        }

        title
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
                        EitherOf3::A(
                            view! {
                                <Title text=title_text />

                                <Breadcrumbs class="text-lg font-bold mb-2">
                                    <BreadcrumbsItem href="/">"Home"</BreadcrumbsItem>

                                    <For
                                        each=move || file_node_parents.get()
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
                                    let editing_file_node = RwSignal::new(None);
                                    let trashing_file_node = RwSignal::new(None);
                                    Either::Left(
                                        view! {
                                            <FileNodesGrid
                                                resource=file_nodes_resource
                                                menu_items=move |file_node| {
                                                    view! {
                                                        <FileNodeMenuItems
                                                            on_click_edit={
                                                                let file_node = file_node.clone();
                                                                move |_| editing_file_node.set(Some(file_node.clone()))
                                                            }
                                                            on_click_trash=move |_| {
                                                                trashing_file_node.set(Some(file_node.clone()))
                                                            }
                                                        />
                                                    }
                                                }
                                            />

                                            <TrashConfirmationModal
                                                file_node=trashing_file_node
                                                on_success=move |_| {
                                                    file_nodes_resource.refetch();
                                                }
                                            />
                                        },
                                    )
                                } else {
                                    Either::Right(
                                        view! {
                                            <div class="mt-4">
                                                {match file_node_file_type.unwrap() {
                                                    BlobFileType::ApplicationPdf | BlobFileType::TextPlain => {
                                                        EitherOf3::A(
                                                            view! {
                                                                <embed
                                                                    class="file-viewer-embed"
                                                                    src=file_node_url.as_ref().unwrap().to_string()
                                                                    type=file_node_file_type.unwrap().to_string()
                                                                />
                                                            },
                                                        )
                                                    }
                                                    BlobFileType::ImageGif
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
                                                                    src=file_node_url.as_ref().unwrap().to_string()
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
