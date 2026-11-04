use leptos::either::Either;
use leptos::prelude::*;

use crate::icons::lucide;

use super::CommonLayout;

#[component]
pub fn DrawerLayout(#[prop(into)] drawer_side: ViewFn, children: Children) -> impl IntoView {
    let open_drawer = RwSignal::new(false);

    view! {
        <div class="drawer sm:drawer-open">
            <input type="checkbox" class="drawer-toggle inline" checked=open_drawer />

            <div class="drawer-content">
                <CommonLayout
                    navbar_left_addon=move || {
                        view! {
                            <button
                                class="btn btn-square btn-ghost drawer-button"
                                on:click=move |event| {
                                    event.prevent_default();
                                    open_drawer.update(|open| *open = !*open);
                                }
                            >
                                {move || {
                                    if *open_drawer.read() {
                                        Either::Left(view! { <lucide::PanelLeftClose class="size-6" /> })
                                    } else {
                                        Either::Right(view! { <lucide::PanelLeftOpen class="size-6" /> })
                                    }
                                }}
                            </button>
                        }
                    }
                    children=children
                />
            </div>

            <div class="drawer-side is-drawer-close:overflow-visible">
                <div class="drawer-overlay" on:click=move |_| open_drawer.set(false) />

                <div class="flex min-h-full flex-col items-start bg-base-200 is-drawer-close:w-14 is-drawer-open:w-64">
                    <button
                        class="is-drawer-close:tooltip is-drawer-close:tooltip-right m-4"
                        data-tip="Toggle drawer"
                        on:click=move |event| {
                            event.prevent_default();
                            open_drawer.update(|open| *open = !*open);
                        }
                    >
                        {move || {
                            if *open_drawer.read() {
                                Either::Left(view! { <lucide::PanelLeftClose class="my-1.5 size-6" /> })
                            } else {
                                Either::Right(view! { <lucide::PanelLeftOpen class="my-1.5 size-6" /> })
                            }
                        }}
                    </button>

                    <ul class="menu w-full grow">{drawer_side.run()}</ul>
                </div>
            </div>
        </div>
    }
}
