use topcoat::{
    Result,
    context::{Cx, try_context},
    router::{
        error::{not_found, redirect},
        page, path_param, query_params,
    },
    runtime::{Event, signal},
    view::{View, component, view},
};

use super::{
    actions::Rejected,
    auth,
    fields::details_fields,
    preview::preview,
    store,
    types::{AdminAuthor, AdminPost, PostInput},
};
use crate::data::db::db;

path_param!(id);

const TABS: [(&str, &str); 3] = [("write", "Write"), ("split", "Split"), ("preview", "Preview")];

#[query_params]
struct EditorQuery {
    notice: Option<String>,
}

#[page("/admin/new")]
async fn new_post(cx: &Cx) -> Result<impl View> {
    Ok(view! { editor(id: None) })
}

#[page("/admin/edit/{id}")]
async fn edit_post(cx: &Cx) -> Result<impl View> {
    let post_id = id(cx).to_owned();
    Ok(view! { editor(id: Some(post_id)) })
}

fn notice(cx: &Cx) -> Option<&'static str> {
    let query = query_params::<EditorQuery>(cx).ok()?;
    match query.notice.as_deref()? {
        "save" => Some("Saved."),
        "publish" => Some("Published. Your post is live."),
        "unpublish" => Some("Moved to drafts. This post is private."),
        _ => None,
    }
}

async fn load(cx: &Cx, id: Option<&str>) -> Result<(Vec<AdminAuthor>, Option<AdminPost>)> {
    let authors = db(cx).run(store::authors).await?;
    let post = match id {
        Some(id) => match db(cx)
            .run({
                let id = id.to_owned();
                move |conn| store::load(conn, id)
            })
            .await
        {
            Ok(post) => Some(post),
            Err(error) if auth::public(&error).status.as_u16() == 404 => return Err(not_found().into()),
            Err(error) => return Err(error),
        },
        None => None,
    };
    Ok((authors, post))
}

#[component]
async fn editor(cx: &Cx, id: Option<String>) -> Result<impl View> {
    let rejected = try_context::<Rejected>(cx);
    let (authors, post) = if auth::authenticated(cx) {
        load(cx, id.as_deref()).await?
    } else if let Some(input) = rejected.and_then(|rejected| rejected.input.as_ref()) {
        // A session that expired mid-edit: keep the words without reading anything private.
        let author = AdminAuthor {
            id: input.author_id.clone(),
            name: "Current author".into(),
        };
        (vec![author], None)
    } else {
        return Err(redirect("/admin").into());
    };
    let input = rejected
        .and_then(|rejected| rejected.input.clone())
        .or_else(|| post.as_ref().map(|post| post.input.clone()))
        .unwrap_or_else(|| PostInput {
            author_id: authors
                .iter()
                .find(|author| author.name == "Daniel Boros")
                .or(authors.first())
                .map(|author| author.id.clone())
                .unwrap_or_default(),
            ..PostInput::default()
        });
    let notice = match rejected {
        Some(rejected) => rejected
            .draft_saved
            .then_some("Your draft is saved. You can try publishing again."),
        None => notice(cx),
    };
    let published = post.as_ref().is_some_and(|post| post.is_published);
    let live_url = post
        .as_ref()
        .filter(|post| post.is_published)
        .and_then(|post| post.slug.as_ref())
        .map(|slug| format!("/post/{slug}"));
    let title = signal(cx, || input.title.clone());
    let summary = signal(cx, || input.summary.clone());
    let body = signal(cx, || input.body.clone());
    let image = signal(cx, || input.header_image.clone().unwrap_or_default());
    let tab = signal(cx, || "split".to_owned());
    let confirm_delete = signal(cx, || false);

    Ok(view! {
        if let Some(rejected) = rejected {
            (rejected.error.status)
        }
        <main class="admin-editor">
            <form
                id="admin-editor"
                method="post"
                action="/admin/save"
                hidden=""
                data-admin-editor=""
            >
                <input
                    type="hidden"
                    name="id"
                    value=(id.as_deref().unwrap_or_default())
                >
            </form>
            <div class="admin-editor-top">
                <a href="/admin" class="admin-link">"← All posts"</a>
                <div class="admin-save-status" aria-live="polite" data-admin-status="">
                    if id.is_none() {
                        "New draft"
                    } else {
                        "All changes saved"
                    }
                </div>
            </div>
            <div class="admin-page-heading">
                <div>
                    <div class="admin-eyebrow">"WRITING DESK"</div>
                    <h1>
                        if id.is_some() {
                            "Edit post"
                        } else {
                            "New post"
                        }
                    </h1>
                </div>
                <div class="admin-editor-actions">
                    if published {
                        <span class="admin-badge published">"Published"</span>
                    } else {
                        <span class="admin-badge">"Draft"</span>
                    }
                    <button
                        id="admin-save"
                        type="submit"
                        form="admin-editor"
                        name="intent"
                        value="save"
                        class="admin-button"
                    >
                        "Save"
                    </button>
                    if published {
                        <button
                            type="submit"
                            form="admin-editor"
                            name="intent"
                            value="unpublish"
                            class="admin-button"
                        >
                            "Unpublish"
                        </button>
                    } else {
                        <button
                            type="submit"
                            form="admin-editor"
                            name="intent"
                            value="publish"
                            class="button-primary"
                        >
                            "Save & publish →"
                        </button>
                    }
                </div>
            </div>
            if let Some(rejected) = rejected {
                <p class="admin-error" role="alert">(&rejected.error.message)</p>
            }
            if let Some(notice) = notice {
                <p class="admin-notice" role="status">(notice)</p>
            }
            <fieldset class="admin-fields">
                <label for="post-title">"Title"</label>
                <input
                    id="post-title"
                    name="title"
                    form="admin-editor"
                    class="admin-title-input"
                    placeholder="What are you writing about?"
                    maxlength="300"
                    value=(&input.title)
                    @input=$(|e: Event| title.set(e.target.value))
                >
                <label for="post-summary">"Summary"</label>
                <textarea
                    id="post-summary"
                    name="summary"
                    form="admin-editor"
                    rows="2"
                    placeholder="A short introduction for the post list and search results."
                    maxlength="2000"
                    @input=$(|e: Event| summary.set(e.target.value))
                >
                    (&input.summary)
                </textarea>
                details_fields(input: &input, authors: &authors, image: &image)
            </fieldset>
            <div class="admin-editor-toolbar">
                <div class="admin-filter-tabs" aria-label="Editor view">
                    for (value, label) in TABS {
                        <button
                            type="button"
                            :class=$(if tab.get() == value {
                                "admin-filter active"
                            } else {
                                "admin-filter"
                            })
                            :aria-pressed=$(if tab.get() == value {
                                "true"
                            } else {
                                "false"
                            })
                            @click=$(|_e: Event| tab.set(value.to_owned()))
                        >
                            (label)
                        </button>
                    }
                </div>
                <span class="admin-muted">"Markdown · Ctrl/⌘ S to save"</span>
            </div>
            <div class="admin-writing-area" :data-view=$(tab.get())>
                <div class="admin-write-pane">
                    <label for="post-body" class="admin-pane-label">"MARKDOWN"</label>
                    <textarea
                        id="post-body"
                        name="body"
                        form="admin-editor"
                        class="admin-markdown-input"
                        spellcheck="false"
                        placeholder="## A new idea\n\nStart writing here…"
                        @input=$(|e: Event| body.set(e.target.value))
                    >
                        (&input.body)
                    </textarea>
                </div>
                preview(
                    title: title.clone(),
                    summary: summary.clone(),
                    body: body.clone(),
                    image: image.clone()
                )
            </div>
            <div class="admin-editor-bottom">
                <p class="admin-muted">
                    "Use Markdown image links for hosted images. Saving keeps the current publication status."
                </p>
                if post.is_some() {
                    <div class="admin-bottom-actions">
                        if let Some(url) = &live_url {
                            <a
                                href=(url)
                                target="_blank"
                                rel="noopener noreferrer"
                                class="admin-link"
                            >
                                "View live post ↗"
                            </a>
                        }
                        <button
                            type="button"
                            class="admin-danger-link"
                            @click=$(|_e: Event| confirm_delete.set(true))
                        >
                            "Delete post"
                        </button>
                    </div>
                }
            </div>
            if let Some(id) = &id {
                <div
                    class="admin-modal-backdrop"
                    :style=$(if confirm_delete.get() { "" } else { "display: none" })
                >
                    <div
                        class="admin-modal"
                        role="alertdialog"
                        aria-modal="true"
                        aria-labelledby="delete-title"
                        aria-describedby="delete-description"
                    >
                        <h2 id="delete-title">"Delete this post?"</h2>
                        <p id="delete-description">
                            "“"
                            (&input.title)
                            "” will be permanently deleted. This cannot be undone."
                        </p>
                        <form
                            method="post"
                            action="/admin/delete"
                            class="admin-modal-actions"
                            data-admin-delete=""
                        >
                            <input type="hidden" name="id" value=(id)>
                            <button
                                type="button"
                                class="admin-button"
                                @click=$(|_e: Event| confirm_delete.set(false))
                            >
                                "Keep post"
                            </button>
                            <button type="submit" class="admin-danger-button">
                                "Delete permanently"
                            </button>
                        </form>
                    </div>
                </div>
            }
        </main>
    })
}
