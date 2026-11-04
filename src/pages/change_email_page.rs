use cynic::{GraphQlResponse, MutationBuilder, QueryBuilder};
use leptos::prelude::*;
use leptos_meta::Title;
use serde::Deserialize;

use crate::components::{FormProvider, H1, H2, Modal, PasswordField, TextField, TextFieldEvent};
use crate::enums::InputType;
use crate::graphql::mutations::UpdateEmailMutation;
use crate::graphql::queries::CurrentUserEmailQuery;
use crate::graphql::send_graphql_request;
use crate::graphql::variables::{UpdateEmailMutationVariables, UpdateEmailParams};
use crate::hooks::{FormContext, use_graphql_local_resource, use_toast_context, use_user_context};
use crate::utils::OrRequestError;

#[component]
pub fn ChangeEmailPage() -> impl IntoView {
    let user_email_resource = use_graphql_local_resource(
        || CurrentUserEmailQuery::build(()),
        |response| Ok(response.data.or_request_error()?.current_user.or_request_error()?.email),
    );
    let parent_form = RwSignal::new(None);

    view! {
        <Title text="Change email" />

        <H1>"Change email"</H1>

        <Transition>
            {move || {
                user_email_resource
                    .get()
                    .and_then(|result| result.ok())
                    .map(|email| {
                        let disable_submit = RwSignal::new(true);
                        view! {
                            <FormProvider
                                disable_submit=disable_submit
                                on_action=move |form_context, params: UpdateEmailParams| async move {
                                    parent_form.set(Some((form_context, params)));
                                }
                            >
                                <TextField
                                    id="email"
                                    label="Email"
                                    input_type=InputType::Email
                                    required=true
                                    on_input={
                                        let email = email.clone();
                                        move |event: TextFieldEvent| {
                                            let new_email = event.target().value().trim().to_lowercase();
                                            disable_submit
                                                .set(new_email.is_empty() || new_email == email.to_lowercase());
                                        }
                                    }
                                    value=email
                                />
                            </FormProvider>
                        }
                    })
            }}
        </Transition>

        <ChangeEmailPasswordModal
            parent_form=parent_form
            on_success=move |_| {
                user_email_resource.refetch();
                parent_form.set(None);
            }
        />
    }
}

#[component]
fn ChangeEmailPasswordModal(
    #[prop(into)] parent_form: Signal<Option<(FormContext, UpdateEmailParams)>>,
    #[prop(into)] on_success: Callback<()>,
) -> impl IntoView {
    let toast_context = use_toast_context();
    let user_context = use_user_context();
    let is_open = RwSignal::new(false);

    Effect::new(move || {
        if parent_form.read().is_some() {
            is_open.set(true);
        }
    });

    view! {
        <Modal is_open>
            <H2>"Confirm with password"</H2>

            <FormProvider on_action={
                let toast_context = toast_context.clone();
                let user_context = user_context.clone();
                move |form_context, params: PasswordFormParams| {
                    let toast_context = toast_context.clone();
                    let user_context = user_context.clone();
                    async move {
                        let Some(parent_form) = parent_form.get_untracked() else {
                            return;
                        };
                        let variables = UpdateEmailMutationVariables {
                            password: params.password,
                            params: parent_form.1,
                        };
                        let mutation = UpdateEmailMutation::build(variables);
                        let result = send_graphql_request(mutation).await;
                        match result {
                            Ok(GraphQlResponse { data: Some(_), .. }) => {
                                user_context.resource.refetch();
                                on_success.run(());
                                is_open.set(false);
                                toast_context.success("Email updated successfully");
                            }
                            Ok(GraphQlResponse { errors: Some(errors), .. }) => {
                                if let Some(error) = errors.first() && let Some(extensions) = &error.extensions
                                    && extensions.get_param_error("email").is_some()
                                {
                                    parent_form.0.register_graphql_errors(errors);
                                    is_open.set(false);
                                } else {
                                    form_context.register_graphql_errors(errors);
                                }
                            }
                            _ => form_context.set_error("Failed to update email"),
                        }
                    }
                }
            }>
                <PasswordField id="password" label="Password" required=true />
            </FormProvider>
        </Modal>
    }
}

#[derive(Deserialize)]
struct PasswordFormParams {
    password: String,
}
