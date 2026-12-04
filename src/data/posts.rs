use std::collections::BTreeSet;

use surrealdb::{Surreal, engine::remote::http::Client};
use surrealdb_types::{RecordId, SurrealValue};
use topcoat::Result;

use super::{
    markdown::{first_code_block, highlight_code, render_markdown},
    types::{Post, PostPage, RelatedPosts},
};

/// Projection for `Post`: datetimes arrive as strings, and `<option<string>>` keeps an unset
/// `content_updated_at` as NONE instead of the text "NONE" that `<string>` would produce.
pub const POST_FIELDS: &str = "*, author.*, <string>created_at AS created_at, <string>updated_at AS updated_at, <option<string>>content_updated_at AS content_updated_at";

const SEE_ALSO: usize = 3;
const SNIPPET_LINES: usize = 20;

/// Every published post, newest first, without bodies: listings never render them.
pub async fn published_posts(db: &Surreal<Client>) -> Result<Vec<Post>> {
    let mut query = db
        .query(format!(
            "SELECT {POST_FIELDS}, '' AS body FROM post WHERE is_published = true ORDER BY created_at DESC;"
        ))
        .await?;
    let mut posts = query.take::<Vec<Post>>(0)?;
    posts.iter_mut().for_each(hide_author_email);
    Ok(posts)
}

/// `Ok(None)` when no published post has this slug, so the page can answer with a real 404.
pub async fn post_page(db: &Surreal<Client>, slug: &str) -> Result<Option<PostPage>> {
    let mut query = db
        .query(format!(
            "SELECT {POST_FIELDS} FROM post WHERE slug = $slug AND is_published = true;"
        ))
        .bind(("slug", slug.to_owned()))
        .await?;
    let Some(mut post) = query.take::<Vec<Post>>(0)?.into_iter().next() else {
        return Ok(None);
    };
    hide_author_email(&mut post);
    let rendered = render_markdown(post.body.clone()).await?;
    post.body = rendered.html;
    Ok(Some(PostPage {
        post,
        sections: rendered.sections,
    }))
}

/// Posts in the same module, plus the ones sharing the most tags with `slug`.
pub fn related_posts(posts: &[Post], slug: &str) -> RelatedPosts {
    fn tags_of(post: &Post) -> BTreeSet<String> {
        post.tags
            .iter()
            .map(|tag| tag.trim().to_lowercase())
            .filter(|tag| !tag.is_empty())
            .collect()
    }

    let is_current = |post: &Post| post.slug.as_deref() == Some(slug);
    let Some(current) = posts.iter().find(|post| is_current(post)) else {
        return RelatedPosts::default();
    };
    let current_tags = tags_of(current);
    let same_topic = match &current.topic {
        Some(topic) => posts
            .iter()
            .filter(|post| !is_current(post) && post.topic.as_ref() == Some(topic))
            .cloned()
            .collect(),
        None => Vec::new(),
    };
    let mut related = posts
        .iter()
        .filter(|post| !is_current(post))
        .map(|post| (tags_of(post).intersection(&current_tags).count(), post))
        .collect::<Vec<_>>();
    // Stable sort, so posts sharing as many tags keep their newest-first order.
    related.sort_by_key(|(shared_tags, _)| std::cmp::Reverse(*shared_tags));
    let see_also = related
        .into_iter()
        .take(SEE_ALSO)
        .map(|(_, post)| post.clone())
        .collect();

    RelatedPosts { see_also, same_topic }
}

/// Highlighted first code block of the newest post, for the home page.
pub async fn latest_snippet(db: &Surreal<Client>) -> Result<Option<String>> {
    #[derive(SurrealValue)]
    struct Latest {
        body: String,
        // Projected only because ORDER BY fields must appear in the selection.
        #[allow(dead_code)]
        created_at: String,
    }

    let mut query = db
        .query("SELECT body, <string>created_at AS created_at FROM post WHERE is_published = true ORDER BY created_at DESC LIMIT 1;")
        .await?;
    let Some(latest) = query.take::<Vec<Latest>>(0)?.into_iter().next() else {
        return Ok(None);
    };
    let Some((language, code)) = first_code_block(&latest.body, SNIPPET_LINES) else {
        return Ok(None);
    };
    Ok(Some(highlight_code(&code, &language)?))
}

pub async fn increment_views(db: &Surreal<Client>, id: String) -> Result<()> {
    db.query("UPDATE $post SET total_views = total_views + 1 WHERE is_published = true;")
        .bind(("post", RecordId::new("post", id)))
        .await?
        .check()?;
    Ok(())
}

/// Author emails are personal inboxes that no page shows, so they never leave the server.
fn hide_author_email(post: &mut Post) {
    post.author.email.clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn post(slug: &str, topic: Option<&str>, tags: &[&str]) -> Post {
        Post {
            slug: Some(slug.into()),
            topic: topic.map(Into::into),
            tags: tags.iter().map(|tag| tag.to_string()).collect(),
            ..Post::default()
        }
    }

    #[test]
    fn related_posts_rank_shared_tags_and_list_the_module() {
        let posts = [
            post("current", Some("async"), &["tokio", "futures"]),
            post("one-tag", Some("web"), &["Tokio "]),
            post("same-module", Some("async"), &[]),
            post("two-tags", None, &["tokio", "futures"]),
        ];
        let related = related_posts(&posts, "current");
        let slugs = |list: &[Post]| list.iter().map(|post| post.slug.clone().unwrap()).collect::<Vec<_>>();

        assert_eq!(slugs(&related.same_topic), ["same-module"]);
        assert_eq!(slugs(&related.see_also), ["two-tags", "one-tag", "same-module"]);
        assert_eq!(related_posts(&posts, "missing"), RelatedPosts::default());
    }
}
