CREATE TABLE IF NOT EXISTS author (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    email TEXT NOT NULL DEFAULT '',
    bio TEXT,
    linkedin TEXT,
    twitter TEXT,
    github TEXT
);

CREATE TABLE IF NOT EXISTS post (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    summary TEXT NOT NULL,
    body TEXT NOT NULL,
    slug TEXT,
    tags TEXT NOT NULL DEFAULT '[]',
    topic TEXT,
    author_id TEXT NOT NULL REFERENCES author (id),
    read_time INTEGER NOT NULL DEFAULT 1,
    total_views INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    first_published_at TEXT,
    updated_at TEXT NOT NULL,
    content_updated_at TEXT,
    is_published INTEGER NOT NULL DEFAULT 0,
    header_image TEXT,
    show_cta INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX IF NOT EXISTS post_slug ON post (slug);
CREATE INDEX IF NOT EXISTS post_published ON post (is_published, created_at);
