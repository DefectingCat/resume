use leptos::{either::Either, prelude::*};
use leptos_meta::*;
use leptos_use_color_mode::{UseColorModeOptions, UseColorModeReturn, use_color_mode_with_options};
use wasm_bindgen::prelude::*;

use crate::{consts::COLOR_MODE, pages::home::Home};

#[wasm_bindgen(module = "/public/js/index.js")]
extern "C" {
    #[wasm_bindgen(catch)]
    pub async fn download() -> Result<JsValue, JsValue>;
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    // Dark mode
    let UseColorModeReturn { mode, set_mode, .. } = use_color_mode_with_options(
        UseColorModeOptions::default()
            .emit_auto(true)
            .attribute("data-theme")
            .custom_modes(COLOR_MODE.iter().map(|m| m.to_string()).collect::<_>()),
    );
    provide_context((mode, set_mode));

    if matches!(location().pathname().as_deref(), Ok("" | "/")) {
        Either::Left(view! { <Home /> })
    } else {
        Either::Right("Page not found.")
    }
}
