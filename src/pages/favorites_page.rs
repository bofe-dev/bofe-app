use cynic::QueryBuilder;
use leptos::prelude::*;
use leptos_meta::Title;

use crate::components::{Breadcrumbs, BreadcrumbsItem, FileNodeMenuItems, FileNodesGrid};
use crate::graphql::queries::FavoritesQuery;
use crate::hooks::{use_file_manager_context, use_graphql_local_resource};
use crate::utils::OrRequestError;

#[component]
pub fn FavoritesPage() -> impl IntoView {
    let file_manager_context = use_file_manager_context();

    let file_nodes_resource = use_graphql_local_resource(
        || FavoritesQuery::build(()),
        |response| {
            Ok(response
                .data
                .or_request_error()?
                .favorites
                .into_iter()
                .map(|favorite| favorite.file_node)
                .collect())
        },
    );

    file_manager_context.set_on_refresh_file_nodes(move || {
        file_nodes_resource.refetch();
    });

    file_manager_context.set_on_trashed_file_node(move |_| {
        file_nodes_resource.refetch();
    });

    file_manager_context.set_on_updated_file_node(move |_| {
        file_nodes_resource.refetch();
    });

    Effect::new(move |_| {
        file_manager_context.destination_folder.set(None);
        file_manager_context.destination_is_valid.set(true);
    });

    view! {
        <Title text="Favorites" />

        <Breadcrumbs class="text-lg font-bold mb-2">
            <BreadcrumbsItem href="#">"Favorites"</BreadcrumbsItem>
        </Breadcrumbs>

        <FileNodesGrid
            file_nodes=move || {
                file_nodes_resource.with(|result| result.as_ref().and_then(|result| result.clone().ok()))
            }
            disable_dropdowns=move || file_manager_context.disable_actions()
            href_fn=move |file_node| format!("/f/{}", file_node.id.inner())
            menu_items_fn=move |file_node| {
                view! { <FileNodeMenuItems file_node=file_node /> }
            }
        />
    }
}
