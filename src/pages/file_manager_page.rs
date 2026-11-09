use leptos::prelude::*;
use leptos_router::components::{A, Outlet};

use crate::components::{EditFileNodeModal, MoveFileNodeBar, StorageBar, TrashConfirmationModal};
use crate::hooks::FileManagerContext;
use crate::icons::lucide;
use crate::layouts::UserLayout;

#[component]
pub fn FileManagerPage() -> impl IntoView {
    provide_context(FileManagerContext::new());

    view! {
        <UserLayout drawer_side=move || {
            view! {
                <li>
                    <A attr:class="is-drawer-close:tooltip is-drawer-close:tooltip-right" attr:data-tip="Home" href="/">
                        <lucide::House class="my-1.5 size-5" />

                        <span class="is-drawer-close:hidden">"Home"</span>
                    </A>
                </li>

                <li>
                    <A
                        attr:class="is-drawer-close:tooltip is-drawer-close:tooltip-right"
                        attr:data-tip="Trash"
                        href="/trash"
                    >
                        <lucide::Trash class="my-1.5 size-5" />

                        <span class="is-drawer-close:hidden">"Trash"</span>
                    </A>
                </li>

                <li class="mt-auto">
                    <A attr:class="is-drawer-close:tooltip is-drawer-close:tooltip-right" href="/storage">
                        <lucide::Cloud class="my-1.5 size-5" />

                        <div class="tooltip-content text-left">
                            <p class="mb-2">"Storage"</p>

                            <StorageBar class="w-full" />
                        </div>
                    </A>
                </li>
            }
        }>
            <Outlet />

            <EditFileNodeModal />

            <MoveFileNodeBar />

            <TrashConfirmationModal />
        </UserLayout>
    }
}
