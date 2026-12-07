use leptos::prelude::*;

use crate::hooks::use_form_context;

use super::FormField;

#[component]
pub fn OtpField(
    id: &'static str,
    label: &'static str,
    #[prop(default = 6)] max_length: u8,
    #[prop(default = false)] required: bool,
) -> impl IntoView {
    let form_context = use_form_context();

    Effect::new(move || {
        form_context.register_field(id, required);
    });

    view! {
        <FormField id=id class="mx-auto w-max" label=label>
            <label class="otp otp-joined" class:validator=move || form_context.has_field_error(id)>
                {(0..max_length).map(|_| view! { <span /> }).collect_view()}
                <input
                    class:validator=move || form_context.has_field_error(id)
                    aria-invalid=move || form_context.has_field_error(id)
                    id=id
                    name=id
                    type="text"
                    autocomplete="one-time-code"
                    inputmode="numeric"
                    maxlength=max_length
                    pattern=format!("[0-9]{max_length}")
                    required
                    disabled=move || form_context.is_pending()
                />
            </label>
        </FormField>
    }
}
