use cynic::{GraphQlResponse, MutationBuilder};
use leptos::prelude::*;

use crate::components::OtpField;
use crate::constants::CONFIRMATION_CODE_LENGTH;
use crate::graphql::mutations::{ConfirmEmailMutation, SendEmailConfirmationMutation};
use crate::graphql::send_graphql_request;
use crate::graphql::variables::{ConfirmEmailMutationVariables, ConfirmationParams};
use crate::hooks::{use_graphql_action, use_toast_context, use_user_context};

use super::{FormProvider, H2, Modal};

#[component]
pub fn EmailConfirmationModal() -> impl IntoView {
    let user_context = use_user_context();
    let toast_context = use_toast_context();
    let email_is_confirmed = Memo::new(move |_| {
        user_context.resource.with(|result| {
            result
                .as_ref()
                .and_then(|result| result.as_ref().ok())
                .flatten()
                .map(|user| user.email_is_verified)
        })
    });
    let is_open = RwSignal::new(false);
    let send_confirmation_action = use_graphql_action(SendEmailConfirmationMutation::build);
    let send_confirmation_action_value = send_confirmation_action.value();
    let confirmation_id = Memo::new(move |_| {
        send_confirmation_action_value.with(|result| {
            result
                .as_ref()
                .and_then(|result| result.as_ref().ok())
                .and_then(|response| response.data.clone())
                .map(|data| data.send_email_confirmation.id.inner().to_owned())
        })
    });

    Effect::new(move || {
        if email_is_confirmed.get() == Some(false) {
            send_confirmation_action.dispatch(());
            is_open.set(true);
        }
    });

    Effect::new({
        let toast_context = toast_context.clone();
        move || {
            if let Some(Ok(GraphQlResponse { data: Some(_), .. })) = *send_confirmation_action_value.read() {
                toast_context.info("Email confirmation code sent");
            }
        }
    });

    view! {
        <Modal is_open=is_open is_closable=false>

            <H2>"Confirm your email"</H2>

            <FormProvider on_action={
                let toast_context = toast_context.clone();
                let user_context = user_context.clone();
                move |form_context, params: ConfirmationParams| {
                    let toast_context = toast_context.clone();
                    let user_context = user_context.clone();
                    async move {
                        let variables = ConfirmEmailMutationVariables {
                            params,
                        };
                        let mutation = ConfirmEmailMutation::build(variables);
                        let result = send_graphql_request(mutation).await;
                        match result {
                            Ok(GraphQlResponse { data: Some(ConfirmEmailMutation { confirm_email: _ }), .. }) => {
                                user_context.refetch();
                                is_open.set(false);
                                toast_context.success("Email confirmed successfully");
                            }
                            Ok(GraphQlResponse { errors: Some(errors), .. }) => {
                                form_context.register_graphql_errors(errors);
                            }
                            _ => form_context.set_error("Failed to confirm email"),
                        }
                    }
                }
            }>
                <input type="hidden" name="id" value=confirmation_id />

                <OtpField id="code" label="Code" max_length=*CONFIRMATION_CODE_LENGTH required=true />
            </FormProvider>
        </Modal>
    }
}
