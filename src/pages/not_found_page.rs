use leptos::prelude::*;

use crate::components::NotFound;
use crate::layouts::CommonLayout;

#[component]
pub fn NotFoundPage() -> impl IntoView {
    view! {
        <CommonLayout>
            <NotFound />
        </CommonLayout>
    }
}
