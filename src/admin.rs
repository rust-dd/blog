mod actions;
mod auth;
mod editor;
mod fields;
mod list;
mod login;
mod preview;
mod store;
mod types;

use topcoat::{
    Result,
    asset::asset,
    context::{Cx, memoize},
    metadata::{Metadata, Robots},
    router::{
        Body, HeaderValue, Next, Slot,
        header::{CACHE_CONTROL, REFERRER_POLICY, X_FRAME_OPTIONS},
        layer, layout, page,
        response::Response,
    },
    view::{View, component, view},
};

use self::types::AdminPost;
use crate::data::db::conn;

/// Admin pages and endpoints are private, uncached and never indexed.
#[layer("/admin")]
async fn private(cx: &Cx, body: Body, next: Next<'_>) -> Result<Response> {
    let mut response = next.run(cx, body).await?;
    let headers = response.headers_mut();
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store, private"));
    headers.insert("x-robots-tag", HeaderValue::from_static("noindex, nofollow"));
    headers.insert(REFERRER_POLICY, HeaderValue::from_static("same-origin"));
    headers.insert(X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    Ok(response)
}

#[layout(
    "/admin",
    with(Metadata::new()
        .title("Admin · Rust-DD")
        .no_canonical()
        .robots(Robots::new().index(false).follow(false)))
)]
async fn desk(cx: &Cx, slot: Slot<'_>) -> Result<impl View> {
    let signed_in = auth::authenticated(cx);
    Ok(view! {
        <div class="admin-shell">
            <header class="admin-header">
                <a href="/admin" class="admin-brand">
                    "rust_dd"
                    <span>" / writing desk"</span>
                </a>
                <nav aria-label="Admin navigation">
                    <a href="/" class="admin-link">"View site ↗"</a>
                    if signed_in {
                        <form
                            method="post"
                            action="/admin/logout"
                            style="display: contents"
                            data-admin-leave="signout"
                        >
                            <button type="submit" class="admin-link">"Sign out"</button>
                        </form>
                    }
                </nav>
            </header>
            (slot)
        </div>
        unsaved_dialog()
        <script src=(asset!("assets/admin-navigation.js")) defer=""></script>
    })
}

/// `/admin` is the sign-in form until a session exists, then the post list.
#[page("/admin")]
async fn dashboard(cx: &Cx) -> Result<impl View> {
    let signed_in = auth::authenticated(cx);
    Ok(view! {
        if signed_in {
            list::posts_page()
        } else {
            login::form()
        }
    })
}

#[memoize(as_ref)]
async fn posts(cx: &Cx) -> Result<Vec<AdminPost>> {
    store::list(&*conn(cx).await).await
}

#[component]
async fn unsaved_dialog(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <dialog
            id="admin-unsaved-dialog"
            class="admin-confirm-dialog"
            aria-labelledby="admin-unsaved-title"
            aria-describedby="admin-unsaved-description"
        >
            <div class="admin-eyebrow">"BEFORE YOU GO"</div>
            <h2 id="admin-unsaved-title">"Keep your latest words?"</h2>
            <p id="admin-unsaved-description">
                "You have changes that haven’t been saved. Stay here to keep writing, or leave without saving them."
            </p>
            <div class="admin-modal-actions">
                <button id="admin-unsaved-stay" class="admin-button" autofocus="">
                    "Stay here"
                </button>
                <button id="admin-unsaved-leave" class="admin-danger-button">
                    "Leave without saving"
                </button>
            </div>
        </dialog>
    })
}
