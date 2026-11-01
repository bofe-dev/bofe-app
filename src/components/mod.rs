mod breadcrumbs;
mod dropdown;
mod edit_file_node_modal;
mod file_node_menubar;
mod file_node_viewer;
mod file_nodes_grid;
mod form_field;
mod form_provider;
mod modal;
mod password_field;
mod select_field;
mod text_field;
mod toast_provider;

use cynic::{GraphQlResponse, MutationBuilder};
use leptos::prelude::*;
use leptos_meta::Title;
use web_sys::MouseEvent;

use crate::graphql::IdExt;
use crate::graphql::fragments::FileNodePreviewFragment;
use crate::graphql::mutations::MoveFileNodeToTrashMutation;
use crate::graphql::variables::FileNodeVariables;
use crate::hooks::use_graphql_action;
use crate::icons::lucide;
use crate::{constants::VISIBILITY_LABELS, hooks::use_toast_context};

pub use breadcrumbs::{Breadcrumbs, BreadcrumbsItem};
pub use dropdown::{Dropdown, DropdownContent, DropdownTrigger};
pub use edit_file_node_modal::EditFileNodeModal;
pub use file_node_menubar::FileNodeMenubar;
pub use file_node_viewer::{FileNodeImageViewer, FileNodeThumbnailViewer};
pub use file_nodes_grid::FileNodesGrid;
pub use form_field::FormField;
pub use form_provider::FormProvider;
pub use modal::{ConfirmationModal, Modal};
pub use password_field::PasswordField;
pub use select_field::SelectField;
pub use text_field::TextField;
pub use toast_provider::ToastProvider;

#[component]
pub fn FileNodeMenuItems(
    #[prop(into)] on_click_edit: Callback<MouseEvent>,
    #[prop(into)] on_click_trash: Callback<MouseEvent>,
) -> impl IntoView {
    view! {
        <li>
            <button
                role="button"
                on:click=move |event| {
                    event.prevent_default();
                    on_click_edit.run(event);
                }
            >
                <lucide::SquarePen />

                "Edit"
            </button>
        </li>

        <li>
            <button
                role="button"
                on:click=move |event| {
                    event.prevent_default();
                    on_click_trash.run(event);
                }
            >
                <lucide::Trash />

                "Move to trash"
            </button>
        </li>
    }
}

#[component]
pub fn FileNodeVisibilityField(
    #[prop(into, optional)] file_node: Signal<Option<FileNodePreviewFragment>>,
    #[prop(into, optional_no_strip)] parent: Signal<Option<FileNodePreviewFragment>>,
) -> impl IntoView {
    view! {
        <SelectField id="visibility" label="Visibility" required=true>
            <For each=move || VISIBILITY_LABELS.iter() key=|(value, _)| *value let((value, label))>
                <option
                    value=value.to_string()
                    disabled=move || {
                        parent.with(|p| p.as_ref().is_some_and(|p| !p.visibility.is_allowed_for_child(*value)))
                    }
                    selected=move || file_node.with(|f| f.as_ref().is_some_and(|f| f.visibility == *value))
                >
                    {label.to_owned()}
                </option>
            </For>
        </SelectField>
    }
}

#[component]
pub fn H1(children: Children) -> impl IntoView {
    view! { <h1 class="h1">{children()}</h1> }
}

#[component]
pub fn H2(children: Children) -> impl IntoView {
    view! { <h2 class="h2">{children()}</h2> }
}

#[component]
pub fn NotFound() -> impl IntoView {
    view! {
        <Title text="Page not found" />

        <H1>"Page not found"</H1>
    }
}

#[component]
pub fn TrashConfirmationModal(
    file_node: RwSignal<Option<FileNodePreviewFragment>>,
    #[prop(into)] on_success: Callback<()>,
) -> impl IntoView {
    let toast_context = use_toast_context();
    let is_open = RwSignal::new(false);
    let action = use_graphql_action(MoveFileNodeToTrashMutation::build);
    let action_value = action.value();

    Effect::new(move || {
        is_open.set(file_node.read().is_some());
    });

    Effect::new(move || {
        if let Some(Ok(value)) = &*action_value.read() {
            match value {
                GraphQlResponse { data: Some(_), .. } => {
                    on_success.run(());
                    toast_context.success("Moved to trash successfully");
                    file_node.set(None);
                }
                GraphQlResponse {
                    errors: Some(error), ..
                } => {
                    toast_context.error(
                        error
                            .first()
                            .map_or_else(|| "Failed to move to trash".to_owned(), |e| e.message.clone()),
                    );
                }
                _ => {}
            }
        }
    });

    view! {
        <ConfirmationModal
            is_open=is_open
            on_accept=move |_| {
                if let Some(file_node) = &*file_node.read_untracked() {
                    action
                        .dispatch(FileNodeVariables {
                            id: file_node.id.into_uuid(),
                        });
                }
            }
        >
            "Are you sure you want to move this file node to the trash?"
        </ConfirmationModal>
    }
}
