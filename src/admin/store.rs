use std::sync::LazyLock;

use regex::Regex;
use rusqlite::{Connection, OptionalExtension, params};
use topcoat::Result;

use super::{
    auth::error,
    types::{AdminAuthor, AdminPost, PostInput},
};
use crate::data::{
    db::now,
    types::{Post, post_columns},
};

/// The slug SurrealDB's `string::slug` produced, so URLs of renamed posts keep the same shape.
pub fn slug(title: &str) -> String {
    static ALLOWED: LazyLock<Regex> = LazyLock::new(|| Regex::new("[^a-z0-9-_]").unwrap());
    static HYPHENS: LazyLock<Regex> = LazyLock::new(|| Regex::new("-+").unwrap());
    let mut ascii = deunicode::deunicode(title);
    ascii.make_ascii_lowercase();
    let simple = ALLOWED.replace_all(&ascii, "-");
    HYPHENS.replace_all(&simple, "-").trim_matches('-').to_owned()
}

/// Minutes at 200 words a minute, at least one.
pub fn read_time(body: &str) -> u32 {
    u32::try_from(body.split_whitespace().count() / 200)
        .unwrap_or(u32::MAX)
        .max(1)
}

fn admin_post(post: Post) -> AdminPost {
    AdminPost {
        id: post.id,
        input: PostInput {
            title: post.title,
            summary: post.summary,
            body: post.body,
            author_id: post.author.id,
            topic: post.topic,
            tags: post.tags,
            header_image: post.header_image,
            show_cta: post.show_cta,
        },
        is_published: post.is_published,
        slug: post.slug,
        created_at: post.created_at,
        revision: post.updated_at,
    }
}

pub fn list(conn: &mut Connection) -> Result<Vec<AdminPost>> {
    let posts = conn
        .prepare_cached(&format!(
            "SELECT {} FROM post p JOIN author a ON a.id = p.author_id ORDER BY p.created_at DESC",
            post_columns("''")
        ))?
        .query_map([], Post::from_row)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(posts.into_iter().map(admin_post).collect())
}

pub fn authors(conn: &mut Connection) -> Result<Vec<AdminAuthor>> {
    Ok(conn
        .prepare_cached("SELECT id, name FROM author ORDER BY name")?
        .query_map([], |row| {
            Ok(AdminAuthor {
                id: row.get(0)?,
                name: row.get(1)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?)
}

pub fn load(conn: &mut Connection, id: String) -> Result<AdminPost> {
    conn.prepare_cached(&format!(
        "SELECT {} FROM post p JOIN author a ON a.id = p.author_id WHERE p.id = ?1",
        post_columns("p.body")
    ))?
    .query_row([&id], Post::from_row)
    .optional()?
    .map(admin_post)
    .ok_or_else(|| error(404, "Post not found."))
}

pub fn save(conn: &mut Connection, id: Option<String>, input: PostInput) -> Result<AdminPost> {
    input.validate().map_err(|message| error(400, message))?;
    let tx = conn.transaction()?;
    let author_exists = tx
        .query_row("SELECT 1 FROM author WHERE id = ?1", [&input.author_id], |_| Ok(()))
        .optional()?
        .is_some();
    if !author_exists {
        return Err(error(400, "Choose an existing author."));
    }
    let title = input.title.trim().to_owned();
    let summary = input.summary.trim().to_owned();
    let tags = serde_json::to_string(&input.tags.iter().map(|tag| tag.trim()).collect::<Vec<_>>())?;
    let now = now();
    let id = match id {
        Some(id) => {
            let (old_title, old_summary, old_body) = tx
                .query_row("SELECT title, summary, body FROM post WHERE id = ?1", [&id], |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                    ))
                })
                .optional()?
                .ok_or_else(|| error(404, "Post not found."))?;
            let content_changed = old_title != title || old_summary != summary || old_body != input.body;
            tx.execute(
                "UPDATE post SET title = ?2, summary = ?3, body = ?4, author_id = ?5, topic = ?6, tags = ?7, \
                 header_image = ?8, show_cta = ?9, updated_at = ?10, \
                 slug = CASE WHEN ?11 THEN ?12 ELSE slug END, \
                 read_time = CASE WHEN ?13 THEN ?14 ELSE read_time END, \
                 content_updated_at = CASE WHEN ?15 THEN ?10 ELSE content_updated_at END \
                 WHERE id = ?1",
                params![
                    id,
                    title,
                    summary,
                    input.body,
                    input.author_id,
                    input.topic,
                    tags,
                    input.header_image,
                    input.show_cta,
                    now,
                    old_title != title,
                    slug(&title),
                    old_body != input.body,
                    read_time(&input.body),
                    content_changed,
                ],
            )?;
            id
        }
        None => {
            let mut bytes = [0u8; 16];
            getrandom::fill(&mut bytes).map_err(|_| error(500, "Could not create a post identifier."))?;
            let id = bytes.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
            tx.execute(
                "INSERT INTO post (id, title, summary, body, slug, tags, topic, author_id, read_time, created_at, \
                 updated_at, header_image, show_cta) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?10, ?11, ?12)",
                params![
                    id,
                    title,
                    summary,
                    input.body,
                    slug(&title),
                    tags,
                    input.topic,
                    input.author_id,
                    read_time(&input.body),
                    now,
                    input.header_image,
                    input.show_cta,
                ],
            )?;
            id
        }
    };
    tx.commit()?;
    load(conn, id)
}

/// The first publication stamps the date; unpublishing and republishing keep it.
pub fn publish(conn: &mut Connection, id: String, published: bool) -> Result<AdminPost> {
    let tx = conn.transaction()?;
    let (mut created_at, mut first_published_at, is_published) = tx
        .query_row(
            "SELECT created_at, first_published_at, is_published FROM post WHERE id = ?1",
            [&id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, Option<String>>(1)?,
                    row.get::<_, bool>(2)?,
                ))
            },
        )
        .optional()?
        .ok_or_else(|| error(404, "Post not found."))?;
    if first_published_at.is_none() && is_published {
        first_published_at = Some(created_at.clone());
    }
    if published && first_published_at.is_none() {
        created_at = now();
        first_published_at = Some(created_at.clone());
    }
    tx.execute(
        "UPDATE post SET created_at = ?2, first_published_at = ?3, is_published = ?4, updated_at = ?5 WHERE id = ?1",
        params![id, created_at, first_published_at, published, now()],
    )?;
    tx.commit()?;
    load(conn, id)
}

pub fn delete(conn: &mut Connection, id: String) -> Result<()> {
    if conn.execute("DELETE FROM post WHERE id = ?1", [&id])? == 0 {
        return Err(error(404, "Post not found."));
    }
    Ok(())
}

#[cfg(test)]
#[path = "store_tests.rs"]
mod tests;
