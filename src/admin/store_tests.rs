use super::*;

fn setup() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    conn.execute_batch(include_str!("../data/schema.sql")).unwrap();
    conn.execute(
        "INSERT INTO author (id, name, email) VALUES ('daniel', 'Daniel Boros', 'info@rust-dd.com')",
        [],
    )
    .unwrap();
    conn
}

fn input() -> PostInput {
    PostInput {
        title: "A Rust post".into(),
        summary: "Summary".into(),
        body: "## Introduction\n\n```rust\nfn main() {}\n```".into(),
        author_id: "daniel".into(),
        topic: Some("web".into()),
        tags: vec!["Rust".into()],
        ..PostInput::default()
    }
}

fn published_slugs(conn: &mut Connection) -> Vec<String> {
    crate::data::posts::published_posts(conn)
        .unwrap()
        .into_iter()
        .filter_map(|post| post.slug)
        .collect()
}

#[test]
fn public_reads_hide_drafts_and_unpublished_posts() {
    let mut conn = setup();
    let post = save(&mut conn, None, input()).unwrap();
    assert!(published_slugs(&mut conn).is_empty());
    publish(&mut conn, post.id.clone(), true).unwrap();
    assert_eq!(published_slugs(&mut conn), ["a-rust-post"]);
    publish(&mut conn, post.id, false).unwrap();
    assert!(published_slugs(&mut conn).is_empty());
}

#[test]
fn drafts_save_publish_and_delete() {
    let mut conn = setup();
    let draft = save(&mut conn, None, input()).unwrap();
    assert!(!draft.is_published);
    assert_eq!(draft.slug.as_deref(), Some("a-rust-post"));
    assert_eq!(authors(&mut conn).unwrap().len(), 1);
    assert_eq!(list(&mut conn).unwrap().len(), 1);
    let mut changed = draft.input.clone();
    changed.body.push_str("\n\nA saved edit.");
    let saved = save(&mut conn, Some(draft.id.clone()), changed.clone()).unwrap();
    assert_eq!(saved.input, changed);
    assert!(!saved.is_published);
    let published = publish(&mut conn, draft.id.clone(), true).unwrap();
    assert!(published.is_published);
    let saved = save(&mut conn, Some(draft.id.clone()), changed).unwrap();
    assert!(saved.is_published);
    assert_eq!(saved.created_at, published.created_at);
    let unpublished = publish(&mut conn, draft.id.clone(), false).unwrap();
    assert!(!unpublished.is_published);
    let republished = publish(&mut conn, draft.id.clone(), true).unwrap();
    assert_eq!(republished.created_at, published.created_at);
    delete(&mut conn, draft.id.clone()).unwrap();
    assert!(load(&mut conn, draft.id).is_err());
    assert!(list(&mut conn).unwrap().is_empty());
}

#[test]
fn renaming_reslugs_and_editing_text_marks_the_content_change() {
    let mut conn = setup();
    let post = save(&mut conn, None, input()).unwrap();
    let content_updated = |conn: &mut Connection| {
        conn.query_row("SELECT content_updated_at FROM post", [], |row| {
            row.get::<_, Option<String>>(0)
        })
        .unwrap()
    };
    assert_eq!(content_updated(&mut conn), None);

    let mut retagged = post.input.clone();
    retagged.tags = vec!["async".into()];
    save(&mut conn, Some(post.id.clone()), retagged.clone()).unwrap();
    assert_eq!(content_updated(&mut conn), None);

    let mut renamed = retagged;
    renamed.title = "Ünnep: Rust & Zig 🦀".into();
    renamed.body = "word ".repeat(450);
    let saved = save(&mut conn, Some(post.id), renamed).unwrap();
    assert_eq!(saved.slug.as_deref(), Some("unnep-rust-zig-crab"));
    assert!(content_updated(&mut conn).is_some());
    let read_time = conn
        .query_row("SELECT read_time FROM post", [], |row| row.get::<_, u32>(0))
        .unwrap();
    assert_eq!(read_time, 2);
}

#[test]
fn missing_posts_and_authors_are_rejected_without_creating_records() {
    let mut conn = setup();
    assert!(publish(&mut conn, "missing".into(), true).is_err());
    assert!(delete(&mut conn, "missing".into()).is_err());
    assert!(save(&mut conn, Some("missing".into()), input()).is_err());
    let mut invalid = input();
    invalid.author_id = "missing".into();
    assert!(save(&mut conn, None, invalid).is_err());
    assert!(list(&mut conn).unwrap().is_empty());
}

#[test]
fn slugs_match_surrealdb() {
    assert_eq!(
        slug("🦀 Scientific Computing Benchmark: Rust 🦀 vs Zig ⚡ vs the father C"),
        "crab-scientific-computing-benchmark-rust-crab-vs-zig-zap-vs-the-father-c"
    );
    assert_eq!(
        slug("Tako v0.5.0 → v0.7.1-2: from \"nice router\""),
        "tako-v0-5-0-v0-7-1-2-from-nice-router"
    );
}
