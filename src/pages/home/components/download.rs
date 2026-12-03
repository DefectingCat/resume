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
            disabled=move || download_loading.get()
            aria-busy=move || download_loading.get().to_string()
        >
            <svg
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="1.75"
                stroke-linecap="round"
                stroke-linejoin="round"
                aria-hidden="true"
            >
                <path d="M12 3v12m-4-4 4 4 4-4M5 16v4h14v-4" />
            </svg>
            <span>
                {move || if download_loading.get() { "生成中…" } else { "下载 PDF" }}
            </span>
        </button>
    }
}
