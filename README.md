# Blog

A blog engine written in Rust, powered by SurrealDB. This project runs [https://rust-dd.com](https://rust-dd.com).

## Stack

- [Topcoat](https://github.com/tokio-rs/topcoat) `0.12` (server-rendered pages, shards for live search and the admin preview, no WebAssembly)
- SurrealDB `3.x`
- TailwindCSS (prebuilt into `assets/tailwind.css`)

## Local Development

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) 1.99 or newer
- [Topcoat CLI](https://github.com/tokio-rs/topcoat): `cargo install topcoat-cli --locked`
- [SurrealDB](https://surrealdb.com/install)

Prepare the database (schema lives in `database/schema/`, managed by [surrealkit](https://github.com/surrealdb/surrealkit)):

```bash
./db.sh
cargo binstall surrealkit
surrealkit sync
```

Run the dev server, which rebuilds, bundles assets and reloads the browser on every change:

```bash
topcoat dev
```

The server listens on `HOST`/`PORT` (`127.0.0.1:3000` by default) and reads the `SURREAL_*` variables from `.env`. Point them at a local database before running it: the committed setup targets production.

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

Apply the schema before deploying the admin: `post.first_published_at` is an optional datetime used to preserve the original publication date when an article is unpublished and republished. With production connection credentials configured, review `surrealkit sync --dry-run --no-prune`, then run `surrealkit sync --no-prune --fail-fast`. Sync applies the changed definitions directly. Existing published articles retain their date.

Admin pages and APIs require a valid session, use `no-store`, and are excluded from indexing. Public post routes and APIs expose published posts only. Preview HTML runs in a sandboxed iframe with scripts disabled.

Run the shared and server checks:

```bash
cargo test --locked
node --test scripts/admin_navigation.test.cjs
```

Database tests start isolated local SurrealDB instances and require the `surreal` binary. They do not read or modify the production database.
