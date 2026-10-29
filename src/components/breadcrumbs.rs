use leptos::prelude::*;
use leptos_router::components::{A, ToHref};

#[component]
pub fn Breadcrumbs(#[prop(optional)] class: &'static str, children: Children) -> impl IntoView {
    view! {
        <div class=format!("breadcrumbs {class}")>
            <ul>{children()}</ul>
        </div>
    }
}

#[component]
pub fn BreadcrumbsItem<H>(#[prop(optional)] class: &'static str, href: H, children: Children) -> impl IntoView
where
    H: ToHref + Send + Sync + 'static,
{
    view! {
        <li class=format!("breadcrumbs-item {class}")>
            <A href=href>{children()}</A>
        </li>
    }
}
