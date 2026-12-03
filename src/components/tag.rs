use leptos::prelude::*;

/// Tag component
#[component]
pub fn Tag(children: Children) -> impl IntoView {
    view! { <span class="stack-tag">{children()}</span> }
}
