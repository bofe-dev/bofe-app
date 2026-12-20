mod breadcrumbs;
mod country_field;
mod deep_link_handler;
mod dropdown;
mod edit_file_node_modal;
mod email_confirmation_modal;
mod external_link;
mod file_node_menu_items;
mod file_node_menubar;
mod file_node_viewer;
mod file_nodes_grid;
mod form_field;
mod form_provider;
mod modal;
mod move_file_node_bar;
mod otp_field;
mod password_field;
mod select_field;
mod storage_bar;
mod text_field;
mod toast_provider;
mod trash_confirmation_modal;

use leptos::either::EitherOf4;
use leptos::prelude::*;
use leptos_meta::Title;
use strum::IntoEnumIterator;
use web_sys::FileList;

use crate::constants::{COPYRIGHT, PRIVACY_URL, TERMS_URL};
use crate::graphql::enums::BlobFileType;
use crate::graphql::fragments::FileNodePreviewFragment;
use crate::icons::{BofeIcon, lucide};
use crate::{constants::VISIBILITY_LABELS, enums::AlertType};

pub use breadcrumbs::{Breadcrumbs, BreadcrumbsItem};
pub use country_field::CountryField;
pub use deep_link_handler::DeepLinkHandler;
pub use dropdown::{Dropdown, DropdownContent, DropdownTrigger};
pub use edit_file_node_modal::EditFileNodeModal;
pub use email_confirmation_modal::EmailConfirmationModal;
pub use external_link::ExternalLink;
pub use file_node_menu_items::{FileNodeMenuItems, UserFileNodeMenuItems};
pub use file_node_menubar::{FileNodeMenubar, UserFileNodeMenubar};
pub use file_node_viewer::{FileNodeThumbnailViewer, FileNodeViewer};
pub use file_nodes_grid::FileNodesGrid;
pub use form_field::FormField;
pub use form_provider::FormProvider;
pub use modal::{ConfirmationModal, Modal};
pub use move_file_node_bar::MoveFileNodeBar;
pub use otp_field::OtpField;
pub use password_field::PasswordField;
pub use select_field::SelectField;
pub use storage_bar::StorageBar;
pub use text_field::{TextField, TextFieldEvent};
pub use toast_provider::ToastProvider;
pub use trash_confirmation_modal::TrashConfirmationModal;

#[component]
pub fn AboutModal(is_open: RwSignal<bool>) -> impl IntoView {
    view! {
        <Modal class="flex flex-col gap-4 items-center" is_open=is_open>
            <div>
                <BofeIcon class="h-24 w-auto" />

                <div class="font-bold text-2xl text-center mt-1">"Bofe"</div>
            </div>

            <div class="text-center text-sm opacity-75">
                <p>"Version: "{env!("CARGO_PKG_VERSION")}</p>
            </div>

            <div>
                <ExternalLink href=TERMS_URL>"Terms of Service"</ExternalLink>

                <span class="opacity-50">" | "</span>

                <ExternalLink href=PRIVACY_URL>"Privacy Policy"</ExternalLink>

                <span class="opacity-50">" | "</span>

                <ExternalLink href=env!("CARGO_PKG_REPOSITORY")>"Source code"</ExternalLink>
            </div>

            <div class="opacity-75">{COPYRIGHT}</div>
        </Modal>
    }
}

#[component]
pub fn Alert(
    #[prop(default = AlertType::Info)] alert_type: AlertType,
    #[prop(optional)] class: &'static str,
    children: Children,
) -> impl IntoView {
    view! {
        <div class=format!("alert alert-{alert_type} {class}") role="alert">
            {match alert_type {
                AlertType::Error => EitherOf4::A(lucide::CircleX),
                AlertType::Info => EitherOf4::B(view! { <lucide::Info /> }),
                AlertType::Success => EitherOf4::C(lucide::CircleCheck),
                AlertType::Warning => EitherOf4::D(lucide::CircleAlert),
            }}

            <div class="w-full">{children()}</div>
        </div>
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
pub fn Menubar(#[prop(optional)] class: &'static str, children: Children) -> impl IntoView {
    view! {
        <ul class=format!("menu menu-horizontal menubar {class}") role="menu">
            {children()}
        </ul>
    }
}

#[component]
pub fn NotFound() -> impl IntoView {
    view! {
        <Title text="Page not found" />

        <H1>"Page not found"</H1>
    }
}
