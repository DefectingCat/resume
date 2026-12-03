use leptos::prelude::*;
use leptos_use_color_mode::ColorMode;

#[component]
pub fn DarkMode() -> impl IntoView {
    let (mode, set_mode) = use_context::<(Signal<ColorMode>, WriteSignal<ColorMode>)>()
        .expect("cannot access color mode");
    let (show, set_show) = signal(false);

    view! {
        <div class="theme-control">
            <button
                type="button"
                class="resume-button"
                on:click=move |_| { set_show.set(!show.get()) }
                id="menu-button"
                aria-expanded="true"
                aria-haspopup="true"
            >
                Theme
                <svg
                    class="theme-arrow"
                    viewBox="0 0 20 20"
                    fill="currentColor"
                    aria-hidden="true"
                    data-slot="icon"
                >
                    <path
                        fill-rule="evenodd"
                        d="M5.22 8.22a.75.75 0 0 1 1.06 0L10 11.94l3.72-3.72a.75.75 0 1 1 1.06 1.06l-4.25 4.25a.75.75 0 0 1-1.06 0L5.22 9.28a.75.75 0 0 1 0-1.06Z"
                        clip-rule="evenodd"
                    />
                </svg>
            </button>

            <div
                class="theme-menu"
                class=("is-open", move || show.get())
                role="menu"
                aria-orientation="vertical"
                aria-labelledby="menu-button"
                tabindex="-1"
            >
                <div class="theme-options" role="none">
                    <a
                        href="#"
                        class="theme-option"
                        class=("is-selected", move || mode.get() == ColorMode::Auto)
                        role="menuitem"
                        on:click=move |_| set_mode.set(ColorMode::Auto)
                        tabindex="-1"
                        id="menu-item-0"
                    >
                        Auto
                    </a>
                    <a
                        href="#"
                        class="theme-option"
                        class=("is-selected", move || mode.get() == ColorMode::Dark)
                        on:click=move |_| set_mode.set(ColorMode::Dark)
                        role="menuitem"
                        tabindex="-1"
                        id="menu-item-1"
                    >
                        Dark
                    </a>
                    <a
                        href="#"
                        class="theme-option"
                        class=("is-selected", move || mode.get() == ColorMode::Light)
                        on:click=move |_| set_mode.set(ColorMode::Light)
                        role="menuitem"
                        tabindex="-1"
                        id="menu-item-2"
                    >
                        Light
                    </a>
                </div>
            </div>
        </div>
    }
}
