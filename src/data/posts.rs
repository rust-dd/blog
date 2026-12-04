use std::collections::BTreeSet;

use rusqlite::{Connection, OptionalExtension, params};
use topcoat::Result;

use super::{
    db::Db,
    markdown::{first_code_block, highlight_code, render_markdown},
    types::{Post, PostPage, RelatedPosts, post_columns},
};

const SEE_ALSO: usize = 3;
const SNIPPET_LINES: usize = 20;

fn published(conn: &Connection, body: &str, order: &str) -> Result<Vec<Post>> {
    let mut statement = conn.prepare_cached(&format!(
        "SELECT {} FROM post p JOIN author a ON a.id = p.author_id WHERE p.is_published = 1 ORDER BY {order}",
        post_columns(body)
    ))?;
    let posts = statement
        .query_map([], Post::from_row)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(posts.into_iter().map(hide_author_email).collect())
}

/// Every published post, newest first, without bodies: listings never render them.
pub fn published_posts(conn: &mut Connection) -> Result<Vec<Post>> {
    published(conn, "''", "p.created_at DESC")
}

/// Every published post with its Markdown body, newest first, for the RSS feed.
pub fn published_with_bodies(conn: &mut Connection) -> Result<Vec<Post>> {
    published(conn, "p.body", "p.created_at DESC")
}

fn published_by_slug(conn: &mut Connection, slug: &str) -> Result<Option<Post>> {
    let post = conn
        .prepare_cached(&format!(
            "SELECT {} FROM post p JOIN author a ON a.id = p.author_id WHERE p.slug = ?1 AND p.is_published = 1",
            post_columns("p.body")
        ))?
        .query_row([slug], Post::from_row)
        .optional()?;
    Ok(post.map(hide_author_email))
}

/// `Ok(None)` when no published post has this slug, so the page can answer with a real 404.
pub async fn post_page(db: &Db, slug: &str) -> Result<Option<PostPage>> {
    let slug = slug.to_owned();
    let Some(mut post) = db.run(move |conn| published_by_slug(conn, &slug)).await? else {
        return Ok(None);
    };
    let rendered = render_markdown(std::mem::take(&mut post.body)).await?;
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
pub async fn latest_snippet(db: &Db) -> Result<Option<String>> {
    let body = db
        .run(|conn| {
            Ok(conn
                .prepare_cached("SELECT body FROM post WHERE is_published = 1 ORDER BY created_at DESC LIMIT 1")?
                .query_row([], |row| row.get::<_, String>(0))
                .optional()?)
        })
        .await?;
    let Some((language, code)) = body.and_then(|body| first_code_block(&body, SNIPPET_LINES)) else {
        return Ok(None);
    };
    Ok(Some(highlight_code(&code, &language)?))
}

pub async fn increment_views(db: &Db, id: String) -> Result<()> {
    db.run(move |conn| {
        conn.execute(
            "UPDATE post SET total_views = total_views + 1 WHERE id = ?1 AND is_published = 1",
            params![id],
        )?;
        Ok(())
    })
    .await
}

/// Author emails are personal inboxes that no page shows, so they never leave the server.
fn hide_author_email(mut post: Post) -> Post {
    post.author.email.clear();
    post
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
