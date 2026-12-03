use leptos::prelude::*;

use crate::components::tag::Tag;

/// Project experience card
#[component]
pub fn ProjectCard(
    project_title: &'static str,
    project_tag: &'static str,
    project_stack: Vec<&'static str>,
    project_description: &'static str,
    project_duty: &'static str,
    project_duties: Vec<&'static str>,
) -> impl IntoView {
    view! {
        <div class="project-card">
            <div class="project-header">
                <h3 class="project-title">{project_title}</h3>
                <span class="project-category">{project_tag}</span>
            </div>
            <div class="project-stack" aria-label="主要技术栈">
                {project_stack
                    .into_iter()
                    .map(|stack| view! { <Tag>{stack}</Tag> })
                    .collect::<Vec<_>>()}
            </div>
            <div class="project-field">
                <span class="project-label">"项目描述："</span>
                <span class="project-text">{project_description}</span>
            </div>
            <div class="project-duty">
                <span class="project-label">"项目职责："</span>
                <span class="project-text">{project_duty}</span>
            </div>
            <div class="project-duty-list">
                <ul>
                    {project_duties
                        .into_iter()
                        .map(|duty| view! { <li>{duty}</li> })
                        .collect::<Vec<_>>()}
                </ul>
            </div>
        </div>
    }
}
