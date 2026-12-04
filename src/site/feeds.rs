use chrono::{DateTime, Utc};
use rss::{ChannelBuilder, Item};
use surrealdb::{Surreal, engine::remote::http::Client};
use surrealdb_types::SurrealValue;
use topcoat::{
    Result,
    context::Cx,
    router::{StatusCode, header::CONTENT_TYPE, route},
};

use crate::{
    data::{
        db::conn,
        markdown::process_markdown,
        posts::{POST_FIELDS, published_posts},
        types::Post,
    },
    seo::{SITE_DESCRIPTION, SITE_NAME, absolute_url, meta_description},
};

const XML: &str = "application/xml";
const TEXT: &str = "text/plain; charset=utf-8";

type Document = (StatusCode, [(topcoat::router::HeaderName, &'static str); 1], String);

/// A failed build answers 503 rather than an empty 200, which feed readers and crawlers would cache.
fn document(name: &str, content_type: &'static str, body: Result<String>) -> Document {
    match body {
        Ok(body) => (StatusCode::OK, [(CONTENT_TYPE, content_type)], body),
        Err(error) => {
            tracing::error!("{name} generation failed: {error}");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                [(CONTENT_TYPE, content_type)],
                String::new(),
            )
        }
    }
}

#[route(GET "/rss.xml")]
async fn serve_rss(cx: &Cx) -> Result<Document> {
    Ok(document("rss", XML, rss_feed(&*conn(cx).await).await))
}

async fn rss_feed(db: &Surreal<Client>) -> Result<String> {
    let mut query = db
        .query(format!(
            "SELECT {POST_FIELDS} FROM post WHERE is_published = true ORDER BY created_at DESC;"
        ))
        .await?;
    let mut posts = query.take::<Vec<Post>>(0)?;

    for post in &mut posts {
        post.created_at = DateTime::parse_from_rfc3339(&post.created_at)?
            .with_timezone(&Utc)
            .to_rfc2822();
        post.body = process_markdown(post.body.clone()).await?;
    }

    let channel = ChannelBuilder::default()
        .title("Rust-DD")
        .link("https://rust-dd.com")
        .description("Rust-DD Blog – Tech Insights & Consulting")
        .items(
            posts
                .into_iter()
                .map(|post| {
                    let mut item = Item::default();
                    item.set_author(post.author.name.to_string());
                    item.set_title(post.title.to_string());
                    item.set_description(post.body.to_string());
                    item.set_link(format!("https://rust-dd.com/post/{}", post.slug.unwrap_or_default()));
                    item.set_pub_date(post.created_at.to_string());
                    item
                })
                .collect::<Vec<_>>(),
        )
        .build();

    Ok(channel.to_string())
}

#[route(GET "/sitemap.xml")]
async fn serve_sitemap(cx: &Cx) -> Result<Document> {
    Ok(document("sitemap", XML, sitemap_xml(&*conn(cx).await).await))
}

async fn sitemap_xml(db: &Surreal<Client>) -> Result<String> {
    #[derive(SurrealValue)]
    struct SitemapPost {
        slug: Option<String>,
        created_at: String,
        content_updated_at: Option<String>,
    }

    impl SitemapPost {
        fn lastmod(&self) -> &str {
            self.content_updated_at.as_deref().unwrap_or(&self.created_at)
        }
    }

    let posts = db
        .query("SELECT slug, <string>created_at AS created_at, <option<string>>content_updated_at AS content_updated_at FROM post WHERE is_published = true ORDER BY created_at DESC;")
        .await?
        .take::<Vec<SitemapPost>>(0)?;
    let mut sitemap = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    sitemap.push_str("<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");

    // Only indexable HTML pages belong here. No changefreq/priority: Google ignores both. lastmod
    // uses content_updated_at, not updated_at, which changes on every view count.
    let latest_change = posts.iter().map(SitemapPost::lastmod).max();
    for (path, lastmod) in [
        ("/", latest_change),
        ("/about", None),
        ("/projects", None),
        ("/opensource", None),
    ] {
        push_sitemap_url(&mut sitemap, &absolute_url(path), lastmod);
    }
    for post in &posts {
        if let Some(slug) = &post.slug {
            push_sitemap_url(
                &mut sitemap,
                &absolute_url(&format!("/post/{slug}")),
                Some(post.lastmod()),
            );
        }
    }
    sitemap.push_str("</urlset>");
    Ok(sitemap)
}

fn push_sitemap_url(sitemap: &mut String, loc: &str, lastmod: Option<&str>) {
    sitemap.push_str("<url>\n");
    sitemap.push_str(&format!("<loc>{loc}</loc>\n"));
    if let Some(lastmod) = lastmod {
        sitemap.push_str(&format!("<lastmod>{lastmod}</lastmod>\n"));
    }
    sitemap.push_str("</url>\n");
}

#[route(GET "/robots.txt")]
async fn serve_robots(cx: &Cx) -> Result<Document> {
    let robots = format!(
        "User-agent: *\nAllow: /\nDisallow: /admin\nDisallow: /api/\n\nSitemap: {}\n",
        absolute_url("/sitemap.xml")
    );
    Ok(document("robots.txt", TEXT, Ok(robots)))
}

/// Plain-markdown site index for LLM crawlers, per https://llmstxt.org.
#[route(GET "/llms.txt")]
async fn serve_llms(cx: &Cx) -> Result<Document> {
    Ok(document("llms.txt", TEXT, llms_txt(&*conn(cx).await).await))
}

async fn llms_txt(db: &Surreal<Client>) -> Result<String> {
    let posts = published_posts(db).await?;
    let mut llms = format!("# {SITE_NAME}\n\n> {SITE_DESCRIPTION}\n\n## Posts\n\n");
    for post in &posts {
        if let Some(slug) = &post.slug {
            let url = absolute_url(&format!("/post/{slug}"));
            llms.push_str(&format!(
                "- [{}]({url}): {}\n",
                post.title,
                meta_description(&post.summary)
            ));
        }
    }
    llms.push_str("\n## Pages\n\n");
    for (title, path, note) in [
        (
            "About Daniel Boros",
            "/about",
            "Bio, CV, research and open-source work of the main author",
        ),
        ("Projects", "/projects", "Apps and developer tools built with Rust"),
        (
            "Open source",
            "/opensource",
            "Open-source Rust crates, frameworks and CLI tools",
        ),
        ("RSS feed", "/rss.xml", "Full text of every post"),
    ] {
        llms.push_str(&format!("- [{title}]({}): {note}\n", absolute_url(path)));
    }
    Ok(llms)
}
