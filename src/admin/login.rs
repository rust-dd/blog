use serde::Deserialize;
use topcoat::{
    Result,
    context::{Cx, try_context},
    router::{
        Body, HeaderName, Method,
        content::Form,
        error::{SeeOther, rewrite, see_other},
        header::SET_COOKIE,
        route,
    },
    view::{View, component, view},
};

use super::auth::{self, AdminError, Config};

/// A rejected sign-in, carried into the re-rendered form.
struct LoginFailed(AdminError);

type SignedIn = ([(HeaderName, String); 1], SeeOther);

#[derive(Deserialize)]
struct Credentials {
    #[serde(default)]
    password: String,
}

#[component]
pub async fn form(cx: &Cx) -> Result<impl View> {
    let configured = Config::from_env().is_some();
    let failed = try_context::<LoginFailed>(cx).map(|failed| &failed.0);

    Ok(view! {
        if let Some(failed) = failed {
            (failed.status)
        }
        <main class="admin-login">
            <div class="admin-eyebrow">"RUST-DD / ADMIN"</div>
            <h1>"A place to write."</h1>
            <p class="admin-muted">"Sign in to turn your ideas into the next post."</p>
            if !configured {
                <p class="admin-error" role="alert">
                    "Admin sign-in is not set up yet. Configure access on the server to start writing."
                </p>
            }
            <form method="post" action="/admin/login">
                <label for="admin-password">"Password"</label>
                <input
                    id="admin-password"
                    name="password"
                    type="password"
                    autocomplete="current-password"
                    required=""
                    disabled=(!configured)
                >
                if let Some(failed) = failed {
                    <p class="admin-error" role="alert">(&failed.message)</p>
                }
                <button type="submit" class="button-primary" disabled=(!configured)>
                    "Sign in →"
                </button>
            </form>
            <p class="admin-login-note admin-muted">
                "Your drafts stay private until you publish them."
            </p>
        </main>
    })
}

#[route(POST "/admin/login")]
async fn sign_in(cx: &Cx, Form(credentials): Form<Credentials>) -> Result<SignedIn> {
    match auth::login(cx, credentials.password).await {
        Ok(cookie) => Ok(([(SET_COOKIE, cookie)], see_other("/admin"))),
        // Rewrite the POST so the form re-renders with the reason and its status code.
        Err(error) => Err(rewrite("/admin", Body::empty())
            .method(Method::GET)
            .with(LoginFailed(auth::public(&error)))
            .into()),
    }
}

#[route(POST "/admin/logout")]
async fn sign_out(cx: &Cx) -> Result<SignedIn> {
    Ok(([(SET_COOKIE, auth::logout(cx)?)], see_other("/admin")))
}
