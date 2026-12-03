use leptos::{html, prelude::*};
use leptos_use_color_mode::ColorMode;

const THEME_OPTIONS: [(ColorMode, &str); 3] = [
    (ColorMode::Auto, "跟随系统"),
    (ColorMode::Light, "浅色"),
    (ColorMode::Dark, "深色"),
];

fn option_id(index: usize) -> String {
    format!("theme-option-{index}")
}

#[component]
pub fn DarkMode() -> impl IntoView {
    let (mode, set_mode) = use_context::<(Signal<ColorMode>, WriteSignal<ColorMode>)>()
        .expect("cannot access color mode");
    let trigger = NodeRef::<html::Button>::new();
    let active_option = RwSignal::new(None::<usize>);
    let selected_option = move || {
        let mode = mode.get();
        THEME_OPTIONS
            .iter()
            .position(|(option, _)| *option == mode)
            .unwrap_or(0)
    };
    let select_option = move |index: usize| {
        set_mode.set(THEME_OPTIONS[index].0.clone());
        active_option.set(None);
    };

    view! {
        <div class="theme-control">
            <button
                node_ref=trigger
                type="button"
                class="theme-trigger"
                role="combobox"
                aria-label="主题"
                aria-describedby="theme-value"
                aria-controls="theme-options"
                aria-expanded=move || active_option.get().is_some().to_string()
                aria-activedescendant=move || active_option.get().map(option_id)
                on:click=move |_| {
                    if active_option.get_untracked().is_some() {
                        active_option.set(None);
                    } else {
                        if let Some(button) = trigger.get_untracked() {
                            let _ = button.focus();
                        }
                        active_option.set(Some(selected_option()));
                    }
                }
                on:blur=move |_| active_option.set(None)
                on:keydown=move |event| {
                    let active = active_option.get_untracked();
                    let last = THEME_OPTIONS.len() - 1;
                    match (event.key().as_str(), active) {
                        ("ArrowDown", _) => {
                            let next = active
                                .map_or_else(selected_option, |index| (index + 1).min(last));
                            active_option.set(Some(next));
                        }
                        ("ArrowUp", _) => {
                            active_option
                                .set(Some(active.map_or(0, |index| index.saturating_sub(1))));
                        }
                        ("Home", _) => active_option.set(Some(0)),
                        ("End", _) => active_option.set(Some(last)),
                        ("Escape", Some(_)) => active_option.set(None),
                        ("Enter" | " ", Some(index)) => select_option(index),
                        ("Tab", Some(index)) => {
                            select_option(index);
                            return;
                        }
                        _ => return,
                    }
                    event.prevent_default();
                }
            >
                <svg
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="1.75"
                    aria-hidden="true"
                >
                    <circle cx="12" cy="12" r="8" />
                    <path d="M12 4a8 8 0 0 1 0 16z" fill="currentColor" />
                </svg>
                <span id="theme-value">{move || THEME_OPTIONS[selected_option()].1}</span>
                <svg
                    class="theme-chevron"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="1.75"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    aria-hidden="true"
                >
                    <path d="m7 10 5 5 5-5" />
                </svg>
            </button>
            <ul
                id="theme-options"
                class="theme-menu"
                role="listbox"
                aria-label="主题"
                hidden=move || active_option.get().is_none()
                on:mousedown=move |event| event.prevent_default()
            >
                {THEME_OPTIONS
                    .into_iter()
                    .enumerate()
                    .map(|(index, (_, label))| {
                        view! {
                            <li
                                id=option_id(index)
                                class="theme-option"
                                role="option"
                                aria-selected=move || (selected_option() == index).to_string()
                                class:theme-option-active=move || active_option.get() == Some(index)
                                on:mouseenter=move |_| active_option.set(Some(index))
                                on:click=move |_| select_option(index)
                            >
                                <span>{label}</span>
                                <svg
                                    viewBox="0 0 24 24"
                                    fill="none"
                                    stroke="currentColor"
                                    stroke-width="2"
                                    stroke-linecap="round"
                                    stroke-linejoin="round"
                                    aria-hidden="true"
                                >
                                    <path d="m5 12 4 4L19 6" />
                                </svg>
                            </li>
                        }
                    })
                    .collect::<Vec<_>>()}
            </ul>
        </div>
    }
}
