use leptos::prelude::*;
use leptos_meta::Title;
use leptos_use_color_mode::{ColorMode, UseColorModeReturn};

use crate::components::{H1, H2};
use crate::hooks::use_color_mode;
use crate::icons::lucide;

#[component]
pub fn SettingsGeneralPage() -> impl IntoView {
    let UseColorModeReturn { store, set_mode, .. } = use_color_mode();

    view! {
        <Title text="General settings" />

        <H1>"General settings"</H1>

        <H2>"Appearance"</H2>

        <div class="flex gap-2">
            <button
                class="btn btn-outline"
                class:btn-active=move || store.get() == ColorMode::Light
                on:click=move |_| { set_mode.set(ColorMode::Light) }
            >
                <lucide::Sun />
                <span class="max-sm:hidden">"Light"</span>
            </button>

            <button
                class="btn btn-outline"
                class:btn-active=move || store.get() == ColorMode::Dark
                on:click=move |_| { set_mode.set(ColorMode::Dark) }
            >
                <lucide::Moon />
                <span class="max-sm:hidden">"Dark"</span>
            </button>

            <button
                class="btn btn-outline"
                class:btn-active=move || store.get() == ColorMode::Auto
                on:click=move |_| { set_mode.set(ColorMode::Auto) }
            >
                <lucide::SunMoon />
                <span class="max-sm:hidden">"System"</span>
            </button>
        </div>
    }
}
