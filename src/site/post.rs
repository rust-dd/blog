use surrealdb_types::RecordIdKey;
use topcoat::{
    Result,
    context::{Cx, memoize},
    metadata::Metadata,
    router::{StatusCode, page, path_param, route},
    view::{Unescaped, View, component, view},
};

use super::{
    not_found::missing,
    post_list::{post_href, post_list},
    published,
    shell::{CONTENT_ID, home_query, search_bar, section_heading, side_group, sidebar},
};
use crate::{
    authors,
    data::{
        db::conn,
        posts::{increment_views, post_page, related_posts},
        types::{Post, PostPage},
    },
    seo::{self, HeadTags},
};

path_param!(slug);
path_param!(id);

#[memoize(as_ref)]
async fn current(cx: &Cx) -> Result<Option<PostPage>> {
    post_page(&*conn(cx).await, slug(cx)).await
}

async fn metadata(cx: &Cx) -> Result<Metadata> {
    Ok(match current(cx).await {
        Ok(Some(page)) => seo::article(&page.post),
        Ok(None) => seo::hidden(
            "Post not found",
            "This post doesn't exist or has moved. Browse every Rust-DD post from the home page.",
        ),
        Err(_) => seo::hidden(
            "Failed to load post",
            "This post could not be loaded right now. Please try again shortly.",
        ),
    })
}

async fn article_times(cx: &Cx) -> Result<Vec<(&'static str, String)>> {
    let Ok(Some(page)) = current(cx).await else {
        return Ok(Vec::new());
    };
    let mut tags = vec![("article:published_time", page.post.created_at.clone())];
    if let Some(modified) = &page.post.content_updated_at {
        tags.push(("article:modified_time", modified.clone()));
    }
    Ok(tags)
}

#[page(
    "/(site)/post/{slug}",
    with(Metadata::from_fn(metadata)),
    with(HeadTags::new(article_times))
)]
async fn show_post(cx: &Cx) -> Result<impl View> {
    let path = format!("/post/{}", slug(cx));
    Ok(view! {
        match current(cx).await {
            Ok(Some(page)) => {
                article(page: page)
            }
            Ok(None) => {
                missing(
                    heading: "Post not found",
                    "No post lives at "
                    (path)
                    "."
                )
            }
            Err(error) => {
                (StatusCode::INTERNAL_SERVER_ERROR)
                missing(heading: "Failed to load post", (error.to_string()))
            }
        }
    })
}

/// Counted from the browser so prefetches and crawlers rendering the page don't inflate views.
#[route(POST "/api/posts/{id}/views")]
async fn count_view(cx: &Cx) -> Result<StatusCode> {
    increment_views(&*conn(cx).await, id(cx).to_owned()).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[component]
async fn article(cx: &Cx, page: &PostPage) -> Result<impl View> {
    let post = &page.post;
    let url = seo::absolute_url(&post_href(post));
    let share_image = post.header_image.as_deref().unwrap_or(seo::DEFAULT_OG_IMAGE);
    let related = match published(cx).await {
        Ok(posts) => related_posts(posts, post.slug.as_deref().unwrap_or_default()),
        Err(_) => Default::default(),
    };
    let view_url = match &post.id.key {
        RecordIdKey::String(id) if cfg!(not(debug_assertions)) => Some(format!("/api/posts/{id}/views")),
        _ => None,
    };

    Ok(view! {
        <div class="reading-progress"></div>
        search_bar()
        sidebar(
            if !page.sections.is_empty() {
                side_group(
                    title: "Sections",
                    for section in &page.sections {
                        <li>
                            <a href=(format!("#{}", section.id)) class="side-link">
                                (&section.title)
                            </a>
                        </li>
                    }
                )
            }
            if let Some(topic) = &post.topic {
                side_group(
                    title: format!("In rust_dd::{topic}"),
                    <li>
                        <a
                            href=(format!("#{CONTENT_ID}"))
                            aria-current="page"
                            class="side-link side-current text-post"
                        >
                            (&post.title)
                        </a>
                    </li>
                    for sibling in &related.same_topic {
                        <li>
                            <a href=(post_href(sibling)) class="side-link text-post">
                                (&sibling.title)
                            </a>
                        </li>
                    }
                )
            }
        )
        <main id=(CONTENT_ID) tabindex="-1" class="shell-main">
            <article data-view-url=(view_url)>
                <p class="doc-path">
                    <a href="/" class="text-mod">"rust_dd"</a>
                    if let Some(topic) = &post.topic {
                        "::"
                        <a href=(home_query(topic)) class="text-mod">(topic)</a>
                    }
                </p>
                <div class="doc-title">
                    <h1 class="doc-h1 doc-h1-post">(&post.title)</h1>
                    <time class="doc-source" datetime=(&post.created_at)>
                        (post.published_on())
                    </time>
                </div>
                front_matter(post: post)
                <p class="doc-lead" style="font-size: 20px; color: rgb(var(--heading))">
                    (&post.summary)
                </p>
                if let Some(image) = &post.header_image {
                    <img
                        src=(image)
                        alt=(&post.title)
                        class="mt-6 max-h-[520px] w-full rounded-md object-cover"
                    >
                }
                <div class="prose post-body" style="margin-top: 26px">
                    (Unescaped::new_unchecked(post.body.clone()))
                </div>
                if post.show_cta {
                    <aside class="doc-note">
                        <p class="text-heading font-semibold">"Need Rust expertise?"</p>
                        <p class="doc-text">
                            "Build your next production Rust system with us."
                        </p>
                        <a
                            href="mailto:info@rust-dd.com"
                            class="button-primary"
                            style="margin-top: 12px"
                        >
                            "Contact us"
                        </a>
                    </aside>
                }
                if !related.see_also.is_empty() {
                    <section aria-labelledby="post-see-also">
                        section_heading(id: "post-see-also", title: "See also")
                        post_list(posts: &related.see_also)
                    </section>
                }
                <section aria-labelledby="post-author">
                    section_heading(id: "post-author", title: "Author")
                    author_card(post: post)
                </section>
            </article>
        </main>
        seo::json_ld(value: seo::blog_posting(post, &url, share_image))
    })
}

#[component]
async fn author_card(cx: &Cx, post: &Post) -> Result<impl View> {
    let author = &post.author;
    let note = authors::find(&author.name);
    let is_daniel = note.is_some_and(|note| note.href.is_none());
    let ident = note.map_or(author.name.as_str(), |note| note.ident);
    let avatar = author
        .github
        .as_ref()
        .map(|github| format!("{}.png?size=104", github.trim_end_matches('/')));
    let profile = [&author.github, &author.linkedin, &author.twitter]
        .into_iter()
        .flatten()
        .next();

    Ok(view! {
        <div class="author-card">
            if let Some(src) = avatar {
                <img src=(src) alt="" width="52" height="52" class="author-avatar">
            }
            <div>
                if is_daniel {
                    <a href="/about" class="ident text-author">(ident)</a>
                } else if let Some(profile) = profile {
                    <a
                        href=(profile)
                        rel="author noopener noreferrer"
                        target="_blank"
                        class="ident text-author"
                    >
                        (ident)
                    </a>
                } else {
                    <span class="ident text-author">(ident)</span>
                }
                if let Some(note) = note {
                    <p class="doc-text" style="margin-top: 4px; font-size: 17px">
                        (note.note)
                    </p>
                }
            </div>
        </div>
    })
}

#[component]
async fn front_matter(cx: &Cx, post: &Post) -> Result<impl View> {
    let published = post.created_at.get(..10).unwrap_or(&post.created_at);
    let updated = post
        .updated_on()
        .and(post.content_updated_at.as_deref())
        .map(|updated| updated.get(..10).unwrap_or(updated));

    Ok(view! {
        <pre class="code-block front-matter" aria-label="Post metadata">
            <code>
                <span class="fm-line"><span class="sx-keyword">"[post]"</span></span>
                <span class="fm-line">
                    "author = "
                    <span class="sx-string">
                        "\""
                        (&post.author.name)
                        "\""
                    </span>
                </span>
                <span class="fm-line">
                    "published = "
                    <span class="sx-constant">(published)</span>
                </span>
                if let Some(updated) = updated {
                    <span class="fm-line">
                        "updated = "
                        <span class="sx-constant">(updated)</span>
                    </span>
                }
                <span class="fm-line">
                    "reading-time = "
                    <span class="sx-string">
                        "\""
                        (post.read_time)
                        " min\""
                    </span>
                </span>
                if let Some(topic) = &post.topic {
                    <span class="fm-line">
                        "topic = "
                        <span class="sx-string">
                            "\""
                            (topic)
                            "\""
                        </span>
                    </span>
                }
                if !post.tags.is_empty() {
                    <span class="fm-line">
                        "tags = ["
                        for (index, tag) in post.tags.iter().enumerate() {
                            if index > 0 {
                                ", "
                            }
                            <span class="sx-string">
                                "\""
                                (tag)
                                "\""
                            </span>
                        }
                        "]"
                    </span>
                }
            </code>
        </pre>
    })
}
