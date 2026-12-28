use cynic::QueryBuilder;
use leptos::either::{Either, EitherOf3};
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::{hooks::use_params, params::Params};

use crate::components::{Breadcrumbs, BreadcrumbsItem, FileNodesGrid, NotFound, UserFileNodeMenuItems};
use crate::graphql::queries::{UserByUsernameFileNodesQuery, UserByUsernameQuery};
use crate::graphql::variables::{UserByUsernameFileNodesVariables, UserVariables};
use crate::hooks::{use_graphql_local_resource, use_graphql_resource};
use crate::layouts::CommonLayout;
use crate::utils::OrRequestError;

#[derive(Params, PartialEq)]
struct UserParams {
    username: String,
}

#[component]
pub fn UserPage() -> impl IntoView {
    let params = use_params::<UserParams>();

    view! {
        <CommonLayout>
            {move || {
                if let Ok(UserParams { username }) = &*params.read() {
                    Either::Left(view! { <UserByUsername username=username.clone() /> })
                } else {
                    Either::Right(NotFound)
                }
            }}
        </CommonLayout>
    }
}

#[component]
fn UserByUsername(username: String) -> impl IntoView {
    let user_resource = use_graphql_resource(
        {
            let username = username.clone();
            move || {
                UserByUsernameQuery::build(UserVariables {
                    username: username.clone(),
                })
            }
        },
        |response| Ok(response.data.or_request_error()?.user_by_username),
        true,
    );
    let user_file_nodes_resource = use_graphql_local_resource(
        {
            let username = username.clone();
            move || {
                UserByUsernameFileNodesQuery::build(UserByUsernameFileNodesVariables {
                    username: username.clone(),
                    parent_id: None,
                })
            }
        },
        |response| Ok(response.data.or_request_error()?.user_by_username.file_nodes),
    );

    view! {
        <Transition>
            {move || {
                match user_resource.get() {
                    Some(Ok(user)) => {
                        let title_text = format!("@{}", user.username);
                        EitherOf3::A(
                            view! {
                                <Title text=title_text.clone() />

                                <Breadcrumbs class="text-lg font-bold mb-2">
                                    <BreadcrumbsItem href="#">{title_text}</BreadcrumbsItem>
                                </Breadcrumbs>

                                <FileNodesGrid
                                    file_nodes=move || {
                                        user_file_nodes_resource
                                            .with(|result| result.as_ref().and_then(|result| result.clone().ok()))
                                    }
                                    disable_dropdowns=false
                                    href_fn={
                                        let username = user.username.clone();
                                        move |file_node| { format!("/u/{}/f/{}", username, file_node.id.inner()) }
                                    }
                                    menu_items_fn=move |file_node| {
                                        view! {
                                            <UserFileNodeMenuItems
                                                user=user.clone()
                                                file_node=file_node
                                                on_update=move |_| {
                                                    user_file_nodes_resource.refetch();
                                                }
                                            />
                                        }
                                    }
                                />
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
