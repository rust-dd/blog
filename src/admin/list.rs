use topcoat::{
    Result,
    context::Cx,
    router::error::unauthorized,
    runtime::{Event, Signal, shard, signal},
    view::{View, component, view},
};

use super::{auth, posts};

const FILTERS: [(&str, &str); 3] = [("all", "All"), ("draft", "Drafts"), ("published", "Published")];

#[component]
pub async fn posts_page(cx: &Cx) -> Result<impl View> {
    let all = posts(cx).await?;
    let published = all.iter().filter(|post| post.is_published).count();
    let drafts = all.len() - published;
    let query = signal(cx, String::new);
    let status = signal(cx, || "all".to_owned());

    Ok(view! {
        <main class="admin-list">
            <div class="admin-page-heading">
                <div>
                    <div class="admin-eyebrow">"YOUR WORDS, IN ONE PLACE"</div>
                    <h1>"Posts"</h1>
                    <p class="admin-muted">
                        (published)
                        " published · "
                        (drafts)
                        " drafts"
                    </p>
                </div>
                <a href="/admin/new" class="button-primary">"+ New post"</a>
            </div>
            <div class="admin-filters">
                <input
                    type="search"
                    aria-label="Search posts"
                    placeholder="Find a post…"
                    @input=$(|e: Event| query.set(e.target.value))
                >
                <div class="admin-filter-tabs" aria-label="Filter posts">
                    for (value, label) in FILTERS {
                        <button
                            type="button"
                            :class=$(if status.get() == value {
                                "admin-filter active"
                            } else {
                                "admin-filter"
                            })
                            :aria-pressed=$(if status.get() == value {
                                "true"
                            } else {
                                "false"
                            })
                            @click=$(|_e: Event| status.set(value.to_owned()))
                        >
                            (label)
                        </button>
                    }
                </div>
            </div>
            rows(query: query.clone(), status: status.clone())
        </main>
    })
}

/// The filtered rows, re-rendered on the server as the search or status filter changes.
#[shard("/admin/rows")]
async fn rows(cx: &Cx, query: Signal<String>, status: Signal<String>) -> Result<impl View> {
    auth::require_admin(cx).map_err(|_| unauthorized())?;
    let query = query.get().trim().to_lowercase();
    let status = status.get();
    let all = posts(cx).await?;
    let filtered = all
        .iter()
        .filter(|post| {
            (query.is_empty() || post.input.title.to_lowercase().contains(&query))
                && match status.as_str() {
                    "draft" => !post.is_published,
                    "published" => post.is_published,
                    _ => true,
                }
        })
        .collect::<Vec<_>>();

    Ok(view! {
        <div class="admin-posts">
            if filtered.is_empty() {
                <div class="admin-empty">
                    <h2>"Room for a new idea."</h2>
                    <p>"No posts match this view."</p>
                </div>
            }
            for post in filtered {
                <a
                    id=(format!("post-{}", post.id))
                    href=(format!("/admin/edit/{}", post.id))
                    class="admin-post-row"
                >
                    <div class="admin-post-copy">
                        <h2>(&post.input.title)</h2>
                        <p class="admin-muted">(&post.input.summary)</p>
                        <div class="admin-post-meta">
                            if let Some(topic) = &post.input.topic {
                                <span class="ident">(topic)</span>
                            }
                            <span>
                                (post.created_at.get(..10).unwrap_or(&post.created_at))
                            </span>
                        </div>
                    </div>
                    <div class="admin-row-end">
                        if post.is_published {
                            <span class="admin-badge published">"Published"</span>
                        } else {
                            <span class="admin-badge">"Draft"</span>
                        }
                        <span aria-hidden="true">"→"</span>
                    </div>
                </a>
            }
        </div>
    })
}
