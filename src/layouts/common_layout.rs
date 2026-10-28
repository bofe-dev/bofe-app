use leptos::either::Either;
use leptos::prelude::*;
use leptos_router::components::A;

use crate::hooks::use_loader_context;
use crate::icons::BofeIcon;

#[component]
pub fn CommonLayout(#[prop(optional)] navbar_left_addon: Option<ChildrenFn>, children: Children) -> impl IntoView {
    let loader = use_loader_context();

    view! {
        <nav class="navbar">
            <div class="flex-1 sm:hidden">
                {if let Some(left_addon) = navbar_left_addon { Either::Left(left_addon()) } else { Either::Right(()) }}
            </div>

            <div class="sm:navbar-start max-sm:navbar-center">
                <div class="p-0.5" class:aura=move || loader.is_active()>
                    <A href="/" attr:class="btn text-xl px-[0.1rem]">
                        <BofeIcon class="h-9 w-auto" />

                        <span class="max-sm:hidden normal-case">"Bofe"</span>
                    </A>
                </div>
            </div>

            <div class="navbar-end">
                <ul class="menu menu-horizontal">
                    <li></li>
                </ul>
            </div>
        </nav>

        <main class="main">{children()}</main>
    }
}
