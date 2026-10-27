use leptos::prelude::*;
use leptos_meta::Title;

use crate::layouts::CommonLayout;

#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <CommonLayout>
            <Title text="Home" />

            <h1 class="h1">"Home"</h1>
        </CommonLayout>
    }
}
