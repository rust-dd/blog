use std::collections::HashMap;
use std::fmt;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use argon2::{Argon2, PasswordHash, PasswordVerifier};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use hmac::{Hmac, Mac};
use sha2::Sha256;
use topcoat::{
    context::Cx,
    router::{
        HeaderMap, StatusCode, Uri,
        header::{COOKIE, ORIGIN},
        request::{client_ip, headers},
    },
};

pub const SESSION_TTL: u64 = 30 * 24 * 60 * 60;
const ATTEMPT_WINDOW: Duration = Duration::from_secs(15 * 60);
static ATTEMPTS: LazyLock<Mutex<Attempts>> = LazyLock::new(|| Mutex::new(Attempts::default()));
static HASH_SLOTS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(2);

/// A failure whose message is safe to show the admin, with the status it answers with.
#[derive(Clone, Debug)]
pub struct AdminError {
    pub status: StatusCode,
    pub message: String,
}

impl fmt::Display for AdminError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for AdminError {}

pub fn error(status: u16, message: impl Into<String>) -> topcoat::Error {
    AdminError {
        status: StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
        message: message.into(),
    }
    .into()
}

/// The public side of `error`; anything unexpected is logged and shown as a generic failure.
pub fn public(error: &topcoat::Error) -> AdminError {
    match error.downcast_ref::<AdminError>() {
        Some(error) => error.clone(),
        None => {
            tracing::error!(%error, "Admin request failed");
            AdminError {
                status: StatusCode::INTERNAL_SERVER_ERROR,
                message: "The request failed. Try again shortly.".into(),
            }
        }
    }
}

pub struct Config {
    pub hash: String,
    pub secret: String,
    pub origin: String,
}

impl Config {
    pub fn new(hash: String, secret: String, origin: String) -> Option<Self> {
        let parsed = PasswordHash::new(&hash).ok()?;
        if parsed.algorithm.as_str() != "argon2id" || parsed.hash.is_none() || secret.len() < 32 {
            return None;
        }
        let origin = origin.trim_end_matches('/').to_string();
        let uri = origin.parse::<Uri>().ok()?;
        let loopback = matches!(uri.host(), Some("localhost" | "127.0.0.1" | "[::1]"));
        if uri.host().is_none()
            || origin.contains('@')
            || uri.query().is_some()
            || uri.path() != "/"
            || !(uri.scheme_str() == Some("https") || (loopback && uri.scheme_str() == Some("http")))
        {
            return None;
        }
        Some(Self { hash, secret, origin })
    }

    pub fn from_env() -> Option<Self> {
        Self::new(
            std::env::var("ADMIN_PASSWORD_HASH").ok()?,
            std::env::var("ADMIN_SESSION_SECRET").ok()?,
            std::env::var("ADMIN_ORIGIN").unwrap_or_else(|_| "https://rust-dd.com".into()),
        )
    }

    fn mac(&self, payload: &str) -> Hmac<Sha256> {
        let mut mac = Hmac::<Sha256>::new_from_slice(self.secret.as_bytes()).expect("HMAC accepts any key length");
        mac.update(self.hash.as_bytes());
        mac.update(b"\0");
        mac.update(payload.as_bytes());
        mac
    }

    pub fn sign(&self, now: u64, nonce: &str) -> String {
        let payload = format!("{now}.{nonce}");
        let signature = URL_SAFE_NO_PAD.encode(self.mac(&payload).finalize().into_bytes());
        format!("{payload}.{signature}")
    }

    pub fn verify(&self, token: &str, now: u64) -> bool {
        let Some((payload, signature)) = token.rsplit_once('.') else {
            return false;
        };
        let Some((issued, nonce)) = payload.split_once('.') else {
            return false;
        };
        let Ok(issued) = issued.parse::<u64>() else {
            return false;
        };
        if now < issued || now - issued >= SESSION_TTL || !(16..=64).contains(&nonce.len()) {
            return false;
        }
        let Ok(signature) = URL_SAFE_NO_PAD.decode(signature) else {
            return false;
        };
        self.mac(payload).verify_slice(&signature).is_ok()
    }

    pub fn cookie(&self, token: &str, max_age: u64) -> String {
        let secure = if self.origin.starts_with("https://") {
            "; Secure"
        } else {
            ""
        };
        format!("rd_admin={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age={max_age}{secure}")
    }
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

pub fn cookie_token(headers: &HeaderMap) -> Option<String> {
    let mut token = None;
    for value in headers.get_all(COOKIE) {
        for cookie in value.to_str().ok()?.split(';') {
            let Some((name, value)) = cookie.trim().split_once('=') else {
                continue;
            };
            if name == "rd_admin" {
                if token.is_some() {
                    return None;
                }
                token = Some(value.to_string());
            }
        }
    }
    token
}

pub fn allowed_origin(origin: Option<&str>, expected: &str) -> bool {
    origin == Some(expected)
}

pub fn authenticated(cx: &Cx) -> bool {
    require_admin(cx).is_ok()
}

pub fn require_admin(cx: &Cx) -> topcoat::Result<Config> {
    let config = Config::from_env().ok_or_else(|| error(503, "Admin sign-in is not configured."))?;
    if !cookie_token(headers(cx)).is_some_and(|token| config.verify(&token, now())) {
        return Err(error(401, "Your session has expired. Sign in again to continue."));
    }
    Ok(config)
}

pub fn require_origin(cx: &Cx, config: &Config) -> topcoat::Result<()> {
    let origin = headers(cx).get(ORIGIN).and_then(|value| value.to_str().ok());
    if !allowed_origin(origin, &config.origin) {
        return Err(error(403, "This request did not come from the admin panel."));
    }
    Ok(())
}

/// Requires a signed-in admin and, for state changes, a request from the admin's own origin.
pub fn require_mutation(cx: &Cx) -> topcoat::Result<Config> {
    let config = require_admin(cx)?;
    require_origin(cx, &config)?;
    Ok(config)
}

#[derive(Default)]
pub struct Attempts {
    entries: HashMap<String, (Instant, usize)>,
    global: Option<(Instant, usize)>,
}

impl Attempts {
    pub fn admit(&mut self, key: &str, now: Instant) -> bool {
        self.entries
            .retain(|_, (start, _)| now.duration_since(*start) < ATTEMPT_WINDOW);
        if self
            .global
            .is_none_or(|(start, _)| now.duration_since(start) >= ATTEMPT_WINDOW)
        {
            self.global = Some((now, 0));
        }
        let (_, global_count) = self.global.as_mut().unwrap();
        if *global_count >= 50 || (self.entries.len() >= 4096 && !self.entries.contains_key(key)) {
            return false;
        }
        let (_, count) = self.entries.entry(key.into()).or_insert((now, 0));
        if *count >= 5 {
            return false;
        }
        *count += 1;
        *global_count += 1;
        true
    }
}

/// Checks the password and returns the `Set-Cookie` value of a fresh session.
pub async fn login(cx: &Cx, password: String) -> topcoat::Result<String> {
    let config = Config::from_env().ok_or_else(|| error(503, "Admin sign-in is not configured."))?;
    require_origin(cx, &config)?;
    let ip = client_ip(cx).map_or_else(|| "unknown".into(), |ip| ip.to_string());
    if !ATTEMPTS.lock().unwrap().admit(&ip, Instant::now()) {
        return Err(error(429, "Too many sign-in attempts. Try again in 15 minutes."));
    }
    if password.is_empty() || password.len() > 4096 {
        return Err(error(401, "Incorrect password."));
    }
    let _slot = HASH_SLOTS
        .try_acquire()
        .map_err(|_| error(429, "Sign-in is busy. Try again shortly."))?;
    let hash = config.hash.clone();
    let valid = tokio::task::spawn_blocking(move || {
        PasswordHash::new(&hash)
            .ok()
            .is_some_and(|hash| Argon2::default().verify_password(password.as_bytes(), &hash).is_ok())
    })
    .await
    .map_err(|_| error(500, "Sign-in failed. Try again."))?;
    if !valid {
        return Err(error(401, "Incorrect password."));
    }
    ATTEMPTS.lock().unwrap().entries.remove(&ip);
    let mut nonce = [0u8; 24];
    getrandom::fill(&mut nonce).map_err(|_| error(500, "Sign-in failed. Try again."))?;
    let token = config.sign(now(), &URL_SAFE_NO_PAD.encode(nonce));
    Ok(config.cookie(&token, SESSION_TTL))
}

/// Returns the `Set-Cookie` value that ends the session, even an already expired one.
pub fn logout(cx: &Cx) -> topcoat::Result<String> {
    let config = Config::from_env().ok_or_else(|| error(503, "Admin sign-in is not configured."))?;
    require_origin(cx, &config)?;
    Ok(config.cookie("", 0))
}

#[cfg(test)]
#[path = "auth_tests.rs"]
mod tests;
