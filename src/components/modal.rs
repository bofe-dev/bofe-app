use leptos::{prelude::*, task::spawn_local};

use crate::utils::sleep;

#[component]
pub fn ConfirmationModal(
    is_open: RwSignal<bool>,
    #[prop(into)] on_accept: Callback<()>,
    #[prop(into, optional)] on_cancel: Option<Callback<()>>,
    children: ChildrenFn,
) -> impl IntoView {
    let children_store = StoredValue::new(children);

    view! {
        <Modal is_closable=false is_open>
            <div>{children_store.read_value()()}</div>

            <div class="modal-action">
                <button
                    class="btn"
                    on:click=move |event| {
                        event.prevent_default();
                        is_open.set(false);
                        if let Some(on_cancel) = on_cancel {
                            on_cancel.run(());
                        }
                    }
                >
                    "Cancel"
                </button>

                <button
                    class="btn btn-primary"
                    on:click=move |event| {
                        event.prevent_default();
                        is_open.set(false);
                        on_accept.run(());
                    }
                >
                    "Accept"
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

    Effect::new(move || {
        if !*is_open.read() && *is_mounted.read() {
            if let Some(on_close) = on_close {
                on_close.run(());
            }

            spawn_local(async move {
                sleep(300).await;
                is_mounted.set(false);
            });
        }
    });

    view! {
        <Show when=move || {
            *is_open.read() || *is_mounted.read()
        }>
            {move || {
                Effect::new(move |_| {
                    spawn_local(async move {
                        sleep(5).await;
                        is_mounted.set(true);
                        if let Some(on_open) = on_open {
                            sleep(300).await;
                            on_open.run(());
                        }
                    })
                });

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
