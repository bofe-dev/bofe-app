use leptos::prelude::*;
use leptos_meta::Title;

use crate::components::H1;
use crate::layouts::UserLayout;

#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <UserLayout>
            <Title text="Home" />

            <H1>"Home"</H1>
        </UserLayout>
    }
}
