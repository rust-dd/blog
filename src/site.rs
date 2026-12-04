mod about;
pub mod feeds;
mod home;
pub mod not_found;
mod opensource;
mod post;
mod post_list;
mod project_entry;
mod projects;
pub mod shell;

use std::collections::BTreeMap;

use topcoat::{
    Result,
    context::{Cx, memoize},
    router::{Slot, layout},
    view::{View, view},
};

use crate::data::{db::conn, github, posts, types::Post};

/// Wraps every public page: pages render their own search bar, sidebar and `<main>` inside it.
#[layout("/(site)")]
pub async fn site(cx: &Cx, slot: Slot<'_>) -> Result<impl View> {
    Ok(view! {
        <a href=(format!("#{}", shell::CONTENT_ID)) class="skip-link">
            "Skip to content"
        </a>
        <div class="shell">
            (slot)
            shell::footer()
        </div>
    })
}

#[memoize(as_ref)]
async fn published(cx: &Cx) -> Result<Vec<Post>> {
    posts::published_posts(&*conn(cx).await).await
}

#[memoize]
async fn repo_stars(cx: &Cx) -> BTreeMap<String, u32> {
    github::repo_stars().await
}
