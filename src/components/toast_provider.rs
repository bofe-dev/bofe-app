use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::enums::AlertType;
use crate::hooks::ToastContext;
use crate::utils::sleep;

use super::Alert;

#[component]
fn ToastAlert(alert_type: AlertType, children: Children, #[prop(into)] on_close: Callback<()>) -> impl IntoView {
    let is_hidden = RwSignal::new(false);

    let close = move || async move {
        is_hidden.set(true);
        sleep(300).await;
        on_close.run(());
    };

    Effect::new(move || {
        spawn_local(async move {
            sleep(5000).await;
            close().await;
        });
    });

    view! {
        <Alert alert_type=alert_type class="transition-all duration-250" class:opacity-1=is_hidden>
            <div class="flex items-center justify-between gap-4">
                <span>{children()}</span>

                <button
                    class="btn btn-sm btn-circle btn-ghost"
                    on:click=move |_| {
                        spawn_local(async move {
                            close().await;
                        });
                    }
                >
                    "✕"
                </button>
            </div>
        </Alert>
    }
}

#[component]
pub fn ToastProvider(children: Children) -> impl IntoView {
    let alerts = RwSignal::new(vec![]);

    provide_context(ToastContext(alerts));

    view! {
        {children()}

        <div class="toast z-1000">
            <For each=move || alerts.get() key=|toast| toast.0 let((id, alert_type, content))>
                <ToastAlert
                    alert_type=alert_type
                    on_close=move |_| {
                        alerts
                            .update(|alerts| {
                                alerts.retain(|(i, _, _)| *i != id);
                            });
                    }
                >
                    {content}
                </ToastAlert>
            </For>
        </div>
    }
}
