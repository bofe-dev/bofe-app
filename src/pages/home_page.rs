use cynic::QueryBuilder;
use leptos::prelude::*;
use leptos_meta::Title;

use crate::components::*;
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
    let editing_file_node = RwSignal::new(None);
    let trashing_file_node = RwSignal::new(None);

    view! {
        <UserLayout>
            <Title text="Home" />

            <Breadcrumbs class="text-lg font-bold mb-2">
                <BreadcrumbsItem href="#">"Home"</BreadcrumbsItem>
            </Breadcrumbs>

            <FileNodeMenubar on_change=move |_| file_nodes_resource.refetch() />

            <FileNodesGrid
                resource=file_nodes_resource
                menu_items=move |file_node| {
                    view! {
                        <FileNodeMenuItems
                            on_click_edit={
                                let file_node = file_node.clone();
                                move |_| editing_file_node.set(Some(file_node.clone()))
                            }
                            on_click_trash=move |_| trashing_file_node.set(Some(file_node.clone()))
                        />
                    }
                }
            />

            <EditFileNodeModal
                file_node=editing_file_node
                on_success=move |_| {
                    file_nodes_resource.refetch();
                }
            />

            <TrashConfirmationModal
                file_node=trashing_file_node
                on_success=move |_| {
                    file_nodes_resource.refetch();
                }
            />
        </UserLayout>
    }
}
