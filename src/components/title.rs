use leptos::prelude::*;

/// Title component
#[component]
pub fn Title(children: Children) -> impl IntoView {
    view! { <h2 class="section-title">{children()}</h2> }
}
