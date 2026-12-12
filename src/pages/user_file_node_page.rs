use cynic::QueryBuilder;
use leptos::either::{Either, EitherOf3};
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::{hooks::use_params, params::Params};
use uuid::Uuid;

use crate::components::*;
use crate::graphql::enums::BlobFileType;
use crate::graphql::fragments::UserFileNodeFragment;
use crate::graphql::queries::{UserByUsernameFileNodeQuery, UserByUsernameFileNodesQuery};
use crate::graphql::variables::{UserByUsernameFileNodeVariables, UserByUsernameFileNodesVariables};
use crate::hooks::{use_graphql_local_resource, use_graphql_resource};
use crate::layouts::CommonLayout;
use crate::utils::{OrRequestError, UrlExt};

#[derive(Params, PartialEq)]
struct UserFileNodeParams {
    username: String,
    id: Uuid,
}

#[component]
pub fn UserFileNodePage() -> impl IntoView {
    let params = use_params::<UserFileNodeParams>();

    view! {
        <CommonLayout>
            {move || {
                if let Ok(UserFileNodeParams { username, id }) = &*params.read() {
                    Either::Left(view! { <UserFileNodeById username=username.clone() id=*id /> })
                } else {
                    Either::Right(NotFound)
                }
            }}
        </CommonLayout>
    }
}

#[component]
fn UserFileNodeById(username: String, id: Uuid) -> impl IntoView {
    let user_file_node_resource = use_graphql_resource(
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
        true,
    );

    view! {
        <Transition>
            {move || {
                match user_file_node_resource.get() {
                    Some(Ok(user)) => {
                        let username = user.username.clone();
                        let parents_username = username.clone();
                        let file_node = &user.file_node;
                        let file_node_name = file_node.name.clone();
                        let file_node_url = file_node.url.clone();
                        let file_node_file_type = file_node.file_type;
                        let file_node_for_image = file_node.clone();
                        let file_node_parents = {
                            if let Some(mut current_parent) = user.file_node.parent.clone() {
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
                            let mut title = format!("@{} > ", user.username);
                            for parent in &file_node_parents {
                                title += &format!("{} > ", parent.name);
                            }
                            if let Some(Ok(user)) = &*user_file_node_resource.read() {
                                title += &user.file_node.name;
                            }
                            title
                        };
                        EitherOf3::A(
                            view! {
                                <Title text=title_text />

                                <Breadcrumbs class="text-lg font-bold mb-2">
                                    <BreadcrumbsItem href=format!("/u/{}", &username)>"@"{username}</BreadcrumbsItem>

                                    <For
                                        each=move || file_node_parents.clone()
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

                                <UserFileNodeMenubar user=user.clone() />

                                {if file_node.is_folder {
                                    Either::Left(view! { <UserFileNodes user=user parent_id=id /> })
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

#[component]
fn UserFileNodes(user: UserFileNodeFragment, parent_id: Uuid) -> impl IntoView {
    let user_file_nodes_resource = use_graphql_local_resource(
        {
            let username = user.username.clone();
            move || {
                UserByUsernameFileNodesQuery::build(UserByUsernameFileNodesVariables {
                    username: username.clone(),
                    parent_id: Some(parent_id),
                })
            }
        },
        |response| Ok(response.data.or_request_error()?.user_by_username.file_nodes),
    );

    view! {
        <FileNodesGrid
            disable_dropdowns=false
            resource=user_file_nodes_resource
            href_fn={
                let username = user.username.clone();
                move |file_node| { format!("/u/{}/f/{}", username.clone(), file_node.id.inner()) }
            }
            menu_items_fn=move |file_node| {
                view! { <UserFileNodeMenuItems user=user.clone() file_node=file_node /> }
            }
        />
    }
}
