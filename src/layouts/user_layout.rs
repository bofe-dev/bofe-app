use leptos::prelude::*;
use leptos_router::hooks::{use_location, use_navigate};

use crate::hooks::{use_loader_context, use_toast_context, use_user_context};
use crate::web_storage::set_redirect_to;

use super::DrawerLayout;

#[component]
pub fn UserLayout(#[prop(into)] drawer_side: ViewFn, children: Children) -> impl IntoView {
    let user_context = use_user_context();
    let location = use_location();
    let navigate = use_navigate();
    let toast_context = use_toast_context();
    let loader_context = use_loader_context();
    Effect::new(move || {
        if !user_context.is_pending()
            && let Some(Ok(None)) = *user_context.resource.read()
        {
            toast_context.warning("You are not logged in".to_owned());
            set_redirect_to(&format!(
                "{}{}{}",
                location.pathname.read_untracked(),
                location.search.read_untracked(),
                location.hash.read_untracked()
            ));
            navigate("/login", Default::default());
            loader_context.clear();
        }
    });

    view! { <DrawerLayout drawer_side=drawer_side>{children()}</DrawerLayout> }
}
