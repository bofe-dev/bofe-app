use leptos::either::Either;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_location, use_navigate};

use crate::hooks::{use_loader_context, use_toast_context, use_user_context};
use crate::icons::lucide;
use crate::web_storage::set_redirect_to;

use super::CommonLayout;

#[component]
pub fn UserLayout(children: Children) -> impl IntoView {
    let user_context = use_user_context();
    let location = use_location();
    let navigate = use_navigate();
    let toast_context = use_toast_context();
    let loader_context = use_loader_context();
    let open_drawer = RwSignal::new(false);

    Effect::new(move || {
        if !user_context.is_pending()
            && let Some(Err(_)) = *user_context.resource.read()
        {
            toast_context.warning("You are not logged in".to_owned());
            set_redirect_to(&format!(
                "{}{}{}",
                location.pathname.read_untracked(),
                location.search.read_untracked(),
                location.hash.read_untracked()
            ));
            navigate("/login", Default::default());
            loader_context.clear();
        }
    });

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

                    <ul class="menu w-full grow">
                        <li>
                            <A
                                attr:class="is-drawer-close:tooltip is-drawer-close:tooltip-right"
                                attr:data-tip="Home"
                                href="/"
                            >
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
                    </ul>
                </div>
            </div>
        </div>
    }
}
