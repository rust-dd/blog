use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

use crate::projects::Project;

#[component]
pub async fn project_entry(cx: &Cx, project: &Project, #[default] stars: Option<u32>) -> Result<impl View> {
    Ok(view! {
        <article
            id=(project.name)
            class="project-entry"
            aria-labelledby=(format!("{}-title", project.name))
        >
            <header class="project-heading">
                <h3 id=(format!("{}-title", project.name)) class="project-name">
                    <a
                        class="doc-anchor"
                        href=(format!("#{}", project.name))
                        aria-label=(format!("Link to {}", project.name))
                    >
                        "§"
                    </a>
                    <a href=(project.url) rel="noopener noreferrer" target="_blank">
                        (project.name)
                    </a>
                </h3>
                <p class="project-meta">
                    <span>(project.kind)</span>
                    if let Some(stars) = stars {
                        <span class="project-stars">
                            (stars)
                            " stars"
                        </span>
                    }
                </p>
            </header>
            <div class="project-body">
                <p class="project-description">(project.description)</p>
                <p class="project-links">
                    <a
                        href=(project.url)
                        rel="noopener noreferrer"
                        target="_blank"
                        aria-label=(format!("{}: {}", project.action, project.name))
                    >
                        (project.action)
                    </a>
                    if let Some(repository) = project.repository {
                        <a
                            href=(repository)
                            rel="noopener noreferrer"
                            target="_blank"
                            aria-label=(format!("View source: {}", project.name))
                        >
                            "Source"
                        </a>
                    }
                </p>
            </div>
        </article>
    })
}
