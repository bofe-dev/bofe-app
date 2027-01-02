use leptos::prelude::*;
use leptos_router::components::{A, Outlet};

use bofe_components::icons;

use crate::components::AboutModal;
use crate::layouts::UserLayout;

#[component]
pub fn SettingsPage() -> impl IntoView {
    let open_about_modal = RwSignal::new(false);

    view! {
        <UserLayout drawer_side=move || {
            view! {
                <li>
                    <A
                        attr:class="is-drawer-close:tooltip is-drawer-close:tooltip-right"
                        attr:data-tip="General"
                        href="/settings"
                    >
                        <icons::Settings2 class="my-1.5 size-5" />

                        <span class="is-drawer-close:hidden">"General"</span>
                    </A>
                </li>

                <li>
                    <A
                        attr:class="is-drawer-close:tooltip is-drawer-close:tooltip-right"
                        attr:data-tip="Edit profile"
                        href="/settings/profile"
                    >
                        <icons::UserRound class="my-1.5 size-5" />

                        <span class="is-drawer-close:hidden">"Edit profile"</span>
                    </A>
                </li>

                <li>
                    <A
                        attr:class="is-drawer-close:tooltip is-drawer-close:tooltip-right"
                        attr:data-tip="Change password"
                        href="/settings/password"
                    >
                        <icons::KeyRound class="my-1.5 size-5" />

                        <span class="is-drawer-close:hidden">"Change password"</span>
                    </A>
                </li>

                <li>
                    <A
                        attr:class="is-drawer-close:tooltip is-drawer-close:tooltip-right"
                        attr:data-tip="Change email"
                        href="/settings/email"
                    >
                        <icons::Mail class="my-1.5 size-5" />

                        <span class="is-drawer-close:hidden">"Change email"</span>
                    </A>
                </li>

                <li class="mt-auto">
                    <button
                        class="is-drawer-close:tooltip is-drawer-close:tooltip-right"
                        data-tip="About"
                        on:click=move |_| {
                            open_about_modal.set(true);
                        }
                    >
                        <icons::Info class="my-1.5 size-5" />

                        <span class="is-drawer-close:hidden">"About"</span>
                    </button>
                </li>
            }
        }>
            <Outlet />

            <AboutModal is_open=open_about_modal />
        </UserLayout>
    }
}
