use leptos::prelude::*;

use crate::icons::lucide;

#[component]
pub fn Dropdown(#[prop(optional)] class: &'static str, children: Children) -> impl IntoView {
    view! { <div class=format!("dropdown {class}")>{children()}</div> }
}

#[component]
pub fn DropdownContent(#[prop(optional)] class: &'static str, children: Children) -> impl IntoView {
    view! { <div class=format!("dropdown-content {class}")>{children()}</div> }
}

#[component]
pub fn DropdownTrigger(
    #[prop(optional)] class: &'static str,
    #[prop(into, optional)] disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    view! {
        <button class=format!("dropdown-trigger {class}") disabled=disabled role="button">
            {children()}

            <lucide::ChevronDown class="size-4" />
        </button>
    }
}
