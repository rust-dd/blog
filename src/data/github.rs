use std::{
    collections::BTreeMap,
    env,
    time::{Duration, Instant},
};

use reqwest::header::{ACCEPT, AUTHORIZATION, HeaderMap, HeaderValue, USER_AGENT};
use serde::Deserialize;
use tokio::sync::RwLock;

use crate::repos::PROJECTS;

const CACHE_TTL: Duration = Duration::from_secs(60 * 60);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(4);

static CACHE: RwLock<Option<(Instant, BTreeMap<String, u32>)>> = RwLock::const_new(None);

#[derive(Deserialize)]
struct GithubRepo {
    stargazers_count: u32,
}

/// Star counts keyed by `owner/repo`, cached for an hour. Repos GitHub didn't answer for are missing.
pub async fn repo_stars() -> BTreeMap<String, u32> {
    let now = Instant::now();
    if let Some((fetched_at, stars)) = CACHE.read().await.as_ref()
        && now.duration_since(*fetched_at) < CACHE_TTL
    {
        return stars.clone();
    }
    let stars = fetch().await;
    *CACHE.write().await = Some((now, stars.clone()));
    stars
}

async fn fetch() -> BTreeMap<String, u32> {
    let mut headers = HeaderMap::new();
    headers.insert(ACCEPT, HeaderValue::from_static("application/vnd.github+json"));
    headers.insert(USER_AGENT, HeaderValue::from_static("rust-dd-blog"));
    headers.insert("X-GitHub-Api-Version", HeaderValue::from_static("2022-11-28"));
    if let Some(value) = env::var("GITHUB_TOKEN")
        .ok()
        .and_then(|token| HeaderValue::from_str(&format!("Bearer {token}")).ok())
    {
        headers.insert(AUTHORIZATION, value);
    }
    let Ok(client) = reqwest::Client::builder()
        .default_headers(headers)
        .timeout(REQUEST_TIMEOUT)
        .build()
    else {
        return BTreeMap::new();
    };

    // Concurrent, so a cold cache costs a render one GitHub round trip, not one per repo.
    let mut requests = tokio::task::JoinSet::new();
    for project in PROJECTS {
        let request = client.get(format!("https://api.github.com/repos/{}", project.github_repo));
        requests.spawn(async move {
            let response = request
                .send()
                .await
                .ok()
                .filter(|response| response.status().is_success())?;
            let payload = response.json::<GithubRepo>().await.ok()?;
            Some((project.github_repo, payload.stargazers_count))
        });
    }

    let mut stars = BTreeMap::new();
    while let Some(result) = requests.join_next().await {
        if let Ok(Some((repo, count))) = result {
            stars.insert(repo.to_owned(), count);
        }
    }
    stars
}
