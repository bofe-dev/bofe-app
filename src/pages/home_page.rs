use cynic::QueryBuilder;
use leptos::prelude::*;
use leptos_meta::Title;

use crate::components::{Breadcrumbs, BreadcrumbsItem, FileNodeMenuItems, FileNodeMenubar, FileNodesGrid};
use crate::graphql::queries::FileNodesQuery;
use crate::graphql::variables::FileNodesVariables;
use crate::hooks::{use_file_manager_context, use_graphql_local_resource};
use crate::utils::OrRequestError;

#[component]
pub fn HomePage() -> impl IntoView {
    let file_manager_context = use_file_manager_context();

    let file_nodes_resource = use_graphql_local_resource(
        || FileNodesQuery::build(FileNodesVariables { parent_id: None }),
        |response| Ok(response.data.or_request_error()?.file_nodes),
    );

    Effect::new(move |_| {
        file_manager_context.destination_folder.set(None);
        file_manager_context.destination_is_valid.set(true);
    });

    Effect::new(move |_| {
        if file_manager_context.edited_file_node.read().is_some()
            || file_manager_context.moved_file_node.read().is_some()
            || file_manager_context.trashed_file_node.read().is_some()
            || !file_manager_context.created_file_nodes.read().is_empty()
        {
            file_nodes_resource.refetch();
        }
    });

    view! {
        <Title text="Home" />

        <Breadcrumbs class="text-lg font-bold mb-2">
            <BreadcrumbsItem href="#">"Home"</BreadcrumbsItem>
        </Breadcrumbs>

        <FileNodeMenubar />

        <FileNodesGrid
            resource=file_nodes_resource
            disable_dropdowns=move || file_manager_context.disable_actions()
            href_fn=move |file_node| format!("/f/{}", file_node.id.inner())
            menu_items_fn=move |file_node| {
                view! { <FileNodeMenuItems file_node=file_node /> }
            }
        />
    }
}
