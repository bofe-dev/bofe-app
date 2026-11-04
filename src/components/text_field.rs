use leptos::ev::Targeted;
use leptos::prelude::*;
use web_sys::{Event, HtmlInputElement};

use crate::enums::InputType;
use crate::hooks::use_form_context;

use super::FormField;

pub type TextFieldEvent = Targeted<Event, HtmlInputElement>;

#[component]
pub fn TextField(
    id: &'static str,
    label: &'static str,
    #[prop(default = InputType::Text, into)] input_type: InputType,
    #[prop(default = 255)] max_length: usize,
    #[prop(into, optional)] max: Option<String>,
    #[prop(default = false)] required: bool,
    #[prop(into, optional)] on_input: Option<Callback<TextFieldEvent>>,
    #[prop(into, optional_no_strip)] value: Signal<Option<String>>,
) -> impl IntoView {
    let form_context = use_form_context();

    Effect::new(move || {
        form_context.register_field(id, required);
    });

    view! {
        <FormField id label>
            <input
                class="input"
                class:validator=move || form_context.has_field_error(id)
                aria-invalid=move || form_context.has_field_error(id)
                id=id
                name=id
                type=input_type
                maxlength=move || { if input_type != InputType::Date { Some(max_length) } else { None } }
                max=max
                disabled=move || form_context.is_pending()
                on:input:target=move |event| {
                    if let Some(on_input) = on_input {
                        on_input.run(event);
                    }
                }
                value=value
            />
        </FormField>
    }
}
