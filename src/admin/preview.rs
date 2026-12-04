use std::hash::{DefaultHasher, Hash, Hasher};

use topcoat::{
    Result,
    asset::{asset, asset_config},
    context::Cx,
    runtime::{Signal, shard},
    view::{View, view},
};

use super::auth;
use crate::data::markdown::process_markdown;

const MAX_MARKDOWN_BYTES: usize = 1_000_000;

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The post as it will look, re-rendered on the server as the fields change. It runs in a
/// sandboxed frame, so HTML pasted into the Markdown cannot script the admin session.
#[shard("/admin/preview")]
pub async fn preview(
    cx: &Cx,
    title: Signal<String>,
    summary: Signal<String>,
    body: Signal<String>,
    image: Signal<String>,
) -> Result<impl View> {
    let (title, summary, body, image) = (title.get(), summary.get(), body.get(), image.get());
    let rendered = if !auth::authenticated(cx) {
        Err("Sign in again to update the preview.".to_owned())
    } else if body.len() > MAX_MARKDOWN_BYTES {
        Err("The Markdown is too long to preview.".to_owned())
    } else {
        process_markdown(body)
            .await
            .map_err(|error| auth::public(&error).message)
    };
    let image = image.trim();
    let image = if image.is_empty() {
        String::new()
    } else {
        format!("<img class=\"post-header-image\" src=\"{}\" alt=\"\">", escape(image))
    };
    let stylesheet = asset_config(cx).resolve(cx, asset!("assets/tailwind.css"));
    let srcdoc = format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><base target=\"_blank\"><link rel=\"stylesheet\" href=\"{stylesheet}\"><link rel=\"stylesheet\" href=\"/katex.min.css\"><link rel=\"stylesheet\" href=\"https://fonts.googleapis.com/css2?family=Fira+Sans:wght@400;500;600;700&family=Source+Code+Pro:wght@400;500;600&family=Source+Serif+4:opsz,wght@8..60,400..700&display=swap\"></head><body class=\"bg-bg text-fg font-sans\"><main class=\"admin-preview-page\"><h1 class=\"doc-h1\">{}</h1><p class=\"doc-lead\">{}</p>{image}<div class=\"prose post-body\">{}</div></main></body></html>",
        escape(&title),
        escape(&summary),
        rendered.as_deref().unwrap_or_default(),
    );
    let mut hasher = DefaultHasher::new();
    srcdoc.hash(&mut hasher);
    // A new id replaces the frame instead of navigating it, keeping updates out of session history.
    let frame_id = format!("admin-preview-{:x}", hasher.finish());

    Ok(view! {
        <section class="admin-preview-pane" aria-label="Post preview">
            <div class="admin-pane-label">"LIVE PREVIEW"</div>
            if let Err(message) = &rendered {
                <p class="admin-error" role="alert">(message)</p>
            }
            <iframe
                id=(frame_id)
                title="Live post preview"
                class="admin-preview-frame"
                sandbox="allow-popups allow-popups-to-escape-sandbox"
                srcdoc=(srcdoc)
            ></iframe>
        </section>
    })
}
