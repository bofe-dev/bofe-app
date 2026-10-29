mod dropdown;
mod form_field;
mod form_provider;
mod modal;
mod password_field;
mod select_field;
mod text_field;
mod toast_provider;

use leptos::prelude::*;

pub use dropdown::{Dropdown, DropdownContent, DropdownTrigger};
pub use form_field::FormField;
pub use form_provider::FormProvider;
pub use modal::ConfirmationModal;
pub use password_field::PasswordField;
pub use select_field::SelectField;
pub use text_field::TextField;
pub use toast_provider::ToastProvider;

#[component]
pub fn H1(children: Children) -> impl IntoView {
    view! { <h1 class="h1">{children()}</h1> }
}
