use leptos::prelude::*;

/// Tag component
#[component]
pub fn Tag(children: Children) -> impl IntoView {
    view! {
        <div class="stack-tag">
            {children()}
        </div>
    }
}
