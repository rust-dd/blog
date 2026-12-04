//! One-time copy of the posts out of the old SurrealDB, run while the SQLite database is empty.

use std::env;

use base64::Engine;
use chrono::{DateTime, SecondsFormat, Utc};
use rusqlite::{Connection, params};
use serde::Deserialize;
use topcoat::{Error, Result};

use super::db::Db;

const AUTHORS: &str = "SELECT record::id(id) AS id, name, email, bio, linkedin, twitter, github FROM author;";
const POSTS: &str = "SELECT record::id(id) AS id, title, summary, body, slug, tags, topic, record::id(author) AS author_id, \
     read_time, total_views, <string>created_at AS created_at, <option<string>>first_published_at AS first_published_at, \
     <string>updated_at AS updated_at, <option<string>>content_updated_at AS content_updated_at, is_published, \
     header_image, show_cta FROM post;";

#[derive(Deserialize)]
struct Signin {
    token: String,
}

#[derive(Deserialize)]
struct Answer<T> {
    status: String,
    result: T,
}

#[derive(Deserialize)]
struct Author {
    id: String,
    name: String,
    email: Option<String>,
    bio: Option<String>,
    linkedin: Option<String>,
    twitter: Option<String>,
    github: Option<String>,
}

#[derive(Deserialize)]
struct Post {
    id: String,
    title: String,
    summary: String,
    body: String,
    slug: Option<String>,
    tags: Vec<String>,
    topic: Option<String>,
    author_id: String,
    read_time: Option<i64>,
    total_views: Option<i64>,
    created_at: String,
    first_published_at: Option<String>,
    updated_at: String,
    content_updated_at: Option<String>,
    is_published: bool,
    header_image: Option<String>,
    show_cta: Option<bool>,
}

/// Copies authors and posts from SurrealDB when `SURREAL_HOST` is set and no post exists yet.
pub async fn import_from_surreal(db: &Db) -> Result<()> {
    let Ok(host) = env::var("SURREAL_HOST") else {
        return Ok(());
    };
    if db
        .run(|conn| Ok(conn.query_row("SELECT count(*) FROM post", [], |row| row.get::<_, i64>(0))?))
        .await?
        > 0
    {
        return Ok(());
    }
    let protocol = env::var("SURREAL_PROTOCOL").unwrap_or_else(|_| "http".into());
    let ns = env::var("SURREAL_NS").unwrap_or_else(|_| "rustblog".into());
    let db_name = env::var("SURREAL_DB").unwrap_or_else(|_| "rustblog".into());
    let client = reqwest::Client::new();
    // The database-level service user is what the old app signed in with; root is the local fallback.
    let auth = match (env::var("SURREAL_USER"), env::var("SURREAL_PASS")) {
        (Ok(user), Ok(pass)) => {
            let signin = client
                .post(format!("{protocol}://{host}/signin"))
                .header("Accept", "application/json")
                .json(&serde_json::json!({ "ns": ns, "db": db_name, "user": user, "pass": pass }))
                .send()
                .await?
                .error_for_status()?
                .json::<Signin>()
                .await?;
            format!("Bearer {}", signin.token)
        }
        _ => {
            let user = env::var("SURREAL_ROOT_USER")?;
            let pass = env::var("SURREAL_ROOT_PASS")?;
            let credentials = base64::engine::general_purpose::STANDARD.encode(format!("{user}:{pass}"));
            format!("Basic {credentials}")
        }
    };
    let query = |sql: &'static str| {
        client
            .post(format!("{protocol}://{host}/sql"))
            .header("Authorization", &auth)
            .header("Accept", "application/json")
            .header("Surreal-NS", &ns)
            .header("Surreal-DB", &db_name)
            .body(sql)
            .send()
    };
    let authors = query(AUTHORS)
        .await?
        .error_for_status()?
        .json::<Vec<Answer<Vec<Author>>>>()
        .await?;
    let posts = query(POSTS)
        .await?
        .error_for_status()?
        .json::<Vec<Answer<Vec<Post>>>>()
        .await?;
    let (Some(authors), Some(posts)) = (authors.into_iter().next(), posts.into_iter().next()) else {
        return Err(Error::msg("SurrealDB returned no result"));
    };
    if authors.status != "OK" || posts.status != "OK" {
        return Err(Error::msg("SurrealDB rejected the export query"));
    }
    let (authors, posts) = (authors.result, posts.result);
    let counts = (authors.len(), posts.len());
    db.run(move |conn| insert(conn, authors, posts)).await?;
    tracing::info!("imported {} authors and {} posts from SurrealDB", counts.0, counts.1);
    Ok(())
}

/// Surreal timestamps vary in precision; one format keeps them sortable as text.
fn timestamp(value: &str) -> Result<String> {
    Ok(DateTime::parse_from_rfc3339(value)?
        .with_timezone(&Utc)
        .to_rfc3339_opts(SecondsFormat::Millis, true))
}

fn insert(conn: &mut Connection, authors: Vec<Author>, posts: Vec<Post>) -> Result<()> {
    let tx = conn.transaction()?;
    for author in authors {
        tx.execute(
            "INSERT INTO author (id, name, email, bio, linkedin, twitter, github) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                author.id,
                author.name,
                author.email.unwrap_or_default(),
                author.bio,
                author.linkedin,
                author.twitter,
                author.github
            ],
        )?;
    }
    for post in posts {
        let first_published_at = post.first_published_at.as_deref().map(timestamp).transpose()?;
        let content_updated_at = post.content_updated_at.as_deref().map(timestamp).transpose()?;
        tx.execute(
            "INSERT INTO post (id, title, summary, body, slug, tags, topic, author_id, read_time, total_views, \
             created_at, first_published_at, updated_at, content_updated_at, is_published, header_image, show_cta) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
            params![
                post.id,
                post.title,
                post.summary,
                post.body,
                post.slug,
                serde_json::to_string(&post.tags)?,
                post.topic,
                post.author_id,
                post.read_time.unwrap_or(1).max(1),
                post.total_views.unwrap_or_default(),
                timestamp(&post.created_at)?,
                first_published_at,
                timestamp(&post.updated_at)?,
                content_updated_at,
                post.is_published,
                post.header_image,
                post.show_cta.unwrap_or_default(),
            ],
        )?;
    }
    tx.commit()?;
    Ok(())
}
