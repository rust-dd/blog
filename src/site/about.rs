mod profile;

use topcoat::{
    Result,
    context::Cx,
    router::page,
    view::{Child, View, component, view},
};

use self::profile::{
    AUTHOR_NAME, AWARD, CV_PATH, EDUCATION, EXPERIENCE, Entry, MAINTAINED, PAPERS, PORTRAIT_PATH, TOOLBOX, TRAITS,
};
use super::{
    post_list::post_href,
    published, repo_stars,
    shell::{CONTENT_ID, search_bar, section_heading, side_group, sidebar},
};
use crate::{repos, seo};

#[page(
    "/(site)/about",
    with(seo::page(
        "Daniel Boros: Rust engineer and researcher",
        "Daniel Boros is a Senior Rust Engineer at Qdrant and a PhD researcher in fractional stochastic processes who maintains stochastic-rs and Tako.",
    ))
)]
async fn about(cx: &Cx) -> Result<impl View> {
    let own_posts = published(cx)
        .await
        .map(|posts| {
            posts
                .iter()
                .filter(|post| post.author.name == AUTHOR_NAME)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let stars = repo_stars(cx).await;
    let crates = MAINTAINED
        .iter()
        .filter_map(|name| repos::find(name))
        .map(|project| (project, project.stars(stars)))
        .collect::<Vec<_>>();

    Ok(view! {
        search_bar()
        sidebar(
            side_group(
                title: "Struct DanielBoros",
                <li><a href="#fields" class="side-link">"Fields"</a></li>
                <li>
                    <a href="#implementations" class="side-link">"Implementations"</a>
                </li>
                <li>
                    <a href="#trait-implementations" class="side-link">
                        "Trait Implementations"
                    </a>
                </li>
            )
            side_group(
                title: "Trait Implementations",
                for name in TRAITS {
                    <li>
                        <a
                            href=(format!("#impl-{}", name.to_lowercase()))
                            class="side-link side-code text-mod"
                        >
                            (name)
                        </a>
                    </li>
                }
            )
            side_group(
                title: "In rust_dd::authors",
                <li>
                    <a
                        href=(format!("#{CONTENT_ID}"))
                        aria-current="page"
                        class="side-link side-code side-current text-author"
                    >
                        "DanielBoros"
                    </a>
                </li>
                <li>
                    <a
                        href="https://github.com/zeldan"
                        rel="noopener noreferrer"
                        target="_blank"
                        class="side-link side-code text-author"
                    >
                        "DanielZelei"
                    </a>
                </li>
            )
        )
        <main id=(CONTENT_ID) tabindex="-1" class="shell-main">
            <p class="doc-path">
                <a href="/" class="text-mod">"rust_dd"</a>
                "::"
                <span class="text-mod">"authors"</span>
            </p>
            <div class="doc-title">
                <h1 class="doc-h1">
                    "Struct "
                    <span class="text-author">"DanielBoros"</span>
                </h1>
                <a
                    href="https://github.com/dancixx"
                    rel="noopener noreferrer"
                    target="_blank"
                    class="doc-source"
                >
                    "Source"
                </a>
            </div>
            declaration()
            <div class="doc-text" style="margin-top: 26px">
                <img
                    src=(PORTRAIT_PATH)
                    alt="Portrait of Daniel Boros"
                    width="176"
                    height="176"
                    class="portrait"
                >
                <p>
                    "I’m a Rust-focused developer and researcher with a passion for combining high-performance systems programming with the theoretical depth of AI and financial mathematics. My background bridges applied software engineering and academic research, from building low-latency systems in Rust to working on advanced models in stochastic analysis."
                </p>
                <p style="margin-top: 0.85em">
                    "Whether it’s crafting performant Rust systems, designing scalable infrastructure, or exploring the mathematics behind market behaviour, I thrive at the intersection of theory and real-world impact."
                </p>
                <div style="clear: both"></div>
            </div>

            section_heading(id: "fields", title: "Fields")
            <dl>
                field(
                    signature: "role: &'static str",
                    doc: "Senior Rust Engineer at Qdrant."
                )
                field(signature: "location: &'static str", doc: "Budapest, Hungary.")
                field(
                    signature: "research: [Topic; 3]",
                    doc: "Fractional stochastic processes, rough path theory and Malliavin calculus, applied to financial modelling, stochastic simulation and AI-driven quantitative methods. All of the implementations somehow end up in Rust."
                )
            </dl>

            section_heading(id: "implementations", title: "Implementations")
            <details class="impl" open="">
                <summary>
                    <span class="sx-storage">"impl "</span>
                    <span class="text-author">"DanielBoros"</span>
                </summary>
                <div class="impl-body">
                    if let Some(cv) = CV_PATH {
                        <p class="ident">
                            <span class="sx-storage">"pub fn "</span>
                            <span class="text-post">"cv"</span>
                            "(&self) -> "
                            <span class="text-author">"Pdf"</span>
                        </p>
                        <p class="doc-text" style="margin: 6px 0 0 24px">
                            "The full CV as a PDF."
                        </p>
                        <a
                            href=(cv)
                            class="button-primary"
                            style="margin: 12px 0 0 24px"
                            download="Daniel-Boros-CV.pdf"
                        >
                            "Download CV (PDF)"
                        </a>
                    }
                    <p class="ident" style="margin-top: 26px">
                        <span class="sx-storage">"pub fn "</span>
                        <span class="text-post">"contact"</span>
                        "(&self) -> ["
                        <span class="text-author">"Link"</span>
                        "; 3]"
                    </p>
                    <p
                        class="doc-text"
                        style="margin: 6px 0 0 24px; display: flex; flex-wrap: wrap; gap: 4px 20px"
                    >
                        <a
                            href="https://github.com/dancixx"
                            rel="noopener noreferrer"
                            target="_blank"
                            class="text-mod"
                        >
                            "GitHub"
                        </a>
                        <a
                            href="https://www.linkedin.com/in/daniel-boros-b86a5373/"
                            rel="noopener noreferrer"
                            target="_blank"
                            class="text-mod"
                        >
                            "LinkedIn"
                        </a>
                        <a href="mailto:dancixx@gmail.com" class="text-mod">
                            "dancixx@gmail.com"
                        </a>
                    </p>
                </div>
            </details>

            section_heading(id: "trait-implementations", title: "Trait Implementations")
            trait_impl(
                name: "Maintainer",
                <div class="table-scroll">
                    <table class="data-table">
                        <thead>
                            <tr>
                                <th scope="col">"Crate"</th>
                                <th scope="col">"What it does"</th>
                                <th scope="col" class="num">"Stars"</th>
                            </tr>
                        </thead>
                        <tbody>
                            for (project, count) in &crates {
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
                                    <td>(project.description)</td>
                                    <td class="num">(*count)</td>
                                </tr>
                            }
                        </tbody>
                    </table>
                </div>
            )
            trait_impl(
                name: "Author",
                <p class="doc-text">
                    (own_posts.len())
                    " posts on rust-dd since August 2024."
                </p>
                <ul class="post-list">
                    for post in own_posts.iter().take(3) {
                        <li class="post-row">
                            <time datetime=(&post.created_at)>
                                (post.published_on())
                            </time>
                            <a href=(post_href(post)) class="post-row-title">
                                (&post.title)
                            </a>
                        </li>
                    }
                </ul>
                <p style="margin-top: 10px; font-size: 15px">
                    <a href="/" class="text-mod">"All posts"</a>
                </p>
            )
            trait_impl(
                name: "Researcher",
                <ul class="post-list">
                    for paper in PAPERS {
                        <li class="post-row">
                            <a
                                href=(paper.url)
                                rel="noopener noreferrer"
                                target="_blank"
                                class="post-row-title"
                            >
                                (paper.title)
                            </a>
                            <span class="post-row-topic">(paper.venue)</span>
                        </li>
                    }
                </ul>
                <p class="doc-text" style="margin-top: 12px; font-size: 17px">
                    (AWARD)
                </p>
            )
            trait_impl(name: "Experience", timeline(entries: EXPERIENCE))
            trait_impl(name: "Education", timeline(entries: EDUCATION))
            trait_impl(
                name: "Toolbox",
                <dl class="item-table">
                    for (label, value) in TOOLBOX {
                        <div class="item-row">
                            <dt class="text-muted" style="font-size: 15px">(*label)</dt>
                            <dd>(*value)</dd>
                        </div>
                    }
                </dl>
            )
        </main>
        seo::json_ld(value: seo::person_graph())
    })
}

#[component]
async fn declaration(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <pre class="code-block decl">
            <code>
                <span class="fm-line">
                    <span class="sx-storage">"pub struct "</span>
                    <span class="text-author">"DanielBoros"</span>
                    " {"
                </span>
                field_line(name: "role", ty: "str")
                field_line(name: "location", ty: "str")
                <span class="fm-line">
                    "    "
                    <span class="sx-storage">"pub "</span>
                    "research: ["
                    <span class="text-author">"Topic"</span>
                    "; 3],"
                </span>
                <span class="fm-line">"}"</span>
            </code>
        </pre>
    })
}

#[component]
async fn field_line(cx: &Cx, name: &'static str, ty: &'static str) -> Result<impl View> {
    Ok(view! {
        <span class="fm-line">
            "    "
            <span class="sx-storage">"pub "</span>
            (name)
            ": &"
            <span class="sx-storage">"'static "</span>
            <span class="sx-support sx-type">(ty)</span>
            ","
        </span>
    })
}

#[component]
async fn field(cx: &Cx, signature: &'static str, doc: &'static str) -> Result<impl View> {
    Ok(view! {
        <dt class="ident" style="margin-top: 16px; font-size: 16px">(signature)</dt>
        <dd class="doc-text" style="margin: 6px 0 0 24px; max-width: 40em">(doc)</dd>
    })
}

#[component]
async fn trait_impl(cx: &Cx, name: &'static str, #[default] child: Child<'_>) -> Result<impl View> {
    Ok(view! {
        <details id=(format!("impl-{}", name.to_lowercase())) class="impl" open="">
            <summary>
                <span class="sx-storage">"impl "</span>
                <span class="text-mod">(name)</span>
                " for "
                <span class="text-author">"DanielBoros"</span>
            </summary>
            <div class="impl-body">(child)</div>
        </details>
    })
}

#[component]
async fn timeline(cx: &Cx, entries: &'static [Entry]) -> Result<impl View> {
    Ok(view! {
        <ol class="post-list">
            for entry in entries {
                <li class="post-row">
                    <span class="post-row-topic" style="flex: 0 0 108px">
                        (entry.years)
                    </span>
                    <div style="flex: 1 1 380px; min-width: 0">
                        <p class="text-heading" style="font-weight: 600">
                            (entry.title)
                            <span class="text-muted" style="font-weight: 400">
                                ", "
                                (entry.place)
                            </span>
                        </p>
                        if !entry.note.is_empty() {
                            <p
                                class="doc-text"
                                style="font-size: 16px; margin-top: 2px"
                            >
                                (entry.note)
                            </p>
                        }
                    </div>
                </li>
            }
        </ol>
    })
}
