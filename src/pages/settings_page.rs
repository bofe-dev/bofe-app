use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::components::{A, Outlet};

use crate::icons::lucide;
use crate::layouts::UserLayout;

#[component]
pub fn SettingsPage() -> impl IntoView {
    view! {
        <UserLayout drawer_side=move || {
            view! {
                <li>
                    <A
                        attr:class="is-drawer-close:tooltip is-drawer-close:tooltip-right"
                        attr:data-tip="Change password"
                        href="/settings/password"
                    >
                        <lucide::KeyRound class="my-1.5 size-5" />

                        <span class="is-drawer-close:hidden">"Change password"</span>
                    </A>
                </li>

                <li>
                    <A
                        attr:class="is-drawer-close:tooltip is-drawer-close:tooltip-right"
                        attr:data-tip="Change email"
                        href="/settings/email"
                    >
                        <lucide::Mail class="my-1.5 size-5" />

                        <span class="is-drawer-close:hidden">"Change email"</span>
                    </A>
                </li>
            }
        }>
            <Outlet />
        </UserLayout>
    }
}

#[component]
pub fn SettingsIndexPage() -> impl IntoView {
    view! {
        <Title text="Settings" />

        <h1 class="h1">"Settings"</h1>
    }
}
