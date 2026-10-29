mod breadcrumbs;
mod dropdown;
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

use leptos::prelude::*;
use leptos_meta::Title;

use crate::constants::VISIBILITY_LABELS;
use crate::graphql::fragments::FileNodePreviewFragment;

pub use breadcrumbs::{Breadcrumbs, BreadcrumbsItem};
pub use dropdown::{Dropdown, DropdownContent, DropdownTrigger};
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
pub fn FileNodeVisibilityField(
    #[prop(optional)] file_node: Option<FileNodePreviewFragment>,
    #[prop(into)] parent: Memo<Option<FileNodePreviewFragment>>,
) -> impl IntoView {
    view! {
        <SelectField id="visibility" label="Visibility" required=true>
            <For each=move || VISIBILITY_LABELS.iter() key=|(value, _)| *value let((value, label))>
                <option
                    value=value.to_string()
                    disabled=move || parent.read().as_ref().is_some_and(|p| !p.visibility.is_allowed_for_child(*value))
                    selected=file_node.as_ref().is_some_and(|f| f.visibility == *value)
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
