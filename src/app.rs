use topcoat::{
    Result,
    asset::{AssetBundle, RouterBuilderAssetExt, asset},
    context::{BaseUrl, Cx},
    cookie::CookieLayer,
    router::{
        Body, LayerFn, LayerFuture, Method, Next, Router, RouterBuilderDirectoryExt, RouterBuilderDiscoverExt, Slot,
        TrustedProxies,
        error::{NotFoundError, redirect_permanent},
        header::HOST,
        layout,
        request::{headers, method, uri},
        response::IntoResponse,
    },
    runtime::RuntimeLayer,
    view::{View, ViewExt, view},
};

use crate::{
    seo,
    site::{self, not_found},
};

const FONTS: &str = "https://fonts.googleapis.com/css2?family=Fira+Sans:ital,wght@0,400;0,500;0,600;0,700;1,400&family=Source+Code+Pro:wght@400;500;600&family=Source+Serif+4:ital,opsz,wght@0,8..60,400..700;1,8..60,400..700&display=swap";

pub fn router(db: crate::data::db::Db) -> Result<Router> {
    let mut builder = Router::builder()
        .discover()
        .assets(AssetBundle::load()?)
        .public_dir("./public")
        .with(BaseUrl::new(seo::SITE_URL)?)
        .with(db)
        .layer(LayerFn::new(None::<&str>, edge))
        .layer(CookieLayer::new())
        .layer(RuntimeLayer::new());
    // Railway's proxy appends the client address as the last X-Forwarded-For entry.
    if std::env::var("ADMIN_TRUST_PROXY").as_deref() == Ok("true") {
        builder = builder.trusted_proxies(TrustedProxies::new().nearest(1));
    }
    Ok(builder.build())
}

#[layout("/", with(seo::site_defaults()))]
pub async fn document(cx: &Cx, slot: Slot<'_>) -> Result<impl View> {
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                topcoat::metadata::tags()
                seo::head_tags()
                <meta property="og:locale" content="en_US">
                <link rel="icon" href="/favicon.ico">
                <link
                    rel="alternate"
                    type="application/rss+xml"
                    title="Rust-DD RSS Feed"
                    href=(seo::absolute_url("/rss.xml"))
                >
                <link rel="preconnect" href="https://fonts.googleapis.com">
                <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin="">
                <link rel="stylesheet" href=(FONTS)>
                <link rel="stylesheet" href=(asset!("assets/tailwind.css"))>
                <link rel="stylesheet" href="/katex.min.css">
                <script src=(asset!("assets/site.js")) defer=""></script>
                topcoat::runtime::script()
                topcoat::dev::script()
            </head>
            <body><div class="min-h-screen bg-bg text-fg font-sans">(slot)</div></body>
        </html>
    })
}

/// Wraps every request, misses included: canonicalizes the host and renders the branded 404.
fn edge<'a>(cx: &'a Cx, body: Body, next: Next<'a>) -> LayerFuture<'a> {
    Box::pin(async move {
        if let Some(host) = headers(cx).get(HOST).and_then(|host| host.to_str().ok())
            && let Some(bare) = host.strip_prefix("www.")
        {
            let path = uri(cx).path_and_query().map_or("/", |path| path.as_str());
            return Err(redirect_permanent(format!("https://{bare}{path}")).into());
        }
        let result = next.run(cx, body).await;
        let page_request = matches!(*method(cx), Method::GET | Method::HEAD);
        match result {
            Err(error) if page_request && error.is::<NotFoundError>() => {
                let cx = &cx.with_many((seo::site_defaults(), not_found::metadata()));
                let page = view! {
                    document(
                        slot: Slot::new(
                            view! {
                                site::site(slot: Slot::new(view! { not_found::content() }))
                            },
                        )
                    )
                };
                page.single().await?.into_response(cx)
            }
            other => other,
        }
    })
}
