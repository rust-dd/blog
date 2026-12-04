use std::env;

use blog::{
    app,
    data::{db, import},
};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_file(true)
        .with_line_number(true)
        .with_max_level(tracing::Level::INFO)
        .init();

    if dotenvy::dotenv().is_err() {
        tracing::warn!("There is no corresponding .env file");
    }

    let path = env::var("DATABASE_PATH").unwrap_or_else(|_| "blog.db".into());
    let db = db::Db::open(&path).expect("failed to open the database");
    if let Err(error) = import::import_from_surreal(&db).await {
        tracing::error!("importing from SurrealDB failed: {error}");
    }
    let router = app::router(db).expect("failed to build the router");

    // `IP` is the variable the Railway service already sets; `HOST` is Topcoat's.
    let host = env::var("HOST")
        .or_else(|_| env::var("IP"))
        .unwrap_or_else(|_| "127.0.0.1".into());
    let port = env::var("PORT")
        .ok()
        .and_then(|port| port.parse::<u16>().ok())
        .unwrap_or(3000);
    let listener = TcpListener::bind((host.as_str(), port))
        .await
        .expect("failed to bind the listener");
    tracing::info!("listening on http://{host}:{port}");
    topcoat::serve(listener, router).await.expect("server failed");
}
