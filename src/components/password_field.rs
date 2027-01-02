use leptos::either::Either;
use leptos::prelude::*;

use bofe_components::icons;

use crate::enums::InputType;
use crate::hooks::use_form_context;

use super::FormField;

#[component]
pub fn PasswordField(
    id: &'static str,
    label: &'static str,
    #[prop(default = 255)] max_length: usize,
    #[prop(default = false)] required: bool,
) -> impl IntoView {
    let input_type = RwSignal::new(InputType::Password);

    let form_context = use_form_context();

    Effect::new(move || {
        form_context.register_field(id, required);
    });

    view! {
        <FormField id label>
            <div
                class="input flex items-center gap-2 pr-0"
                class:validator=move || form_context.has_field_error(id)
                aria-invalid=move || form_context.has_field_error(id)
            >
                <input
                    class="grow"
                    id=id
                    name=id
                    type=move || input_type.read().into_attribute_value()
                    maxlength=max_length
                    disabled=move || form_context.is_pending()
                />

                <button
                    class="btn btn-ghost btn-sm"
                    disabled=move || form_context.is_pending()
                    on:click=move |event| {
                        event.prevent_default();
                        input_type
                            .set(
                                if input_type.read() == InputType::Password {
                                    InputType::Text
                                } else {
                                    InputType::Password
                                },
                            );
                    }
                >
                    {move || {
                        if input_type.read() == InputType::Password {
                            Either::Left(view! { <icons::EyeOff class="size-5" /> })
                        } else {
                            Either::Right(view! { <icons::Eye class="size-5" /> })
                        }
                    }}
                </button>
            </div>
        </FormField>
    }
}
