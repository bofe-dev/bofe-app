use cynic::QueryBuilder;
use leptos::prelude::*;
use leptos_meta::Title;

use crate::components::{Breadcrumbs, BreadcrumbsItem, FileNodeMenubar, FileNodesGrid};
use crate::graphql::queries::FileNodesQuery;
use crate::graphql::variables::FileNodesVariables;
use crate::hooks::use_graphql_local_resource;
use crate::layouts::UserLayout;
use crate::utils::OrRequestError;

#[component]
pub fn HomePage() -> impl IntoView {
    let file_nodes_resource = use_graphql_local_resource(
        || FileNodesQuery::build(FileNodesVariables { parent_id: None }),
        |response| Ok(response.data.or_request_error()?.file_nodes),
    );

    view! {
        <UserLayout>
            <Title text="Home" />

            <Breadcrumbs class="text-lg font-bold mb-2">
                <BreadcrumbsItem href="#">"Home"</BreadcrumbsItem>
            </Breadcrumbs>

            <FileNodeMenubar on_change=move |_| file_nodes_resource.refetch() />

            <FileNodesGrid resource=file_nodes_resource menu_items=move |_| {} />
        </UserLayout>
    }
}
