mod breadcrumbs;
mod country_field;
mod dropdown;
mod edit_file_node_modal;
mod email_confirmation_modal;
mod file_node_menubar;
mod file_node_viewer;
mod file_nodes_grid;
mod form_field;
mod form_provider;
mod modal;
mod move_file_node_bar;
mod password_field;
mod select_field;
mod storage_bar;
mod text_field;
mod toast_provider;
mod trash_confirmation_modal;

use leptos::prelude::*;
use leptos_meta::Title;
use strum::IntoEnumIterator;
use web_sys::FileList;

use crate::constants::VISIBILITY_LABELS;
use crate::graphql::enums::BlobFileType;
use crate::graphql::fragments::FileNodePreviewFragment;
use crate::hooks::use_file_manager_context;
use crate::icons::lucide;

pub use breadcrumbs::{Breadcrumbs, BreadcrumbsItem};
pub use country_field::CountryField;
pub use dropdown::{Dropdown, DropdownContent, DropdownTrigger};
pub use edit_file_node_modal::EditFileNodeModal;
pub use email_confirmation_modal::EmailConfirmationModal;
pub use file_node_menubar::FileNodeMenubar;
pub use file_node_viewer::{FileNodeImageViewer, FileNodeThumbnailViewer};
pub use file_nodes_grid::FileNodesGrid;
pub use form_field::FormField;
pub use form_provider::FormProvider;
pub use modal::{ConfirmationModal, Modal};
pub use move_file_node_bar::MoveFileNodeBar;
pub use password_field::PasswordField;
pub use select_field::SelectField;
pub use storage_bar::StorageBar;
pub use text_field::{TextField, TextFieldEvent};
pub use toast_provider::ToastProvider;
pub use trash_confirmation_modal::TrashConfirmationModal;

#[component]
pub fn FileNodeMenuItems(#[prop(into)] file_node: FileNodePreviewFragment) -> impl IntoView {
    let file_manager_context = use_file_manager_context();

    view! {
        <li>
            <button
                role="button"
                on:click={
                    let file_node = file_node.clone();
                    move |event| {
                        event.prevent_default();
                        file_manager_context.editing_file_node.set(Some(file_node.clone()));
                    }
                }
            >
                <lucide::SquarePen />

                "Edit"
            </button>
        </li>

        <li>
            <button
                role="button"
                on:click={
                    let file_node = file_node.clone();
                    move |event| {
                        event.prevent_default();
                        file_manager_context.moving_file_node.set(Some(file_node.clone()));
                    }
                }
            >
                <lucide::FolderOutput />

                "Move"
            </button>
        </li>

        <li>
            <button
                role="button"
                on:click=move |event| {
                    event.prevent_default();
                    file_manager_context.trashing_file_node.set(Some(file_node.clone()));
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
    #[prop(into)] parent: Signal<Option<FileNodePreviewFragment>>,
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
pub fn InputFileHidden(
    #[prop(default = BlobFileType::iter().collect::<Vec<_>>(), into)] accepted_types: Vec<BlobFileType>,
    #[prop(into)] disabled: Signal<bool>,
    #[prop(default = false)] multiple: bool,
    #[prop(into)] on_select: Callback<FileList>,
) -> impl IntoView {
    view! {
        <input
            accept=move || { accepted_types.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(",") }
            class="hidden"
            type="file"
            disabled=disabled
            multiple=multiple
            on:change:target=move |event| {
                if disabled.get_untracked() {
                    return;
                }
                if let Some(files) = event.target().files() && files.length() > 0 {
                    on_select.run(files);
                }
            }
        />
    }
}

#[component]
pub fn NotFound() -> impl IntoView {
    view! {
        <Title text="Page not found" />

        <H1>"Page not found"</H1>
    }
}
