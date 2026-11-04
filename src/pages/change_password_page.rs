use cynic::{GraphQlResponse, MutationBuilder};
use leptos::prelude::*;
use leptos_meta::Title;

use crate::components::{FormProvider, H1, PasswordField};
use crate::graphql::mutations::UpdatePasswordMutation;
use crate::graphql::send_graphql_request;
use crate::graphql::variables::{UpdatePasswordMutationVariables, UpdatePasswordParams};
use crate::hooks::use_toast_context;

#[component]
pub fn ChangePasswordPage() -> impl IntoView {
    let toast_context = use_toast_context();

    view! {
        <Title text="Change password" />

        <H1>"Change password"</H1>

        <FormProvider on_action=move |form_context, params: UpdatePasswordParams| {
            let toast_context = toast_context.clone();
            async move {
                let variables = UpdatePasswordMutationVariables {
                    params,
                };
                let mutation = UpdatePasswordMutation::build(variables);
                let result = send_graphql_request(mutation).await;
                match result {
                    Ok(GraphQlResponse { data: Some(_), .. }) => {
                        toast_context.success("Password updated successfully");
                    }
                    Ok(GraphQlResponse { errors: Some(errors), .. }) => {
                        form_context.register_graphql_errors(errors);
                    }
                    _ => form_context.set_error("Failed to update password"),
                }
            }
        }>
            <PasswordField id="current_password" label="Current password" required=true />

            <PasswordField id="new_password" label="New password" required=true />
        </FormProvider>
    }
}
