use leptos::prelude::*;

use super::FormField;
use crate::hooks::use_form_context;

#[component]
pub fn SelectField(
    id: &'static str,
    label: &'static str,
    #[prop(default = false)] required: bool,
    children: Children,
) -> impl IntoView {
    let form_context = use_form_context();

    Effect::new(move || {
        form_context.register_field(id, required);
    });

    view! {
        <FormField id label>
            <select
                class="select"
                class:validator=move || form_context.has_field_error(id)
                aria-invalid=move || form_context.has_field_error(id)
                id=id
                name=id
                disabled=move || form_context.is_pending()
            >
                <option value="">"Select"</option>

                {children()}
            </select>
        </FormField>
    }
}
