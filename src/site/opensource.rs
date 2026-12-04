use std::collections::BTreeMap;

use topcoat::{
    Result,
    context::Cx,
    router::page,
    view::{View, view},
};

use super::{
    project_entry::project_entry,
    repo_stars,
    shell::{CONTENT_ID, search_bar, section_heading, side_group, sidebar},
};
use crate::{
    projects::{AMNEZIA, FEATURED},
    repos::{self, OssProject, PROJECTS},
    seo,
};

#[page(
    "/(site)/opensource",
    with(seo::page(
        "Open-Source Rust Crates and Tools",
        "Open-source Rust from Rust-DD: stochastic-rs, Tako, candding, the Amnézia game restoration, metal-oxide GPU kernels, sensor drivers and CLI tools.",
    ))
)]
async fn open_source(cx: &Cx) -> Result<impl View> {
    let stars = repo_stars(cx).await;
    let stars_of = |name: &str| repos::find(name).map(|repo| repo.stars(stars));
    let mut sorted = PROJECTS.iter().collect::<Vec<&OssProject>>();
    sorted.sort_by(|a, b| b.stars(stars).cmp(&a.stars(stars)).then_with(|| a.name.cmp(b.name)));
    let total_stars = PROJECTS.iter().map(|project| project.stars(stars)).sum::<u32>();
    let mut languages = BTreeMap::<&str, usize>::new();
    for project in PROJECTS {
        *languages.entry(project.language).or_default() += 1;
    }

    Ok(view! {
        search_bar()
        sidebar(
            side_group(
                title: "Sections",
                <li><a href="#featured" class="side-link">"Featured projects"</a></li>
                <li>
                    <a href="#game-restoration" class="side-link">"Game restoration"</a>
                </li>
                <li><a href="#crates" class="side-link">"All repositories"</a></li>
            )
            side_group(
                title: "Featured",
                for project in FEATURED {
                    <li>
                        <a
                            href=(format!("#{}", project.name))
                            class="side-link side-code text-mod"
                        >
                            (project.name)
                        </a>
                    </li>
                }
                <li>
                    <a href="#amnezia-rs" class="side-link side-code text-mod">
                        "amnezia-rs"
                    </a>
                </li>
            )
            side_group(
                title: "Languages",
                for (language, count) in &languages {
                    <li>
                        <span class="side-link">
                            (*language)
                            " ("
                            (*count)
                            ")"
                        </span>
                    </li>
                }
            )
        )
        <main id=(CONTENT_ID) tabindex="-1" class="shell-main">
            <p class="doc-path">
                <a href="/" class="text-mod">"rust_dd"</a>
                "::"
                <span class="text-mod">"open_source"</span>
            </p>
            <div class="doc-title">
                <h1 class="doc-h1">
                    "Module "
                    <span class="text-mod">"open_source"</span>
                </h1>
                <a
                    href="https://github.com/rust-dd"
                    rel="noopener noreferrer"
                    target="_blank"
                    class="doc-source"
                >
                    "GitHub"
                </a>
            </div>
            <p class="doc-lead">
                "Open-source libraries, frameworks and tools maintained by Rust-DD."
            </p>
            <p class="section-intro">
                (PROJECTS.len())
                " repositories · "
                (total_stars)
                " GitHub stars"
            </p>
            <section aria-labelledby="featured">
                section_heading(id: "featured", title: "Featured projects")
                <div class="project-list project-list-featured">
                    for project in FEATURED {
                        project_entry(project: project, stars: stars_of(project.name))
                    }
                </div>
            </section>
            <section aria-labelledby="game-restoration">
                section_heading(id: "game-restoration", title: "Game restoration")
                <div class="project-list project-list-featured">
                    project_entry(project: &AMNEZIA, stars: stars_of(AMNEZIA.name))
                </div>
            </section>
            section_heading(id: "crates", title: "All repositories")
            <p class="section-intro">
                "The complete index, including smaller libraries and experiments. Sorted by GitHub stars."
            </p>
            <div class="table-scroll">
                <table class="data-table">
                    <thead>
                        <tr>
                            <th scope="col">"Repository"</th>
                            <th scope="col">"What it does"</th>
                            <th scope="col">"Language"</th>
                            <th scope="col" class="num">"Stars"</th>
                        </tr>
                    </thead>
                    <tbody>
                        for project in sorted {
                            <tr>
                                <td>
                                    <a
                                        href=(project.url)
                                        rel="noopener noreferrer"
                                        target="_blank"
                                        class="ident text-mod"
                                    >
                                        (project.name)
                                    </a>
                                </td>
                                <td>
                                    (project.description)
                                    if !project.topics.is_empty() {
                                        <p class="item-tags">(project.topics.join(" · "))</p>
                                    }
                                </td>
                                <td class="text-muted font-sans">(project.language)</td>
                                <td class="num">(project.stars(stars))</td>
                            </tr>
                        }
                    </tbody>
                </table>
            </div>
        </main>
    })
}
