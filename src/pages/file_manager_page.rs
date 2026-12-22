use leptos::prelude::*;
use leptos_router::components::{A, Outlet};

use crate::components::{AboutModal, EditFileNodeModal, MoveFileNodeBar, StorageBar, TrashConfirmationModal};
use crate::hooks::FileManagerContext;
use crate::icons::lucide;
use crate::layouts::UserLayout;

#[component]
pub fn FileManagerPage() -> impl IntoView {
    let file_manager_context = FileManagerContext::new();

    provide_context(file_manager_context);

    let open_about_modal = RwSignal::new(false);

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
                        attr:data-tip="Favorites"
                        href="/favorites"
                    >
                        <lucide::Star class="my-1.5 size-5" />

                        <span class="is-drawer-close:hidden">"Favorites"</span>
                    </A>
                </li>

                <li>
                    <A
                        attr:class="is-drawer-close:tooltip is-drawer-close:tooltip-right"
                        attr:data-tip="Search"
                        href="/search"
                    >
                        <lucide::Search class="my-1.5 size-5" />

                        <span class="is-drawer-close:hidden">"Search"</span>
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

                <li>
                    <button
                        class="is-drawer-close:tooltip is-drawer-close:tooltip-right"
                        data-tip="About"
                        on:click=move |_| {
                            open_about_modal.set(true);
                        }
                    >
                        <lucide::Info class="my-1.5 size-5" />

                        <span class="is-drawer-close:hidden">"About"</span>
                    </button>
                </li>
            }
        }>
            <Outlet />

            <EditFileNodeModal />

            <MoveFileNodeBar />

            <TrashConfirmationModal />

            <AboutModal is_open=open_about_modal />
        </UserLayout>
    }
}
