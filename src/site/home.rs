use topcoat::{
    Result,
    context::{Cx, memoize},
    metadata::Metadata,
    router::{StatusCode, page, query_params},
    runtime::{Event, Signal, shard, signal},
    view::{View, component, view},
};

use super::{
    post_list::{post_href, post_list},
    published,
    shell::{CONTENT_ID, home_query, live_search_bar, section_heading, side_group, sidebar},
};
use crate::{
    authors::AUTHORS,
    data::{db::conn, posts::latest_snippet},
    search, seo,
    topics::TOPICS,
};

const FIRST_PAGE: usize = 12;
const MAX_QUERY_CHARS: usize = 200;

#[query_params]
struct HomeQuery {
    q: Option<String>,
}

#[page(
    "/(site)",
    with(Metadata::new().title(seo::HOME_TITLE).description(seo::SITE_DESCRIPTION))
)]
async fn home(cx: &Cx) -> Result<impl View> {
    let initial = query_params::<HomeQuery>(cx)
        .ok()
        .and_then(|query| query.q.clone())
        .unwrap_or_default();
    let query = signal(cx, || initial);
    let count = published(cx).await.map(Vec::len).unwrap_or_default();

    Ok(view! {
        live_search_bar(query: &query)
        sidebar(
            meta: Some(format!("{count} posts")),
            side_group(
                title: "Sections",
                <li><a href="#latest" class="side-link">"Latest"</a></li>
                <li><a href="#modules" class="side-link">"Modules"</a></li>
                <li><a href="#posts" class="side-link">"Posts"</a></li>
                <li><a href="#authors" class="side-link">"Authors"</a></li>
            )
            side_group(
                title: "Modules",
                for topic in TOPICS {
                    <li>
                        <a
                            href=(home_query(topic.name))
                            class="side-link side-code text-mod"
                        >
                            (topic.name)
                        </a>
                    </li>
                }
            )
            side_group(
                title: "Authors",
                for author in AUTHORS {
                    <li>
                        author_link(
                            ident: author.ident,
                            href: author.href,
                            class: "side-link side-code text-author"
                        )
                    </li>
                }
            )
        )
        <main id=(CONTENT_ID) tabindex="-1" class="shell-main">
            <div class="doc-title" style="margin-top: 36px">
                <h1 class="doc-h1">
                    "Crate "
                    <span class="text-mod">"rust_dd"</span>
                </h1>
                <a
                    href="https://github.com/rust-dd/blog"
                    rel="noopener noreferrer"
                    target="_blank"
                    class="doc-source"
                >
                    "Source"
                </a>
            </div>
            <p class="doc-lead">
                (seo::SITE_DESCRIPTION)
                " Written by "
                author_link(
                    ident: "DanielBoros",
                    href: None,
                    class: "ident text-author"
                )
                " and "
                author_link(
                    ident: "DanielZelei",
                    href: Some("https://github.com/zeldan"),
                    class: "ident text-author"
                )
                "."
            </p>
            listing(query: query.clone())
            <section aria-labelledby="authors">
                section_heading(id: "authors", title: "Authors")
                <dl class="item-table">
                    for author in AUTHORS {
                        <div class="item-row">
                            <dt>
                                author_link(
                                    ident: author.ident,
                                    href: author.href,
                                    class: "ident text-author"
                                )
                            </dt>
                            <dd>(author.note)</dd>
                        </div>
                    }
                </dl>
            </section>
        </main>
        seo::json_ld(value: seo::website_graph())
    })
}

#[memoize(as_ref)]
async fn snippet(cx: &Cx) -> Result<Option<String>> {
    latest_snippet(&*conn(cx).await).await
}

/// Latest post, modules and the post list, re-rendered on the server as the search changes.
#[shard("/home/listing")]
async fn listing(cx: &Cx, query: Signal<String>) -> Result<impl View> {
    let search = query.get().trim().chars().take(MAX_QUERY_CHARS).collect::<String>();
    let searching = !search.is_empty();
    let (all, load_error) = match published(cx).await {
        Ok(posts) => (posts.as_slice(), None),
        Err(error) => {
            tracing::error!("loading posts failed: {error}");
            (&[][..], Some(error.to_string()))
        }
    };
    let matching = all
        .iter()
        .filter(|post| search::matches(&post.title, post.topic.as_deref(), &search))
        .cloned()
        .collect::<Vec<_>>();
    let latest = all.first().filter(|_| !searching);
    let snippet = match latest {
        Some(_) => snippet(cx).await.ok().cloned().flatten(),
        None => None,
    };

    Ok(view! {
        if load_error.is_some() {
            // A 5xx keeps crawlers from indexing the error state as the home page.
            (StatusCode::INTERNAL_SERVER_ERROR)
        }
        if let Some(latest) = latest {
            <section aria-labelledby="latest">
                section_heading(id: "latest", title: "Latest")
                <article class="latest">
                    <p class="item-meta">
                        <time datetime=(&latest.created_at)>
                            (latest.published_on())
                        </time>
                        <span>
                            (latest.read_time)
                            " min read"
                        </span>
                        if let Some(topic) = &latest.topic {
                            <span>
                                "in "
                                <a href=(home_query(topic)) class="ident text-mod">
                                    (topic)
                                </a>
                            </span>
                        }
                    </p>
                    <h3 class="latest-title">
                        <a href=(post_href(latest))>(&latest.title)</a>
                    </h3>
                    <p class="doc-text" style="margin-top: 10px; max-width: 40em">
                        (&latest.summary)
                    </p>
                    if let Some(html) = snippet {
                        <div class="latest-code">
                            (topcoat::view::Unescaped::new_unchecked(html))
                        </div>
                    }
                </article>
            </section>
        }
        if !searching {
            <section aria-labelledby="modules">
                section_heading(id: "modules", title: "Modules")
                <dl class="item-table">
                    for topic in TOPICS {
                        <div class="item-row">
                            <dt>
                                <a href=(home_query(topic.name)) class="ident text-mod">
                                    (topic.name)
                                </a>
                            </dt>
                            <dd>(topic.description)</dd>
                        </div>
                    }
                </dl>
            </section>
        }
        <section aria-labelledby="posts">
            section_heading(id: "posts", title: "Posts")
            <div class="list-status" role="status">
                if searching {
                    <p>
                        (matching.len())
                        " of "
                        (all.len())
                        " posts match “"
                        (&search)
                        "”"
                    </p>
                    <a
                        href="/"
                        class="button-quiet"
                        @click=$(|e: Event| {
                            e.prevent_default();
                            query.set("".to_owned())
                        })
                    >
                        "Clear filter"
                    </a>
                } else {
                    <p>
                        (all.len())
                        " posts, newest first"
                    </p>
                }
            </div>
            if let Some(error) = load_error {
                <p class="doc-text">
                    "Failed to load posts: "
                    (error)
                </p>
            }
            if searching {
                post_list(posts: &matching)
                if matching.is_empty() {
                    <p class="doc-text" style="margin-top: 16px">
                        "No posts match that search. Try a module name such as quant or async."
                    </p>
                }
            } else {
                post_list(posts: &all[..all.len().min(FIRST_PAGE)])
                if all.len() > FIRST_PAGE {
                    <details class="more-posts">
                        <summary class="button-quiet">
                            "Show all "
                            (all.len())
                            " posts"
                        </summary>
                        post_list(posts: &all[FIRST_PAGE..])
                    </details>
                }
            }
        </section>
    })
}

#[component]
async fn author_link(
    cx: &Cx,
    ident: &'static str,
    href: Option<&'static str>,
    class: &'static str,
) -> Result<impl View> {
    Ok(view! {
        match href {
            Some(href) => {
                <a href=(href) rel="noopener noreferrer" target="_blank" class=(class)>
                    (ident)
                </a>
            }
            None => {
                <a href="/about" class=(class)>(ident)</a>
            }
        }
    })
}
