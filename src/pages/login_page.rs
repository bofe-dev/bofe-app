use cynic::GraphQlResponse;
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;

use crate::components::{FormProvider, H1, PasswordField, TextField};
use crate::graphql::variables::SessionParams;
use crate::hooks::{use_toast_context, use_user_context};
use crate::layouts::GuestLayout;
use crate::utils::attempt_to_create_session;
use crate::web_storage::{clear_redirect_to, get_redirect_to};

#[component]
pub fn LoginPage() -> impl IntoView {
    let navigate = use_navigate();
    let toast_context = use_toast_context();
    let user_context = use_user_context();

    view! {
        <GuestLayout>
            <Title text="Login" />

            <H1>"Login"</H1>

            <FormProvider on_action=move |form_context, params: SessionParams| {
                let navigate = navigate.clone();
                let toast_context = toast_context.clone();
                let user_context = user_context.clone();
                async move {
                    let result = attempt_to_create_session(params).await;
                    match result {
                        Ok(GraphQlResponse { data: Some(_), .. }) => {
                            user_context.clear();
                            user_context.refetch();
                            toast_context.success("Session started successfully");
                            navigate(&get_redirect_to(), Default::default());
                            clear_redirect_to();
                        }
                        Ok(GraphQlResponse { errors: Some(errors), .. }) => {
                            form_context.register_graphql_errors(errors);
                        }
                        _ => form_context.set_error("Failed to authenticate user"),
                    }
                }
            }>
                <TextField id="username_or_email" label="Username or email" required=true />

                <PasswordField id="password" label="Password" required=true />
            </FormProvider>

            <div class="max-w-160 w-full mx-auto mt-5 flex flex-col gap-4">
                <A attr:class="btn btn-outline btn-block" href="/reset-password">
                    "I forgot my password"
                </A>

                <A attr:class="btn btn-outline btn-block" href="/register">
                    "I don't have an account"
                </A>
            </div>
        </GuestLayout>
    }
}
