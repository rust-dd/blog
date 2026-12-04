use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

use crate::data::types::Post;

pub fn post_href(post: &Post) -> String {
    format!("/post/{}", post.slug.as_deref().unwrap_or_default())
}

#[component]
pub async fn post_list(cx: &Cx, posts: &[Post]) -> Result<impl View> {
    Ok(view! {
        <ul class="post-list">
            for post in posts {
                <li class="post-row">
                    <time datetime=(&post.created_at)>(post.published_on())</time>
                    <a href=(post_href(post)) class="post-row-title">(&post.title)</a>
                    if let Some(topic) = &post.topic {
                        <span class="post-row-topic">(topic)</span>
                    }
                </li>
            }
        </ul>
    })
}
