use leptos::prelude::*;
use leptos_meta::Title;

use crate::components::{H1, StorageBar};
use crate::hooks::use_file_manager_context;

#[component]
pub fn StoragePage() -> impl IntoView {
    let file_manager_context = use_file_manager_context();

    Effect::new(move || {
        file_manager_context.moving_file_node.set(None);
        file_manager_context.destination_folder.set(None);
        file_manager_context.destination_is_valid.set(false);
    });

    view! {
        <Title text="Storage" />

        <H1>"Storage"</H1>

        <section class="mx-auto w-full max-w-4xl">
            <h1 class="mb-4 text-2xl font-bold">"Storage"</h1>

            <div class="rounded-box border border-base-300 bg-base-100 p-6">
                <StorageBar class="w-full" />
            </div>
        </section>
    }
}
