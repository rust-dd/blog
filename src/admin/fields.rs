use topcoat::{
    Result,
    context::Cx,
    runtime::{Event, Signal},
    view::{View, component, view},
};

use super::types::{AdminAuthor, PostInput};
use crate::topics::TOPICS;

/// Author, topic, tags and the extra options, all submitted with the editor form.
#[component]
pub async fn details_fields(
    cx: &Cx,
    input: &PostInput,
    authors: &[AdminAuthor],
    image: &Signal<String>,
) -> Result<impl View> {
    let topic = input.topic.as_deref().unwrap_or_default();
    Ok(view! {
        <div class="admin-metadata">
            <div>
                <label for="post-author">"Author"</label>
                <select id="post-author" name="author_id" form="admin-editor">
                    if authors.is_empty() {
                        <option value="">"No authors available"</option>
                    }
                    for author in authors {
                        <option
                            value=(&author.id)
                            selected=(input.author_id == author.id)
                        >
                            (&author.name)
                        </option>
                    }
                </select>
            </div>
            <div>
                <label for="post-topic">"Topic"</label>
                <select id="post-topic" name="topic" form="admin-editor">
                    <option value="" selected=(topic.is_empty())>"No topic"</option>
                    for item in TOPICS {
                        <option value=(item.name) selected=(topic == item.name)>
                            (item.name)
                        </option>
                    }
                </select>
            </div>
            <div>
                <label for="post-tags">"Tags"</label>
                <input
                    id="post-tags"
                    name="tags"
                    form="admin-editor"
                    placeholder="rust, async, systems"
                    value=(input.tags.join(", "))
                >
            </div>
        </div>
        <details class="admin-options">
            <summary>"More options"</summary>
            <div class="admin-extra-fields">
                <div>
                    <label for="post-image">"Header image URL"</label>
                    <input
                        id="post-image"
                        name="header_image"
                        form="admin-editor"
                        type="url"
                        placeholder="https://…"
                        value=(input.header_image.as_deref().unwrap_or_default())
                        @input=$(|e: Event| image.set(e.target.value))
                    >
                </div>
                <label class="admin-checkbox">
                    <input
                        type="checkbox"
                        name="show_cta"
                        form="admin-editor"
                        checked=(input.show_cta)
                    >
                    "Show contact invitation at the end of this post"
                </label>
            </div>
        </details>
    })
}
