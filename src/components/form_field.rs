use leptos::prelude::*;

use crate::hooks::use_form_context;

#[component]
pub fn FormField(
    id: &'static str,
    #[prop(optional)] class: &'static str,
    label: &'static str,
    children: Children,
) -> impl IntoView {
    let form_context = use_form_context();

    view! {
        <fieldset class=format!("fieldset {class}")>
            <label class="label" for=id>
                {label}
            </label>

            {children()}

            <div class="validator-hint">{move || form_context.field_error(id)}</div>
        </fieldset>
    }
}
