use leptos::prelude::*;

use crate::hooks::use_user_context;

#[component]
pub fn StorageBar(#[prop(optional)] class: &'static str) -> impl IntoView {
    let user_context = use_user_context();

    view! {
        <Transition>
            {move || {
                user_context
                    .resource
                    .with(|result| {
                        result
                            .as_ref()
                            .and_then(|result| result.as_ref().ok())
                            .flatten()
                            .map(|user| {
                                let max = user.total_space.as_u64().max(1);
                                let value = user.used_space.as_u64().min(max);

                                view! {
                                    <div class=class>

                                        <progress class="progress progress-primary w-full" value=value max=max />

                                        <div class="flex justify-between gap-2 text-xs">
                                            <span>{format!("{} used", user.used_space)}</span>

                                            <span>{format!("{} total", user.total_space)}</span>
                                        </div>
                                    </div>
                                }
                            })
                    })
            }}
        </Transition>
    }
}
