use cynic::QueryBuilder;
use leptos::either::{Either, EitherOf3};
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::{use_navigate, use_params};
use leptos_router::params::Params;
use uuid::Uuid;

use crate::components::*;
use crate::graphql::IdExt;
use crate::graphql::fragments::FileNodeIdFragment;
use crate::graphql::objects::{FileNodeObjectConnection, FileNodeObjectConnectionExt};
use crate::graphql::queries::{FileNodeQuery, FileNodesConnectionQuery};
use crate::graphql::variables::{FileNodeVariables, FileNodesConnectionVariables};
use crate::hooks::{use_file_manager_context, use_graphql_local_resource};
use crate::utils::OrRequestError;

#[derive(Params, PartialEq)]
struct FileNodeParams {
    id: Uuid,
}

#[component]
pub fn FileNodePage() -> impl IntoView {
    let params = use_params::<FileNodeParams>();
    let id = Memo::new(move |_| params.read().as_ref().map(|params| params.id).ok());

    move || {
        if let Some(id) = *id.read() {
            Either::Left(view! { <FileNodeById id=id /> })
        } else {
            Either::Right(NotFound)
        }
    }
}

#[component]
fn FileNodeById(id: Uuid) -> impl IntoView {
    let navigate = use_navigate();
    let navigate_for_saved_as = navigate.clone();
    let file_manager_context = use_file_manager_context();
    let file_node_resource = use_graphql_local_resource(
        move || FileNodeQuery::build(FileNodeVariables { id }),
        |response| response.data.and_then(|data| data.file_node).or_request_error(),
    );

    file_manager_context.set_on_updated_file_node(move |file_node| {
        if file_node.id.into_uuid() == id {
            file_node_resource.refetch();
        }
    });

    file_manager_context.set_on_trashed_file_node(move |file_node| {
        if file_node.id.into_uuid() == id {
            let parent_path = file_node
                .parent
                .as_ref()
                .map(|parent| format!("/f/{}", parent.id.inner()))
                .unwrap_or_else(|| "/".to_owned());

            navigate(&parent_path, Default::default());
        }
    });

    Effect::new(move |_| match file_node_resource.read().as_ref() {
        Some(Ok(file_node)) if file_node.is_folder => {
            file_manager_context
                .destination_folder
                .set(Some(file_node.clone().into()));
            file_manager_context.destination_is_valid.set(true);
        }
        _ => file_manager_context.destination_is_valid.set(false),
    });

    move || match &*file_node_resource.read() {
        Some(Ok(file_node)) => {
            let file_node_name = file_node.name.clone();
            let file_node_parents = {
                if let Some(mut current_parent) = file_node.parent.clone() {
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
                let mut title = "Home > ".to_owned();
                for parent in &file_node_parents {
                    title += &format!("{} > ", parent.name);
                }
                if let Some(Ok(file_node)) = &*file_node_resource.read() {
                    title += &file_node.name;
                }
                title
            };
            EitherOf3::A(view! {
                <Title text=title_text />

                <Breadcrumbs class="text-lg font-bold mb-2">
                    <BreadcrumbsItem href="/">"Home"</BreadcrumbsItem>

                    <For each=move || file_node_parents.clone() key=|parent| parent.id.inner().to_owned() let(parent)>
                        <BreadcrumbsItem href=format!(
                            "/f/{}",
                            parent.id.inner(),
                        )>{parent.name.clone()}</BreadcrumbsItem>
                    </For>

                    <BreadcrumbsItem href="#">{file_node_name.clone()}</BreadcrumbsItem>
                </Breadcrumbs>

                <FileNodeViewer
                    file_node=file_node.clone()
                    read_only=false
                    on_saved=move |_| file_node_resource.refetch()
                    on_saved_as={
                        let navigate = navigate_for_saved_as.clone();
                        move |saved_file_node: FileNodeIdFragment| {
                            navigate(&format!("/f/{}", saved_file_node.id.inner()), Default::default())
                        }
                    }
                    folder_viewer_fn=move |file_node| {
                        view! {
                            <FolderMenubar file_node=file_node.clone() />

                            <FolderViewer parent_id=id />
                        }
                    }
                />
            })
        }
        Some(Err(_)) => EitherOf3::B(NotFound),
        _ => EitherOf3::C(()),
    }
}

#[component]
fn FolderViewer(parent_id: Uuid) -> impl IntoView {
    let file_manager_context = use_file_manager_context();
    let file_nodes_conn: RwSignal<Option<FileNodeObjectConnection>> = RwSignal::new(None);
    let file_nodes_resource = use_graphql_local_resource(
        move || {
            FileNodesConnectionQuery::build(FileNodesConnectionVariables {
                after: file_nodes_conn.with(|conn| conn.as_ref().and_then(|conn| conn.page_info.end_cursor.clone())),
                parent_id: Some(parent_id),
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

    file_manager_context.set_on_trashed_file_node(move |file_node| {
        if file_node.id.into_uuid() != parent_id {
            file_nodes_conn.set(None);
        }
    });

    file_manager_context.set_on_updated_file_node(move |file_node| {
        if file_node.id.into_uuid() != parent_id {
            file_nodes_conn.set(None);
        }
    });

    view! {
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
