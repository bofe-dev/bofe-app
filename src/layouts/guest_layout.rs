use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use crate::hooks::{use_loader_context, use_toast_context, use_user_context};

use super::CommonLayout;

#[component]
pub fn GuestLayout(children: Children) -> impl IntoView {
    let user_context = use_user_context();
    let navigate = use_navigate();
    let toast_context = use_toast_context();
    let loader_context = use_loader_context();

    Effect::new(move || {
        if !user_context.is_pending()
            && let Some(Ok(Some(_))) = *user_context.resource.read()
        {
            toast_context.warning("You are already logged in");
            navigate("/", Default::default());
            loader_context.clear();
        }
    });

    view! { <CommonLayout children=children /> }
}
