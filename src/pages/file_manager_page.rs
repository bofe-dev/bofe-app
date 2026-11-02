use leptos::prelude::*;
use leptos_router::components::Outlet;

use crate::components::{EditFileNodeModal, TrashConfirmationModal};
use crate::hooks::FileManagerContext;
use crate::layouts::UserLayout;

#[component]
pub fn FileManagerPage() -> impl IntoView {
    provide_context(FileManagerContext::new());

    view! {
        <UserLayout>
            <Outlet />

            <EditFileNodeModal />

            <TrashConfirmationModal />
        </UserLayout>
    }
}
