use topcoat::{
    Result,
    context::Cx,
    router::page,
    view::{View, view},
};

use super::{
    project_entry::project_entry,
    shell::{CONTENT_ID, search_bar, section_heading, side_group, sidebar},
};
use crate::{
    projects::{EXPERIMENTS, FEATURED, PRODUCTS, Project},
    seo,
};

const SECTIONS: &[(&str, &str, &[Project])] = &[
    ("featured", "Featured projects", FEATURED),
    ("products", "Products & tools", PRODUCTS),
    ("experiments", "Games & experiments", EXPERIMENTS),
];

#[page(
    "/(site)/projects",
    with(seo::page(
        "Rust Projects, Apps and Developer Tools",
        "Explore Rust-DD projects: stochastic-rs, Tako, embedded-dht-rs, rsql, candding, metal-oxide, React Native libraries, TurboEncode and the Amnézia game restoration.",
    ))
)]
async fn projects_page(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        search_bar()
        sidebar(
            side_group(
                title: "Sections",
                for (id, title, _) in SECTIONS {
                    <li><a href=(format!("#{id}")) class="side-link">(*title)</a></li>
                }
            )
            for (_, title, projects) in SECTIONS {
                side_group(
                    title: *title,
                    for project in *projects {
                        <li>
                            <a
                                href=(format!("#{}", project.name))
                                class="side-link side-code text-mod"
                            >
                                (project.name)
                            </a>
                        </li>
                    }
                )
            }
        )
        <main id=(CONTENT_ID) tabindex="-1" class="shell-main">
            <p class="doc-path">
                <a href="/" class="text-mod">"rust_dd"</a>
                "::"
                <span class="text-mod">"projects"</span>
            </p>
            <div class="doc-title">
                <h1 class="doc-h1">
                    "Module "
                    <span class="text-mod">"projects"</span>
                </h1>
                <a href="/opensource" class="doc-source">"Open-source index"</a>
            </div>
            <p class="doc-lead">
                "Rust libraries, applications and experiments from Rust-DD."
            </p>
            for (id, title, projects) in SECTIONS {
                <section aria-labelledby=(*id)>
                    section_heading(id: id, title: title)
                    <div
                        class=(if *id == "featured" {
                            "project-list project-list-featured"
                        } else {
                            "project-list"
                        })
                    >
                        for project in *projects {
                            project_entry(project: project)
                        }
                    </div>
                </section>
            }
        </main>
    })
}
