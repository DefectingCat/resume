use leptos::{logging, prelude::*};

use crate::app::download;

#[component]
pub fn Download() -> impl IntoView {
    async fn download_img() {
        download()
            .await
            .map_err(|e| logging::error!("download error: {e:?}"))
            .ok();
    }
    let download_img_action: Action<(), ()> = Action::new_unsync(|_: &()| download_img());
    let download_loading = download_img_action.pending();

    view! {
        <button
            type="button"
            class="download-button"
            on:click=move |_| {
                download_img_action.dispatch(());
            }
            disabled=move || download_loading
            aria-busy=move || download_loading.get().to_string()
        >
            {move || if download_loading.get() { "生成中…" } else { "下载 PDF" }}
        </button>
    }
}
