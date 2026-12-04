use topcoat::{
    Result,
    context::Cx,
    metadata::Metadata,
    router::{StatusCode, request::uri},
    view::{Child, View, component, view},
};

use super::shell::{CONTENT_ID, search_bar, sidebar};
use crate::seo;

pub fn metadata() -> Metadata {
    seo::hidden("Page not found", "This page could not be found on Rust-DD.")
}

#[component]
pub async fn content(cx: &Cx) -> Result<impl View> {
    let path = uri(cx).path().to_owned();
    Ok(view! {
        missing(
            heading: "Page not found",
            "Nothing lives at "
            <code class="ident text-mod">(path)</code>
            "."
        )
    })
}

/// A not-found page body with the site's sidebar, for unknown URLs and missing posts.
#[component]
pub async fn missing(cx: &Cx, heading: &str, #[default] child: Child<'_>) -> Result<impl View> {
    Ok(view! {
        (StatusCode::NOT_FOUND)
        search_bar()
        sidebar()
        <main id=(CONTENT_ID) tabindex="-1" class="shell-main">
            <div class="doc-title" style="margin-top: 36px">
                <h1 class="doc-h1">(heading)</h1>
            </div>
            <p class="doc-lead">(child)</p>
            <p class="doc-text" style="margin-top: 18px">
                <a href="/" class="text-mod">"Back to all posts"</a>
            </p>
        </main>
    })
}
