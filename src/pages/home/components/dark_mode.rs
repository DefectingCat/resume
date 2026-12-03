use leptos::prelude::*;
use leptos_use_color_mode::ColorMode;

#[component]
pub fn DarkMode() -> impl IntoView {
    let (mode, set_mode) = use_context::<(Signal<ColorMode>, WriteSignal<ColorMode>)>()
        .expect("cannot access color mode");

    view! {
        <label class="theme-control">
            <span class="theme-label">"主题"</span>
            <select
                class="theme-select"
                on:change=move |event| set_mode.set(ColorMode::from(event_target_value(&event)))
            >
                <option value="auto" prop:selected=move || mode.get() == ColorMode::Auto>
                    "跟随系统"
                </option>
                <option value="light" prop:selected=move || mode.get() == ColorMode::Light>
                    "浅色"
                </option>
                <option value="dark" prop:selected=move || mode.get() == ColorMode::Dark>
                    "深色"
                </option>
            </select>
        </label>
    }
}
