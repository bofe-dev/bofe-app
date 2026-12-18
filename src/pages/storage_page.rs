use bytesize::ByteSize;
use cynic::{GraphQlResponse, MutationBuilder};
use leptos::either::EitherOf3;
use leptos::ev::Targeted;
use leptos::prelude::*;
use leptos_meta::Title;
use web_sys::{Event, HtmlInputElement};

use crate::components::{ConfirmationModal, H1, H2, Modal, StorageBar};
use crate::graphql::fragments::CurrentUserFragment;
use crate::graphql::mutations::*;
use crate::graphql::scalars::Money;
use crate::graphql::variables::*;
use crate::hooks::{use_file_manager_context, use_graphql_action, use_toast_context, use_user_context};
use crate::icons::lucide;

const HOURS_IN_MONTH: u64 = 725;

fn get_monthly_price(total_space: ByteSize, free_quota: ByteSize, price_byte_hour: Money) -> String {
    let price = if total_space > free_quota {
        price_byte_hour * (total_space - free_quota).0 * HOURS_IN_MONTH
    } else {
        Money::zero()
    };

    format!("$ {price} / month")
}

#[component]
pub fn StoragePage() -> impl IntoView {
    let user_context = use_user_context();
    let file_manager_context = use_file_manager_context();

    Effect::new({
        let user_context = user_context.clone();
        move || {
            user_context.refetch();
            file_manager_context.moving_file_node.set(None);
            file_manager_context.destination_folder.set(None);
            file_manager_context.destination_is_valid.set(false);
        }
    });

    view! {
        <Title text="Storage" />

        <H1>"Storage"</H1>

        <section class="mx-auto w-full max-w-4xl">
            <div class="rounded-box border border-base-300 bg-base-100 p-6">
                <StorageBar class="w-full" />
            </div>
        </section>

        <section class="mx-auto mt-6 w-full max-w-4xl">
            <div class="rounded-box border border-base-300 bg-base-100 p-6">
                <Transition>
                    {move || {
                        user_context
                            .resource
                            .with(|result| {
                                result
                                    .as_ref()
                                    .and_then(|result| result.as_ref().ok())
                                    .flatten()
                                    .map(|user| view! { <SubscriptionSection user=user.clone() /> })
                            })
                    }}
                </Transition>

            </div>
        </section>
    }
}

#[component]
fn SubscriptionSection(user: CurrentUserFragment) -> impl IntoView {
    let open_upgrade_modal = RwSignal::new(false);
    let open_update_modal = RwSignal::new(false);
    let open_cancel_modal = RwSignal::new(false);
    let open_restore_modal = RwSignal::new(false);

    view! {
        <H2>"Current subscription"</H2>

        <p class="mt-4">"You have "<b>{user.total_space.as_gib() as u32} " GiB"</b> " of total space."</p>

        {if user.polar_subscription_is_active && user.polar_subscription_is_canceled
            && let Some(ref ends_at) = user.polar_subscription_ends_at
        {
            EitherOf3::A(
                view! {
                    <p class="mt-4">
                        "Your subscription has been canceled and will end on "<b>{ends_at.to_string()}</b>"."
                    </p>

                    <button
                        class="btn btn-outline mt-4"
                        role="button"
                        on:click=move |_| {
                            open_restore_modal.set(true);
                        }
                    >
                        <lucide::StarPlus />

                        "Restore your subscription"
                    </button>
                },
            )
        } else if user.polar_subscription_is_active {
            EitherOf3::B(
                view! {
                    <p class="mt-4">
                        <b>{user.free_quota.as_gib() as u32} " GiB"</b>
                        " are free of charge."
                    </p>

                    <p class="mt-4">
                        "When you exceed your free quota, you'll be charged ≈ "
                        <b>{get_monthly_price(user.total_space, user.free_quota, user.price_byte_hour.clone())}</b>
                    </p>

                    <div class="mt-4 flex gap-4">
                        <button
                            class="btn btn-outline"
                            role="button"
                            on:click=move |_| {
                                open_update_modal.set(true);
                            }
                        >
                            <lucide::StarPlus />

                            "Update your subscription"
                        </button>

                        <button
                            class="btn btn-error"
                            role="button"
                            disabled=!user.polar_subscription_is_cancelable
                            on:click=move |_| {
                                open_cancel_modal.set(true);
                            }
                        >
                            <lucide::StarX />

                            "Cancel your subscription"
                        </button>
                    </div>
                },
            )
        } else {
            EitherOf3::C(
                view! {
                    <p class="mt-4">
                        "Upgrade now up to " <b>{user.max_quota.as_gib() as u32} " GiB"</b>
                        ". And pay just what you use."
                    </p>

                    <button
                        class="btn btn-primary mt-4 ml-auto"
                        role="button"
                        on:click=move |_| {
                            open_upgrade_modal.set(true);
                        }
                    >
                        <lucide::StarPlus />

                        "Upgrade your subscription"
                    </button>
                },
            )
        }}

        <UpgradeSubscriptionModal is_open=open_upgrade_modal user=user.clone() />
        <UpdateSubscriptionModal is_open=open_update_modal user=user />
        <CancelSubscriptionConfirmationModal is_open=open_cancel_modal />
        <RestoreSubscriptionConfirmationModal is_open=open_restore_modal />
    }
}

#[component]
fn UpgradeSubscriptionModal(is_open: RwSignal<bool>, user: CurrentUserFragment) -> impl IntoView {
    let toast_context = use_toast_context();

    let checkout_action = use_graphql_action(CreatePolarCheckoutForSubscriptionMutation::build);
    let checkout_action_value = checkout_action.value();

    Effect::new(move || {
        let Some(ref result) = *checkout_action_value.read() else {
            return;
        };

        match result {
            Ok(GraphQlResponse { data: Some(data), .. }) => {
                let checkout_session_url = data.create_polar_checkout_for_subscription.url.as_str();

                #[cfg(not(feature = "tauri"))]
                if window().location().set_href(checkout_session_url).is_err() {
                    toast_context.error("Could not open the checkout page");
                }

                #[cfg(feature = "tauri")]
                {
                    let checkout_session_url = checkout_session_url.to_owned();
                    let toast_context = toast_context.clone();

                    leptos::task::spawn_local(async move {
                        if crate::tauri_client::opener::open_url(&checkout_session_url, Some("inAppBrowser"))
                            .await
                            .is_err()
                        {
                            toast_context.error("Could not open the checkout page");
                        }
                    });
                }
            }
            Ok(_) | Err(_) => toast_context.error("Could not create a checkout session"),
        }
    });

    let total_space = RwSignal::new(user.min_quota);

    let on_input = move |event: Targeted<Event, HtmlInputElement>| {
        if let Ok(value) = event.target().value().parse::<u64>()
            && value >= user.min_quota.as_gib() as u64
            && value <= user.max_quota.as_gib() as u64
        {
            total_space.set(ByteSize::gib(value));
        } else {
            total_space.set(user.min_quota);
        }
    };

    view! {
        <Modal is_open=is_open class="max-w-160">
            <H2>"Upgrade your subscription"</H2>

            <p class="mt-4">
                "Choose a new storage capacity that adjusts to your needs. You'll just pay for what you use."
            </p>

            <div class="flex w-full gap-4 mt-4">
                <input
                    class="range range-primary flex-1"
                    type="range"
                    min=user.min_quota.as_gib()
                    max=user.max_quota.as_gib()
                    step="1"
                    disabled=move || checkout_action.pending().get()
                    value=move || total_space.with(|value| value.as_gib())
                    on:input:target=on_input
                />

                <span class="text-lg font-bold">{move || total_space.with(|value| value.as_gib() as u32)} " GiB"</span>
            </div>

            <div class="mt-4">
                <div class="text-sm">
                    <p class="my-1">
                        <b>{move || total_space.with(|value| value.as_gib() as u32)}</b>
                        " GiB selected"
                    </p>

                    <p class="my-1">
                        <b>{user.free_quota.as_gib() as u32}</b>
                        " GiB are free of charge "
                    </p>

                    <p class="my-1">
                        "When you exceed your free quota, you'll be charged ≈ "
                        <b>
                            {
                                let price_byte_hour = user.price_byte_hour.clone();
                                move || get_monthly_price(*total_space.read(), user.free_quota, price_byte_hour.clone())
                            }
                        </b>
                    </p>
                </div>

                <button
                    class="btn btn-primary mt-4 float-right"
                    role="button"
                    disabled=move || {
                        total_space
                            .with(|value| {
                                *value == user.total_space || *value < user.min_quota || *value > user.max_quota
                            }) || checkout_action.pending().get()
                    }
                    on:click=move |_| {
                        checkout_action
                            .dispatch(CreatePolarCheckoutForSubscriptionMutationVariables {
                                total_space: *total_space.read(),
                            });
                    }
                >
                    <lucide::ShoppingCart />

                    "Go to checkout"
                </button>
            </div>
        </Modal>
    }
}

#[component]
fn UpdateSubscriptionModal(is_open: RwSignal<bool>, user: CurrentUserFragment) -> impl IntoView {
    let user_context = use_user_context();
    let toast_context = use_toast_context();

    let update_action = use_graphql_action(UpdateTotalSpaceMutation::build);
    let update_action_value = update_action.value();

    Effect::new(move || {
        let Some(ref result) = *update_action_value.read() else {
            return;
        };

        match result {
            Ok(GraphQlResponse { data: Some(_), .. }) => {
                is_open.set(false);
                user_context.refetch();
                toast_context.success("Subscription updated successfully");
            }
            Ok(GraphQlResponse {
                errors: Some(errors), ..
            }) => {
                toast_context.error(errors.first().map_or_else(
                    || "Failed to update subscription".to_owned(),
                    |error| error.message.clone(),
                ));
            }
            _ => toast_context.error("Failed to update subscription"),
        }
    });

    let total_space = RwSignal::new(user.total_space);

    let on_input = move |event: Targeted<Event, HtmlInputElement>| {
        if let Ok(value) = event.target().value().parse::<u64>()
            && value >= user.min_quota.as_gib() as u64
            && value <= user.max_quota.as_gib() as u64
        {
            total_space.set(ByteSize::gib(value));
        } else {
            total_space.set(user.total_space);
        }
    };

    view! {
        <Modal is_open=is_open class="max-w-160">
            <H2>"Update your subscription"</H2>

            <p class="mt-4">
                "Choose a new storage capacity that adjusts to your needs. You'll just pay for what you use."
            </p>

            <div class="flex w-full gap-4 mt-4">
                <input
                    class="range range-primary flex-1"
                    type="range"
                    min=user.min_quota.as_gib()
                    max=user.max_quota.as_gib()
                    step="1"
                    disabled=move || update_action.pending().get()
                    value=move || total_space.with(|value| value.as_gib())
                    on:input:target=on_input
                />

                <span class="text-lg font-bold">{move || total_space.with(|value| value.as_gib() as u32)} " GiB"</span>
            </div>

            <div class="mt-4">
                <div class="text-sm">
                    <p class="my-1">
                        <b>{move || total_space.with(|value| value.as_gib() as u32)}</b>
                        " GiB selected"
                    </p>

                    <p class="my-1">
                        <b>{user.free_quota.as_gib() as u32}</b>
                        " GiB are free of charge "
                    </p>

                    <p class="my-1">
                        "When you exceed your free quota, you'll be charged ≈ "
                        <b>
                            {
                                let price_byte_hour = user.price_byte_hour.clone();
                                move || get_monthly_price(*total_space.read(), user.free_quota, price_byte_hour.clone())
                            }
                        </b>
                    </p>
                </div>

                <button
                    class="btn btn-primary mt-4 float-right"
                    role="button"
                    disabled=move || {
                        total_space.with(|value| *value == user.total_space) || update_action.pending().get()
                    }
                    on:click=move |_| {
                        update_action
                            .dispatch(UpdateTotalSpaceMutationVariables {
                                total_space: *total_space.read(),
                            });
                    }
                >
                    <lucide::StarPlus />

                    "Update subscription"
                </button>
            </div>
        </Modal>
    }
}

#[component]
fn RestoreSubscriptionConfirmationModal(is_open: RwSignal<bool>) -> impl IntoView {
    let user_context = use_user_context();
    let toast_context = use_toast_context();

    let restore_action = use_graphql_action(RestorePolarSubscriptionMutation::build);
    let restore_action_value = restore_action.value();

    Effect::new(move || {
        let Some(ref result) = *restore_action_value.read() else {
            return;
        };

        match result {
            Ok(GraphQlResponse { data: Some(_), .. }) => {
                user_context.refetch();
                toast_context.success("Subscription restored successfully");
            }
            Ok(GraphQlResponse {
                errors: Some(errors), ..
            }) => {
                toast_context.error(errors.first().map_or_else(
                    || "Failed to restore subscription".to_owned(),
                    |error| error.message.clone(),
                ));
            }
            _ => toast_context.error("Failed to restore subscription"),
        }

        is_open.set(false);
    });

    view! {
        <ConfirmationModal
            is_open=is_open
            on_accept=move |_| {
                restore_action.dispatch(());
            }
        >
            "Are you sure you want to restore your subscription?"
        </ConfirmationModal>
    }
}

#[component]
fn CancelSubscriptionConfirmationModal(is_open: RwSignal<bool>) -> impl IntoView {
    let user_context = use_user_context();
    let toast_context = use_toast_context();

    let cancel_action = use_graphql_action(CancelPolarSubscriptionMutation::build);
    let cancel_action_value = cancel_action.value();

    Effect::new({
        let user_context = user_context.clone();
        move || {
            let Some(ref result) = *cancel_action_value.read() else {
                return;
            };

            match result {
                Ok(GraphQlResponse { data: Some(_), .. }) => {
                    user_context.refetch();
                    toast_context.success("Subscription canceled successfully");
                }
                Ok(GraphQlResponse {
                    errors: Some(errors), ..
                }) => {
                    toast_context.error(errors.first().map_or_else(
                        || "Failed to cancel subscription".to_owned(),
                        |error| error.message.clone(),
                    ));
                }
                _ => toast_context.error("Failed to cancel subscription"),
            }

            is_open.set(false);
        }
    });

    view! {
        <ConfirmationModal
            is_open=is_open
            on_accept=move |_| {
                cancel_action.dispatch(());
            }
        >
            "Are you sure you want to cancel your subscription?"
        </ConfirmationModal>
    }
}
