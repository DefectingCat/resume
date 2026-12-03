use leptos::prelude::*;

/// Title component
#[component]
pub fn Title(children: Children) -> impl IntoView {
    view! {
        <div class="section-title">
            {children()}
        </div>
    }
}
