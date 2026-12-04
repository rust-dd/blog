# Blog

A blog engine written in Rust, powered by Topcoat and SQLite. This project runs [https://rust-dd.com](https://rust-dd.com).

## Stack

- [Topcoat](https://github.com/tokio-rs/topcoat) `0.12` (server-rendered pages, shards for live search and the admin preview, no WebAssembly)
- SQLite (bundled through `rusqlite`), stored on a Railway volume
- TailwindCSS (prebuilt into `assets/tailwind.css`)

## Local Development

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) 1.99 or newer
- [Topcoat CLI](https://github.com/tokio-rs/topcoat): `cargo install topcoat-cli --locked`

The database is a single SQLite file at `DATABASE_PATH` (`blog.db` by default). The server creates the schema from `src/data/schema.sql` on startup. While the file has no posts and `SURREAL_HOST` is set, the first start copies the authors and posts from the old SurrealDB.

Run the dev server, which rebuilds, bundles assets and reloads the browser on every change:

```bash
topcoat dev
```

The server listens on `HOST`/`PORT` (`127.0.0.1:3000` by default).

After changing classes, regenerate the stylesheet with the Tailwind v3 standalone CLI, which bundles `@tailwindcss/typography`:

```bash
tailwindcss -i tailwind.css -o assets/tailwind.css
```

## Build

```bash
topcoat asset bundle --release
```

This builds `target/release/blog` and writes its asset bundle to `target/release/assets`. Deploy both together with `public/`, which the server serves from its working directory. The `Dockerfile` does exactly that.

## Blog admin

Open `/admin` to write and manage posts. The editor supports Markdown with a live preview, selectable authors, topics, tags, hosted image URLs, draft saves, publication, and deletion. Save preserves a post's publication status; publishing is a separate action.

Generate your server credentials with hidden password input:

```bash
python3 scripts/configure_admin.py
```

Set the generated `ADMIN_PASSWORD_HASH` and `ADMIN_SESSION_SECRET` in Railway's service variables. Set `ADMIN_ORIGIN=https://rust-dd.com` (the default). Changing either credential revokes all existing sessions. Without valid credentials, admin access stays disabled.

To keep a retrievable copy of the password, save it as a normal, unsealed `ADMIN_PASSWORD` variable in the production `blog` service. You can reveal it later on Railway's Variables tab. Authentication uses `ADMIN_PASSWORD_HASH`; the plaintext copy is never read by the app or sent to the browser.

For local development, set `ADMIN_ORIGIN=http://127.0.0.1:3000` to match your dev server URL. HTTPS and secure cookies are required for all other hosts. Keep credentials out of git; local `*.env` files are ignored. `ADMIN_TRUST_PROXY=true` enables per-client throttling behind a trusted reverse proxy; enable it only when the app cannot be reached directly and the proxy appends the real client IP to `X-Forwarded-For`.

Admin pages and APIs require a valid session, use `no-store`, and are excluded from indexing. Public post routes and APIs expose published posts only. Preview HTML runs in a sandboxed iframe with scripts disabled.

Run the shared and server checks:

```bash
cargo test --locked
node --test scripts/admin_navigation.test.cjs
```

Database tests run against in-memory SQLite and never touch a real database.
