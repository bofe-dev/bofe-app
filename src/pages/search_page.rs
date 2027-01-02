use cynic::QueryBuilder;
use leptos::either::Either;
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_use_signal_debounce_throttle::signal_debounced;

use bofe_components::{Menubar, icons};

use crate::components::{Breadcrumbs, BreadcrumbsItem, FileNodeMenuItems, FileNodesGrid};
use crate::graphql::queries::SearchFileNodesQuery;
use crate::graphql::variables::SearchFileNodesVariables;
use crate::hooks::{use_file_manager_context, use_graphql_local_resource};
use crate::utils::OrRequestError;

#[component]
pub fn SearchPage() -> impl IntoView {
    let file_manager_context = use_file_manager_context();

    let query = RwSignal::new("".to_owned());
    let query_debounced: Signal<String> = signal_debounced(query, 500.0);

    Effect::new(move || {
        file_manager_context.moving_file_node.set(None);
        file_manager_context.destination_folder.set(None);
        file_manager_context.destination_is_valid.set(false);
    });

    view! {
        <Title text="Search" />

        <Breadcrumbs class="text-lg font-bold mb-2">
            <BreadcrumbsItem href="#">"Search"</BreadcrumbsItem>
        </Breadcrumbs>

        <Menubar>
            <li class="w-81.25 max-w-full" role="menuitem">
                <label class="input">
                    <input
                        type="search"
                        required
                        placeholder="Search"
                        on:input:target=move |event| {
                            query.set(event.target().value().trim().to_owned());
                        }
                    />

                    <icons::Search class="h-[1em] opacity-50" />
                </label>
            </li>
        </Menubar>

        {move || {
            let query = query_debounced.read().trim().to_owned();
            if query.len() > 2 {
                Either::Left(

                    view! { <SearchFileNodes query=query /> },
                )
            } else {
                Either::Right(
                    view! {
                        <div class="file-nodes-grid-empty">"Start typing at least 3 characters to start search"</div>
                    },
                )
            }
        }}
    }
}

#[component]
fn SearchFileNodes(query: String) -> impl IntoView {
    let file_manager_context = use_file_manager_context();

    let file_nodes_resource = use_graphql_local_resource(
        move || SearchFileNodesQuery::build(SearchFileNodesVariables { query: query.clone() }),
        |response| Ok(response.data.or_request_error()?.search_file_nodes),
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

    view! {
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
