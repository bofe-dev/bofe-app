use cynic::MutationBuilder;
use leptos::either::Either;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;

use bofe_components::components::{Dropdown, DropdownContent};
use bofe_components::icons;

use crate::components::ConfirmationModal;
use crate::graphql::mutations::DeleteSessionMutation;
use crate::hooks::{use_graphql_action, use_loader_context, use_toast_context, use_user_context};
use crate::icons::BofeIcon;
use crate::web_storage::clear_session;

#[component]
pub fn CommonLayout(#[prop(into, optional)] navbar_left_addon: ViewFn, children: Children) -> impl IntoView {
    let user_context = use_user_context();
    let open_logout_dialog = RwSignal::new(false);
    let loader_context = use_loader_context();

    view! {
        <nav class="navbar">
            <div class="flex-1 sm:hidden">{navbar_left_addon.run()}</div>

            <div class="navbar-brand">
                <div class="p-0.5" class:aura=move || loader_context.is_active()>
                    <A href="/" attr:class="btn text-xl px-[0.1rem]">
                        <BofeIcon class="h-9 w-auto" />

                        <span class="max-sm:hidden normal-case">"Bofe"</span>
                    </A>
                </div>
            </div>

            <div class="navbar-end">
                <ul class="menu menu-horizontal">
                    <Transition>
                        {move || {
                            if let Some(Ok(Some(user))) = user_context.resource.get() {
                                let at_username = format!("@{}", user.username);
                                let profile_href = format!("/u/{}", user.username);
                                Either::Left(
                                    view! {
                                        <li>
                                            <Dropdown class="dropdown-end rounded-full">
                                                <DropdownTrigger class="pl-0.75 h-10.5">
                                                    <div
                                                        class="avatar"
                                                        class:avatar-placeholder=user
                                                            .avatar_image_thumbnail_url
                                                            .is_none()
                                                    >
                                                        <div class="bg-neutral-content text-neutral w-9 rounded-full">
                                                            {if let Some(avatar_image_url) = &user
                                                                .avatar_image_thumbnail_url
                                                            {
                                                                Either::Left(
                                                                    view! {
                                                                        <img src=avatar_image_url.to_string() alt=user.initials />
                                                                    },
                                                                )
                                                            } else {
                                                                Either::Right(
                                                                    view! { <span class="text-lg">{user.initials}</span> },
                                                                )
                                                            }}
                                                        </div>
                                                    </div>

                                                    <div class="max-sm:hidden">{at_username}</div>
                                                </DropdownTrigger>

                                                <DropdownContent class="mt-6">
                                                    <ul>
                                                        <li>
                                                            <A href=profile_href>
                                                                <icons::UserRound />

                                                                "Profile"
                                                            </A>
                                                        </li>

                                                        <li>
                                                            <A href="/settings">
                                                                <icons::Settings />

                                                                "Settings"
                                                            </A>
                                                        </li>

                                                        <li>
                                                            <button
                                                                role="button"
                                                                on:click=move |event| {
                                                                    event.prevent_default();
                                                                    open_logout_dialog.set(true);
                                                                }
                                                            >
                                                                <icons::LogOut />

                                                                "Logout"
                                                            </button>
                                                        </li>
                                                    </ul>
                                                </DropdownContent>
                                            </Dropdown>
                                        </li>
                                    },
                                )
                            } else {
                                Either::Right(

                                    view! {
                                        <li class="max-sm:hidden">
                                            <A href="/login">"Login"</A>
                                        </li>

                                        <li class="max-sm:hidden">
                                            <A href="/register">"Register"</A>
                                        </li>

                                        <li class="sm:hidden">
                                            <Dropdown class="dropdown-end">
                                                <DropdownTrigger>
                                                    <icons::LogIn />
                                                </DropdownTrigger>

                                                <DropdownContent class="mt-6">
                                                    <ul>
                                                        <li>
                                                            <A href="/login">
                                                                <icons::LogIn />

                                                                "Login"
                                                            </A>
                                                        </li>

                                                        <li>
                                                            <A href="/register">
                                                                <icons::UserRoundPlus />

                                                                "Register"
                                                            </A>
                                                        </li>
                                                    </ul>
                                                </DropdownContent>
                                            </Dropdown>
                                        </li>
                                    },
                                )
                            }
                        }}
                    </Transition>
                </ul>
            </div>
        </nav>

        <main class="main pb-safe">{children()}</main>

        <LogoutConfirmationModal is_open=open_logout_dialog />
    }
}

#[component]
fn LogoutConfirmationModal(is_open: RwSignal<bool>) -> impl IntoView {
    let user_context = use_user_context();
    let logout_action = use_graphql_action(|_| DeleteSessionMutation::build(()));
    let toast_context = use_toast_context();
    let navigate = use_navigate();

    view! {
        <ConfirmationModal
            is_open
            on_accept=move |_| {
                logout_action.dispatch(());
                clear_session();
                user_context.clear();
                user_context.refetch();
                toast_context.info("Session finished");
                navigate("/login", Default::default());
                is_open.set(false);
            }
        >
            "Are you sure you want to logout?"
        </ConfirmationModal>
    }
}

#[component]
fn DropdownTrigger(#[prop(optional)] class: &'static str, children: Children) -> impl IntoView {
    view! {
        <button class=format!("dropdown-trigger {class}") role="button">
            {children()}

            <icons::ChevronDown class="size-4" />
        </button>
    }
}
