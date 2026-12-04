use serde_json::{Value, json};
use topcoat::{
    Result,
    context::{AsyncCxFn, BoxCxFn, Cx, try_context},
    metadata::{Image, Metadata, OpenGraph, OpenGraphType, Robots, Twitter, TwitterCard, Url},
    view::{Unescaped, View, component, view},
};

use crate::data::types::Post;

pub const SITE_NAME: &str = "Rust-DD";
pub const HOME_TITLE: &str = "Rust-DD: Practical Rust Engineering Blog & Consulting";
pub const SITE_DESCRIPTION: &str = "Practical Rust engineering notes on async, SIMD, CUDA, embedded and quant finance, backed by benchmarks and code. Plus open-source crates and Rust consulting.";
pub const SITE_URL: &str = "https://rust-dd.com";
pub const DEFAULT_OG_IMAGE: &str = "https://rust-dd.com/og-image.png";
const DEFAULT_OG_IMAGE_WIDTH: u32 = 1200;
const DEFAULT_OG_IMAGE_HEIGHT: u32 = 637;
const DEFAULT_OG_IMAGE_ALT: &str = "rust-dd wordmark above Ferris the Rust crab";
const LOGO_URL: &str = "https://rust-dd.com/logo.png";
pub const X_HANDLE: &str = "@rust_dd";
const SOCIAL_PROFILES: &[&str] = &[
    "https://github.com/rust-dd",
    "https://x.com/rust_dd",
    "https://www.linkedin.com/company/rust-dd",
];

const MAX_TITLE_CHARS: usize = 60;
const MAX_DESCRIPTION_CHARS: usize = 160;

pub fn absolute_url(path: &str) -> String {
    let normalized = if path.starts_with('/') {
        path.to_string()
    } else {
        format!("/{path}")
    };

    format!("{SITE_URL}{normalized}")
}

/// Appends the site name only while the result fits the ~60 characters a search result shows.
pub fn page_title(title: &str) -> String {
    let branded = format!("{title} | {SITE_NAME}");
    if branded.chars().count() <= MAX_TITLE_CHARS {
        branded
    } else {
        title.to_string()
    }
}

/// Collapses whitespace and cuts at a word boundary, since search snippets stop around 160 characters.
pub fn meta_description(text: &str) -> String {
    let words = text.split_whitespace().collect::<Vec<_>>();
    let full = words.join(" ");
    if full.chars().count() <= MAX_DESCRIPTION_CHARS {
        return full;
    }

    let mut cut = String::new();
    for word in words {
        // Leaves room for the separating space and the trailing ellipsis.
        if cut.chars().count() + word.chars().count() + 2 > MAX_DESCRIPTION_CHARS {
            break;
        }
        if !cut.is_empty() {
            cut.push(' ');
        }
        cut.push_str(word);
    }

    format!("{}…", cut.trim_end_matches(|c: char| c.is_ascii_punctuation()))
}

/// Site-wide defaults the root layout attaches; pages replace the fields they set.
pub fn site_defaults() -> Metadata {
    Metadata::new()
        .title(SITE_NAME)
        .description(SITE_DESCRIPTION)
        .canonical(Url::Current)
        .theme_color("#1A1210")
        .open_graph(
            OpenGraph::new().site_name(SITE_NAME).image(
                Image::new(DEFAULT_OG_IMAGE)
                    .size(DEFAULT_OG_IMAGE_WIDTH, DEFAULT_OG_IMAGE_HEIGHT)
                    .alt(DEFAULT_OG_IMAGE_ALT),
            ),
        )
        .twitter(
            Twitter::new()
                .card(TwitterCard::SummaryLargeImage)
                .site(X_HANDLE)
                .creator(X_HANDLE),
        )
}

/// An indexable page with its own title and description.
pub fn page(title: impl Into<String>, description: impl Into<String>) -> Metadata {
    Metadata::new()
        .title(page_title(&title.into()))
        .description(description.into())
}

/// A page search engines should skip, such as an error page.
pub fn hidden(title: impl Into<String>, description: impl Into<String>) -> Metadata {
    page(title, description)
        .no_canonical()
        .robots(Robots::new().index(false))
}

/// A post page, previewed as an article with its header image when it has one.
pub fn article(post: &Post) -> Metadata {
    let mut open_graph = OpenGraph::new().kind(OpenGraphType::Article);
    if let Some(image) = &post.header_image {
        open_graph = open_graph.image(Image::new(image.clone()).alt(post.title.clone()));
    }
    let metadata = page(post.title.clone(), meta_description(&post.summary)).open_graph(open_graph);
    if post.is_published {
        metadata
    } else {
        metadata.no_canonical().robots(Robots::new().index(false))
    }
}

/// `<meta property=…>` tags a page computes per request, such as an article's dates.
pub struct HeadTags(BoxCxFn<Result<Vec<(&'static str, String)>>>);

impl HeadTags {
    pub fn new(tags: impl AsyncCxFn<Result<Vec<(&'static str, String)>>>) -> Self {
        Self(BoxCxFn::new(tags))
    }
}

#[component]
pub async fn head_tags(cx: &Cx) -> Result<impl View> {
    let tags = match try_context::<HeadTags>(cx) {
        Some(tags) => tags.0.call(cx).await?,
        None => Vec::new(),
    };
    Ok(view! {
        for (property, content) in tags {
            <meta property=(property) content=(content)>
        }
    })
}

#[component]
pub async fn json_ld(cx: &Cx, value: Value) -> Result<impl View> {
    // Script text is not HTML-escaped, so a `</script>` inside a post title would end the tag early.
    let json = value.to_string().replace('<', "\\u003c");
    Ok(view! {
        <script type="application/ld+json">(Unescaped::new_unchecked(json))</script>
    })
}

fn organization() -> Value {
    json!({
        "@type": "Organization",
        "@id": format!("{SITE_URL}/#organization"),
        "name": SITE_NAME,
        "url": absolute_url("/"),
        "logo": LOGO_URL,
        "sameAs": SOCIAL_PROFILES,
    })
}

pub fn website_graph() -> Value {
    json!({
        "@context": "https://schema.org",
        "@graph": [
            organization(),
            {
                "@type": "WebSite",
                "@id": format!("{SITE_URL}/#website"),
                "url": absolute_url("/"),
                "name": SITE_NAME,
                "alternateName": "rust-dd",
                "description": SITE_DESCRIPTION,
                "inLanguage": "en",
                "publisher": { "@id": format!("{SITE_URL}/#organization") },
            },
        ],
    })
}

pub fn person_graph() -> Value {
    json!({
        "@context": "https://schema.org",
        "@type": "Person",
        "@id": format!("{SITE_URL}/about#person"),
        "name": "Daniel Boros",
        "url": absolute_url("/about"),
        "image": absolute_url("/daniel-boros.jpg"),
        "jobTitle": "Senior Rust Engineer",
        "worksFor": { "@type": "Organization", "name": "Qdrant", "url": "https://qdrant.tech" },
        "alumniOf": [
            { "@type": "CollegeOrUniversity", "name": "Corvinus University of Budapest" },
            { "@type": "CollegeOrUniversity", "name": "Budapest University of Technology and Economics" },
        ],
        "sameAs": ["https://github.com/dancixx", "https://www.linkedin.com/in/daniel-boros-b86a5373/"],
    })
}

pub fn blog_posting(post: &Post, url: &str, image: &str) -> Value {
    let author = &post.author;
    let profiles = [&author.linkedin, &author.github, &author.twitter]
        .into_iter()
        .flatten()
        .map(String::as_str)
        .collect::<Vec<_>>();
    let mut person = json!({ "@type": "Person", "name": author.name });
    if let Some(profile) = profiles.first() {
        person["url"] = json!(profile);
        person["sameAs"] = json!(profiles);
    }
    let keywords = post
        .tags
        .iter()
        .map(|tag| tag.trim())
        .filter(|tag| !tag.is_empty())
        .collect::<Vec<_>>();

    json!({
        "@context": "https://schema.org",
        "@type": "BlogPosting",
        "@id": format!("{url}#article"),
        "mainEntityOfPage": url,
        "headline": post.title,
        "description": post.summary,
        "image": image,
        "datePublished": post.created_at,
        "dateModified": post.content_updated_at.as_deref().unwrap_or(&post.created_at),
        "author": person,
        "publisher": organization(),
        "keywords": keywords,
        "inLanguage": "en",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_description_only_collapses_whitespace() {
        assert_eq!(meta_description("  Fast\nasync   Rust. "), "Fast async Rust.");
    }

    #[test]
    fn long_description_is_cut_at_a_word_boundary() {
        let summary = "word, ".repeat(60);
        let description = meta_description(&summary);

        assert!(description.chars().count() <= MAX_DESCRIPTION_CHARS);
        assert!(description.ends_with("word…"));
    }

    #[test]
    fn page_title_brands_only_titles_that_still_fit() {
        assert_eq!(
            page_title("Inline Assembly in Rust"),
            "Inline Assembly in Rust | Rust-DD"
        );

        let long = "Building a Rust library for DHT11 sensor: A Step-by-Step Guide";
        assert_eq!(page_title(long), long);
    }
}
