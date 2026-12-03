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
            class="resume-button download-button"
            id="menu-button"
            aria-expanded="true"
            aria-haspopup="true"
            on:click=move |_| {
                download_img_action.dispatch(());
            }
            disabled=move || download_loading
        >
            Download
            <img
                alt="loading"
                src="/public/svg/loading.svg"
                class="download-spinner"
            />
        </button>
    }
}
