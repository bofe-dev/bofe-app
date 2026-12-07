use cynic::{GraphQlResponse, MutationBuilder};
use leptos::prelude::*;
use leptos_meta::Title;

use crate::components::{FormProvider, H1, H2, Modal, OtpField, TextField};
use crate::constants::CONFIRMATION_CODE_LENGTH;
use crate::graphql::mutations::{ConfirmPasswordResetMutation, SendPasswordResetConfirmationMutation};
use crate::graphql::send_graphql_request;
use crate::graphql::variables::{
    ConfirmPasswordResetMutationVariables, ConfirmationParams, ResetPasswordParams,
    SendPasswordResetConfirmationMutationVariables,
};
use crate::hooks::use_toast_context;
use crate::layouts::GuestLayout;

#[component]
pub fn ResetPasswordPage() -> impl IntoView {
    let toast_context = use_toast_context();
    let is_confirmation_modal_open = RwSignal::new(false);
    let confirmation_id = RwSignal::new(String::new());

    view! {
        <GuestLayout>
            <Title text="Reset password" />

            <H1>"Reset password"</H1>

            <FormProvider on_action={
                let toast_context = toast_context.clone();
                move |form_context, params: ResetPasswordParams| {
                    let toast_context = toast_context.clone();
                    async move {
                        let variables = SendPasswordResetConfirmationMutationVariables {
                            params,
                        };
                        let mutation = SendPasswordResetConfirmationMutation::build(variables);
                        let result = send_graphql_request(mutation).await;
                        match result {
                            Ok(
                                GraphQlResponse {
                                    data: Some(
                                        SendPasswordResetConfirmationMutation { send_password_reset_confirmation },
                                    ),
                                    ..
                                },
                            ) => {
                                confirmation_id.set(send_password_reset_confirmation.id.inner().to_owned());
                                is_confirmation_modal_open.set(true);
                                toast_context.success("Password reset code sent");
                            }
                            Ok(GraphQlResponse { errors: Some(errors), .. }) => {
                                form_context.register_graphql_errors(errors);
                            }
                            _ => form_context.set_error("Failed to send password reset code"),
                        }
                    }
                }
            }>
                <TextField id="username_or_email" label="Username or email" required=true />
            </FormProvider>

            <PasswordResetConfirmationModal is_open=is_confirmation_modal_open confirmation_id=confirmation_id />
        </GuestLayout>
    }
}

#[component]
fn PasswordResetConfirmationModal(is_open: RwSignal<bool>, confirmation_id: RwSignal<String>) -> impl IntoView {
    let toast_context = use_toast_context();

    view! {
        <Modal is_open>
            <H2>"Confirm password reset"</H2>

            <FormProvider on_action={
                let toast_context = toast_context.clone();
                move |form_context, params: ConfirmationParams| {
                    let toast_context = toast_context.clone();
                    async move {
                        let variables = ConfirmPasswordResetMutationVariables {
                            confirmation_params: params,
                        };
                        let mutation = ConfirmPasswordResetMutation::build(variables);
                        let result = send_graphql_request(mutation).await;
                        match result {
                            Ok(
                                GraphQlResponse {
                                    data: Some(ConfirmPasswordResetMutation { confirm_password_reset: true }),
                                    ..
                                },
                            ) => {
                                is_open.set(false);
                                toast_context.success("Password reset confirmed successfully");
                            }
                            Ok(
                                GraphQlResponse {
                                    data: Some(ConfirmPasswordResetMutation { confirm_password_reset: false }),
                                    ..
                                },
                            ) => form_context.set_error("Invalid password reset code"),
                            Ok(GraphQlResponse { errors: Some(errors), .. }) => {
                                form_context.register_graphql_errors(errors);
                            }
                            _ => form_context.set_error("Failed to confirm password reset"),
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
