use std::marker::PhantomData;
use std::sync::Arc;

use leptos::either::Either;
use leptos::ev::SubmitEvent;
use leptos::prelude::*;

use crate::hooks::{FormContext, FormContextField, use_action_with_loader};
use crate::icons::lucide;

#[component]
pub fn FormProvider<F, P, Fut>(
    #[prop(optional)] _marker: PhantomData<(P, Fut)>,
    #[prop(into, optional)] disable_submit: Signal<bool>,
    on_action: F,
    children: Children,
) -> impl IntoView
where
    F: Fn(FormContext, P) -> Fut + Send + Sync + 'static,
    P: FromFormData + Send + Sync + 'static,
    Fut: Future<Output = ()> + Send + 'static,
{
    let form_context = FormContext::new();

    let action = use_action_with_loader({
        let on_action = Arc::new(on_action);

        move |event: &SubmitEvent| {
            form_context.clear_errors();

            let form_data = form_data_from_event(event).expect("Could not get form data");

            for (field, FormContextField { required, .. }) in form_context.fields() {
                if required {
                    let value = form_data.get(&field).as_string();

                    if value.is_none() || value == Some("".to_owned()) {
                        form_context.set_field_error(&field, "Can't be blank");
                    }
                }
            }

            let on_action = on_action.clone();

            async move {
                if form_context.has_errors() {
                    form_context.set_error("Failed to submit form");
                } else {
                    let params = P::from_form_data(&form_data).expect("Could not parse form data");

                    on_action(form_context, params).await;
                }
            }
        }
    });

    Effect::new(move || {
        form_context.set_pending(action.pending().get());
    });

    provide_context(form_context);

    view! {
        <form
            class="form"
            method="post"
            novalidate=true
            on:submit=move |event| {
                event.prevent_default();
                action.dispatch(event);
            }
        >
            {move || {
                form_context
                    .error()
                    .map(|error| {
                        view! {
                            <div class="form-error">
                                <div class="alert alert-error" role="alert">
                                    <lucide::CircleX />

                                    {error}
                                </div>
                            </div>
                        }
                    })
            }}

            {children()}

            <div class="form-actions">
                <button
                    class="btn-submit"
                    disabled=disable_submit
                    on:click=move |event| {
                        if action.pending().get_untracked() || disable_submit.get_untracked() {
                            event.prevent_default();
                        }
                    }
                    type="submit"
                >
                    {move || {
                        if action.pending().get() {
                            Either::Left(view! { <span class="loading loading-spinner" /> })
                        } else {
                            Either::Right(
                                view! {
                                    <lucide::Send />

                                    "Submit"
                                },
                            )
                        }
                    }}
                </button>
            </div>
        </form>
    }
}
