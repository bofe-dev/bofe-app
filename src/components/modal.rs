use std::sync::LazyLock;

use leptos::either::Either;
use leptos::ev::{keydown, popstate};
use leptos::prelude::*;
use leptos::task::spawn_local;
use web_sys::wasm_bindgen::JsValue;

use crate::utils::sleep;

static STATE_MODAL_OPEN: LazyLock<JsValue> = LazyLock::new(|| JsValue::from_str("modal_open"));

fn push_history_state() {
    if let Ok(history) = window().history()
        && history.state() != Ok(STATE_MODAL_OPEN.clone())
    {
        let _ = history.push_state(&STATE_MODAL_OPEN, "");
    }
}

#[component]
pub fn ConfirmationModal(
    is_open: RwSignal<bool>,
    #[prop(into)] on_accept: Callback<()>,
    #[prop(into, optional)] on_cancel: Option<Callback<()>>,
    #[prop(into, optional)] on_close: Option<Callback<()>>,
    children: ChildrenFn,
) -> impl IntoView {
    let children_store = StoredValue::new(children);
    let is_accepted = RwSignal::new(false);

    view! {
        <Modal
            is_closable=false
            is_open
            on_close=move |_| {
                is_accepted.set(false);
                if let Some(on_close) = on_close {
                    on_close.run(())
                }
            }
        >
            <div>{children_store.read_value()()}</div>

            <div class="modal-action">
                <button
                    class="btn"
                    disabled=is_accepted
                    on:click=move |event| {
                        event.prevent_default();
                        if !*is_accepted.read_untracked() {
                            is_open.set(false);
                            if let Some(on_cancel) = on_cancel {
                                on_cancel.run(());
                            }
                        }
                    }
                >
                    "Cancel"
                </button>

                <button
                    class="btn btn-primary"
                    disabled=is_accepted
                    on:click=move |event| {
                        event.prevent_default();
                        if !*is_accepted.read_untracked() {
                            is_accepted.set(true);
                            on_accept.run(());
                        }
                    }
                >
                    {move || {
                        if *is_accepted.read_untracked() {
                            Either::Left(view! { <span class="loading loading-spinner" /> })
                        } else {
                            Either::Right("Accept")
                        }
                    }}

                </button>
            </div>
        </Modal>
    }
}

#[component]
pub fn Modal(
    #[prop(optional)] class: &'static str,
    is_open: RwSignal<bool>,
    #[prop(default = true)] is_closable: bool,
    #[prop(into, optional)] on_open: Option<Callback<()>>,
    #[prop(into, optional)] on_close: Option<Callback<()>>,
    children: ChildrenFn,
) -> impl IntoView {
    let is_mounted = RwSignal::new(*is_open.read_untracked());
    let children_store = StoredValue::new(children);

    Effect::watch(
        move || (*is_open.read(), *is_mounted.read()),
        move |(open, mounted), _, _| {
            match (*open, *mounted) {
                (true, false) => {
                    // Is opening

                    push_history_state();

                    spawn_local(async move {
                        sleep(5).await;
                        is_mounted.set(true);
                        if let Some(on_open) = on_open {
                            sleep(300).await;
                            on_open.run(());
                        }
                    })
                }
                (false, true) => {
                    // Is closing

                    if let Ok(history) = window().history()
                        && history.state() == Ok(STATE_MODAL_OPEN.clone())
                    {
                        let _ = history.back();
                    }

                    if let Some(on_close) = on_close {
                        on_close.run(());
                    }

                    spawn_local(async move {
                        sleep(300).await;
                        is_mounted.set(false);
                    });
                }
                _ => {}
            }
        },
        true,
    );

    view! {
        <Show when=move || {
            *is_open.read() || *is_mounted.read()
        }>
            {move || {
                let pop_handle = window_event_listener(
                    popstate,
                    move |_| {
                        if !*is_open.read_untracked() {
                            return;
                        }
                        if is_closable {
                            is_open.set(false)
                        } else {
                            push_history_state();
                        }
                    },
                );
                on_cleanup(|| pop_handle.remove());
                let esc_handle = window_event_listener(
                    keydown,
                    move |event| {
                        if is_closable && event.key() == "Escape" && *is_open.read_untracked() {
                            event.prevent_default();
                            is_open.set(false);
                        }
                    },
                );
                on_cleanup(|| esc_handle.remove());

                view! {
                    <dialog class="modal" class:modal-open=move || *is_open.read() && *is_mounted.read()>
                        <div class=format!("modal-box {class}")>
                            <Show when=move || is_closable>
                                <button class="modal-close" on:click=move |_| is_open.set(false)>
                                    "✕"
                                </button>
                            </Show>

                            {children_store.read_value()()}
                        </div>

                        <Show when=move || is_closable>
                            <div class="modal-backdrop" on:click=move |_| is_open.set(false) />
                        </Show>
                    </dialog>
                }
            }}
        </Show>
    }
}
