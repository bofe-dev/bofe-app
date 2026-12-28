use cynic::QueryBuilder;
use leptos::prelude::*;
use leptos_meta::Title;

use crate::components::{Breadcrumbs, BreadcrumbsItem, FileNodeMenuItems, FileNodeMenubar, FileNodesGrid};
use crate::graphql::objects::{FileNodeObjectConnection, FileNodeObjectConnectionExt};
use crate::graphql::queries::FileNodesConnectionQuery;
use crate::graphql::variables::FileNodesConnectionVariables;
use crate::hooks::{use_file_manager_context, use_graphql_local_resource};
use crate::utils::OrRequestError;

#[component]
pub fn HomePage() -> impl IntoView {
    let file_manager_context = use_file_manager_context();
    let file_nodes_conn: RwSignal<Option<FileNodeObjectConnection>> = RwSignal::new(None);
    let file_nodes_resource = use_graphql_local_resource(
        move || {
            FileNodesConnectionQuery::build(FileNodesConnectionVariables {
                after: file_nodes_conn.with(|conn| conn.as_ref().and_then(|conn| conn.page_info.end_cursor.clone())),
                parent_id: None,
            })
        },
        |response| Ok(response.data.or_request_error()?.file_nodes_connection),
    );
    let file_nodes = Memo::new(move |_| file_nodes_conn.with(|conn| conn.as_ref().map(|conn| conn.nodes.clone())));

    Effect::watch(
        move || file_nodes_resource.get(),
        move |resource, _, _| {
            if let Some(Ok(next_conn)) = resource {
                file_nodes_conn.extend_unique(next_conn);
            }
        },
        false,
    );

    file_manager_context.set_on_refresh_file_nodes(move || {
        file_nodes_conn.set(None);
    });

    file_manager_context.set_on_trashed_file_node(move |_| {
        file_nodes_conn.set(None);
    });

    file_manager_context.set_on_updated_file_node(move |_| {
        file_nodes_conn.set(None);
    });

    Effect::new(move |_| {
        file_manager_context.destination_folder.set(None);
        file_manager_context.destination_is_valid.set(true);
    });

    view! {
        <Title text="Home" />

        <Breadcrumbs class="text-lg font-bold mb-2">
            <BreadcrumbsItem href="#">"Home"</BreadcrumbsItem>
        </Breadcrumbs>

        <FileNodeMenubar />

        <FileNodesGrid
            file_nodes=file_nodes
            disable_dropdowns=move || file_manager_context.disable_actions()
            href_fn=move |file_node| format!("/f/{}", file_node.id.inner())
            menu_items_fn=move |file_node| {
                view! { <FileNodeMenuItems file_node=file_node /> }
            }
        />
    }
}
