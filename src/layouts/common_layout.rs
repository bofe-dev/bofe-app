use leptos::either::Either;
use leptos::prelude::*;
use leptos_router::components::A;

use crate::components::{Dropdown, DropdownContent, DropdownTrigger};
use crate::hooks::use_loader_context;
use crate::icons::{BofeIcon, lucide};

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
                    <li class="max-sm:hidden">
                        <A href="/register">"Register"</A>
                    </li>

                    <li class="sm:hidden">
                        <Dropdown class="dropdown-end">
                            <DropdownTrigger>
                                <lucide::LogIn />
                            </DropdownTrigger>

                            <DropdownContent class="mt-6">
                                <ul>
                                    <li>
                                        <A href="/register">"Register"</A>
                                    </li>
                                </ul>
                            </DropdownContent>
                        </Dropdown>
                    </li>
                </ul>
            </div>
        </nav>

        <main class="main">{children()}</main>
    }
}
