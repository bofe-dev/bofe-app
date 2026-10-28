use leptos::prelude::*;
use leptos_meta::Title;

use crate::components::H1;
use crate::layouts::CommonLayout;

#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <CommonLayout>
            <Title text="Home" />

            <H1>"Home"</H1>
        </CommonLayout>
    }
}
