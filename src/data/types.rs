use rusqlite::Row;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Author {
    pub id: String,
    pub name: String,
    pub email: String,
    pub bio: Option<String>,
    pub linkedin: Option<String>,
    pub twitter: Option<String>,
    pub github: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Post {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub body: String,
    pub tags: Vec<String>,
    pub topic: Option<String>,
    pub author: Author,
    pub read_time: u32,
    pub total_views: u32,
    pub slug: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    /// Last change to the title, summary or body; `updated_at` also moves on view counts.
    pub content_updated_at: Option<String>,
    pub is_published: bool,
    pub header_image: Option<String>,
    pub show_cta: bool,
}

/// Columns `Post::from_row` reads, in order; `body` is a parameter so listings can skip it.
pub fn post_columns(body: &str) -> String {
    format!(
        "p.id, p.title, p.summary, {body}, p.tags, p.topic, p.read_time, p.total_views, p.slug, p.created_at, \
         p.updated_at, p.content_updated_at, p.is_published, p.header_image, p.show_cta, \
         a.id, a.name, a.email, a.bio, a.linkedin, a.twitter, a.github"
    )
}

impl Post {
    pub fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        let tags = row.get::<_, String>(4)?;
        Ok(Self {
            id: row.get(0)?,
            title: row.get(1)?,
            summary: row.get(2)?,
            body: row.get(3)?,
            tags: serde_json::from_str::<Vec<String>>(&tags).unwrap_or_default(),
            topic: row.get(5)?,
            read_time: row.get(6)?,
            total_views: row.get(7)?,
            slug: row.get(8)?,
            created_at: row.get(9)?,
            updated_at: row.get(10)?,
            content_updated_at: row.get(11)?,
            is_published: row.get(12)?,
            header_image: row.get(13)?,
            show_cta: row.get(14)?,
            author: Author {
                id: row.get(15)?,
                name: row.get(16)?,
                email: row.get(17)?,
                bio: row.get(18)?,
                linkedin: row.get(19)?,
                twitter: row.get(20)?,
                github: row.get(21)?,
            },
        })
    }

    /// `created_at` formatted for display, e.g. "Oct 1, 2024".
    pub fn published_on(&self) -> String {
        display_date(&self.created_at).unwrap_or_else(|| self.created_at.clone())
    }

    /// Display date of the last content edit, only when it fell on a later day than publishing.
    pub fn updated_on(&self) -> Option<String> {
        let updated = display_date(self.content_updated_at.as_deref()?)?;
        (updated != self.published_on()).then_some(updated)
    }
}

fn display_date(timestamp: &str) -> Option<String> {
    chrono::DateTime::parse_from_rfc3339(timestamp)
        .ok()
        .map(|date| date.with_timezone(&chrono::Utc).format("%b %-d, %Y").to_string())
}

impl Default for Post {
    fn default() -> Self {
        Self {
            id: String::new(),
            title: String::new(),
            summary: String::new(),
            body: String::new(),
            tags: vec![],
            topic: None,
            author: Author::default(),
            read_time: 0,
            total_views: 0,
            slug: None,
            created_at: String::new(),
            updated_at: String::new(),
            content_updated_at: None,
            is_published: true,
            header_image: None,
            show_cta: false,
        }
    }
}

/// An h2 of a rendered post body, listed in the sidebar.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Section {
    pub id: String,
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PostPage {
    pub post: Post,
    pub sections: Vec<Section>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct RelatedPosts {
    pub see_also: Vec<Post>,
    pub same_topic: Vec<Post>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn post(created_at: &str, content_updated_at: Option<&str>) -> Post {
        Post {
            created_at: created_at.into(),
            content_updated_at: content_updated_at.map(Into::into),
            ..Post::default()
        }
    }

    #[test]
    fn unedited_and_same_day_posts_show_no_update() {
        assert_eq!(post("2024-10-01T09:00:00Z", None).updated_on(), None);
        assert_eq!(
            post("2024-10-01T09:00:00Z", Some("2024-10-01T18:30:00Z")).updated_on(),
            None
        );
    }

    #[test]
    fn later_edits_show_their_date() {
        let edited = post("2024-10-01T09:00:00Z", Some("2025-02-03T10:00:00.123456Z"));
        assert_eq!(edited.updated_on().as_deref(), Some("Feb 3, 2025"));
    }
}
