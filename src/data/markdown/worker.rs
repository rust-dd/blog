use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{LazyLock, Mutex, mpsc},
    thread,
};

use tokio::sync::oneshot;
use topcoat::{Error, Result};

use super::{RenderedMarkdown, render};

/// Rendered HTML kept in memory; every post plus the RSS feed fits several times over.
const CACHE_BYTES: usize = 24 * 1024 * 1024;

type Job = (String, oneshot::Sender<Result<RenderedMarkdown>>);

/// KaTeX keeps a JS engine per thread, so rendering on one thread keeps a single engine alive.
static WORKER: LazyLock<mpsc::Sender<Job>> = LazyLock::new(|| {
    let (sender, jobs) = mpsc::channel::<Job>();
    thread::Builder::new()
        .name("markdown".into())
        .spawn(move || {
            for (markdown, reply) in jobs {
                let rendered = catch_unwind(AssertUnwindSafe(|| render(markdown)))
                    .unwrap_or_else(|_| Err(Error::msg("rendering the Markdown panicked")));
                let _ = reply.send(rendered);
            }
        })
        .expect("failed to start the markdown thread");
    sender
});

#[derive(Default)]
struct Cache {
    entries: HashMap<u64, RenderedMarkdown>,
    bytes: usize,
}

static CACHE: LazyLock<Mutex<Cache>> = LazyLock::new(Mutex::default);

pub async fn render_markdown(markdown: String) -> Result<RenderedMarkdown> {
    let mut hasher = DefaultHasher::new();
    markdown.hash(&mut hasher);
    let key = hasher.finish();
    if let Some(hit) = CACHE.lock().unwrap().entries.get(&key) {
        return Ok(hit.clone());
    }

    let (reply, rendered) = oneshot::channel();
    WORKER
        .send((markdown, reply))
        .map_err(|_| Error::msg("the markdown thread stopped"))?;
    let rendered = rendered
        .await
        .map_err(|_| Error::msg("the markdown thread stopped"))??;

    let mut cache = CACHE.lock().unwrap();
    if cache.bytes + rendered.html.len() > CACHE_BYTES {
        *cache = Cache::default();
    }
    cache.bytes += rendered.html.len();
    cache.entries.insert(key, rendered.clone());
    Ok(rendered)
}

pub async fn process_markdown(markdown: String) -> Result<String> {
    Ok(render_markdown(markdown).await?.html)
}
