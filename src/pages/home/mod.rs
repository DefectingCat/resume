use components::{
    dark_mode::DarkMode, download::Download, person_info::PersonInfo, project_info::ProjectInfo,
};
use leptos::prelude::*;
use leptos_meta::*;

pub mod components;

#[component]
pub fn Home() -> impl IntoView {
    view! {
        <Title text="RUA" />
        <main class="resume">
            <div
                class="resume-controls"
                role="group"
                aria-label="简历工具"
                data-html2canvas-ignore=""
            >
                <DarkMode />
                <Download />
            </div>
            <div class="resume-content" id="content">
                <div class="profile-panel">
                    <PersonInfo />
                </div>
                <div class="experience-panel">
                    <ProjectInfo />
                </div>
            </div>
        </main>
    }
}
