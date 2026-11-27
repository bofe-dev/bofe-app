use cynic::QueryBuilder;
use leptos::either::{Either, EitherOf3};
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::{hooks::use_params, params::Params};
use uuid::Uuid;

use crate::components::*;
use crate::graphql::enums::BlobFileType;
use crate::graphql::queries::{UserByUsernameFileNodeQuery, UserByUsernameFileNodesQuery};
use crate::graphql::variables::{UserByUsernameFileNodeVariables, UserByUsernameFileNodesVariables};
use crate::hooks::use_graphql_local_resource;
use crate::layouts::CommonLayout;
use crate::utils::OrRequestError;

#[derive(Params, PartialEq)]
struct UserFileNodeParams {
    username: String,
    id: Uuid,
}

#[component]
pub fn UserFileNodePage() -> impl IntoView {
    let params = use_params::<UserFileNodeParams>();
    let route = Memo::new(move |_| {
        params
            .read()
            .as_ref()
            .map(|params| (params.username.clone(), params.id))
            .ok()
    });

    view! {
        <CommonLayout>
            {move || {
                if let Some((username, id)) = route.read().clone() {
                    Either::Left(view! { <UserFileNodeById username id /> })
                } else {
                    Either::Right(NotFound)
                }
            }}
        </CommonLayout>
    }
}

#[component]
fn UserFileNodeById(username: String, id: Uuid) -> impl IntoView {
    let user_resource = use_graphql_local_resource(
        {
            let username = username.clone();
            move || {
                UserByUsernameFileNodeQuery::build(UserByUsernameFileNodeVariables {
                    username: username.clone(),
                    id,
                })
            }
        },
        |response| Ok(response.data.or_request_error()?.user_by_username),
    );
    let file_nodes_resource = use_graphql_local_resource(
        {
            let username = username.clone();
            move || {
                UserByUsernameFileNodesQuery::build(UserByUsernameFileNodesVariables {
                    username: username.clone(),
                    parent_id: Some(id),
                })
            }
        },
        |response| Ok(response.data.or_request_error()?.user_by_username.file_nodes),
    );

    let file_node_parents = Memo::new(move |_| {
        let Some(Ok(user)) = &*user_resource.read() else {
            return vec![];
        };

        let Some(mut current_parent) = user.file_node.parent.clone() else {
            return vec![];
        };

        let mut parents = vec![current_parent.clone()];

        while let Some(parent) = current_parent.parent {
            parents.insert(0, *parent.clone());
            current_parent = *parent;
        }

        parents
    });

    let title_text = Memo::new({
        let username = username.clone();
        move |_| {
            let mut title = format!("@{} > ", username);

            for parent in file_node_parents.read().iter() {
                title += &format!("{} > ", parent.name);
            }

            if let Some(Ok(user)) = &*user_resource.read() {
                title += &user.file_node.name;
            }

            title
        }
    });

    view! {
        <Transition>
            {move || {
                match user_resource.get() {
                    Some(Ok(user)) => {
                        let username = user.username.clone();
                        let parents_username = username.clone();
                        let href_username = username.clone();
                        let file_node = &user.file_node;
                        let file_node_name = file_node.name.clone();
                        let file_node_url = file_node.url.clone();
                        let file_node_file_type = file_node.file_type;
                        let file_node_for_image = file_node.clone();
                        EitherOf3::A(
                            view! {
                                <Title text=title_text />

                                <Breadcrumbs class="text-lg font-bold mb-2">
                                    <BreadcrumbsItem href=format!("/u/{}", &username)>"@"{username}</BreadcrumbsItem>

                                    <For
                                        each=move || file_node_parents.get()
                                        key=|parent| parent.id.inner().to_owned()
                                        let(parent)
                                    >
                                        <BreadcrumbsItem href=format!(
                                            "/u/{}/f/{}",
                                            &parents_username,
                                            parent.id.inner(),
                                        )>{parent.name.clone()}</BreadcrumbsItem>
                                    </For>

                                    <BreadcrumbsItem href="#">{file_node_name.clone()}</BreadcrumbsItem>
                                </Breadcrumbs>

                                {if file_node.is_folder {
                                    Either::Left(
                                        view! {
                                            <FileNodesGrid
                                                disable_dropdowns=false
                                                resource=file_nodes_resource
                                                href_fn=move |file_node| {
                                                    format!("/u/{}/f/{}", href_username, file_node.id.inner())
                                                }
                                                menu_items_fn=move |file_node| {
                                                    view! {
                                                        <UserFileNodeMenuItems user=user.clone() file_node=file_node />
                                                    }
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
