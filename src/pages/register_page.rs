use chrono::Local;
use cynic::{GraphQlResponse, MutationBuilder};
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;

use crate::components::{Alert, CountryField, FormProvider, H1, PasswordField, TextField};
use crate::enums::InputType;
use crate::graphql::mutations::CreateUserMutation;
use crate::graphql::send_graphql_request;
use crate::graphql::variables::{CreateUserMutationVariables, SessionParams, UserParams};
use crate::hooks::{use_toast_context, use_user_context};
use crate::layouts::GuestLayout;
use crate::utils::attempt_to_create_session;

#[component]
pub fn RegisterPage() -> impl IntoView {
    let navigate = use_navigate();
    let toast_context = use_toast_context();
    let user_context = use_user_context();

    view! {
        <GuestLayout>
            <Title text="Register" />

            <H1>"Register"</H1>

            <FormProvider on_action=move |form_context, params: UserParams| {
                let navigate = navigate.clone();
                let toast_context = toast_context.clone();
                let user_context = user_context.clone();
                async move {
                    let variables = CreateUserMutationVariables {
                        params: params.clone(),
                    };
                    let mutation = CreateUserMutation::build(variables);
                    let result = send_graphql_request(mutation).await;
                    match result {
                        Ok(GraphQlResponse { data: Some(CreateUserMutation { create_user: _ }), .. }) => {
                            let _ = attempt_to_create_session(SessionParams {
                                    username_or_email: params.username,
                                    password: params.password,
                                })
                                .await;
                            user_context.clear();
                            user_context.refetch();
                            toast_context.success("User created successfully");
                            navigate("/", Default::default());
                        }
                        Ok(GraphQlResponse { errors: Some(errors), .. }) => {
                            form_context.register_graphql_errors(errors);
                        }
                        _ => form_context.set_error("Failed to create user"),
                    }
                }
            }>
                <input type="hidden" name="language_code" value="EN" />

                <TextField id="username" label="Username" max_length=16 required=true />

                <TextField id="email" label="Email" input_type=InputType::Email required=true />

                <PasswordField id="password" label="Password" required=true />

                <TextField id="full_name" label="Full name" required=true />

                <TextField
                    id="birthdate"
                    label="Birthdate"
                    input_type=InputType::Date
                    max=Local::now().date_naive().to_string()
                    required=true
                />

                <CountryField required=true />

                <Alert class="mt-4 mb-2">
                    "By submitting this form, you are declaring that you accept our "
                    <a class="link" href="https://about.bofe.app/terms" target="_blank">
                        "Terms of Service"
                    </a> " and " <a class="link" href="https://about.bofe.app/privacy" target="_blank">
                        "Privacy Policy"
                    </a> "."
                </Alert>
            </FormProvider>

            <div class="max-w-160 w-full mx-auto mt-5">
                <A attr:class="btn btn-outline btn-block" href="/login">
                    "I already have an account"
                </A>
            </div>
        </GuestLayout>
    }
}
