use components::{
    dark_mode::DarkMode,
    download::Download,
    person_info::{PersonInfo, ProfileDetails},
    project_info::ProjectInfo,
};
use leptos::prelude::*;
use leptos_meta::*;

pub mod components;

#[component]
pub fn Home() -> impl IntoView {
    view! {
        <Title text="李林军 · 全栈开发工程师" />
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
            <article class="resume-content" id="content" aria-labelledby="resume-name">
                <PersonInfo />
                <div class="resume-columns">
                    <div class="experience-panel">
                        <ProjectInfo />
                    </div>
                    <aside class="profile-panel" aria-label="技能、教育与个人评价">
                        <ProfileDetails />
                    </aside>
                </div>
            </article>
        </main>
    }
}
