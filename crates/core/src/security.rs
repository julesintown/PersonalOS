//! Local API perimeter (ADR 0017).
//!
//! The core binds to localhost, but "localhost" is not a trust boundary in a
//! browser world: any web page you have open can `fetch()` a localhost port.
//! Without protection, a malicious page could POST `/v1/capabilities/grant` to
//! give the agent read access and then exfiltrate object content — authority
//! granted *around* the broker. Defense in depth:
//!
//! 1. **Bearer token** minted into `<data_dir>/.token` (0600). Every `/v1`
//!    request except `/health` must present it. A cross-site page cannot read
//!    the token file, so direct calls to :8787 fail. The dev shell never sees
//!    the token either — the Vite proxy injects it server-side.
//! 2. **Origin allowlist.** If an `Origin` header is present it must be an
//!    allowed shell origin. This stops a proxied cross-site request (which
//!    would otherwise carry the injected token) and DNS-rebinding attempts.
//! 3. **Tight CORS** (in `main`) so browsers refuse cross-origin reads.

use crate::state::AppState;
use axum::extract::{Request, State};
use axum::http::{header, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

/// Origins the shell is served from. Extendable via `POS_ALLOWED_ORIGIN`
/// (comma-separated) for e.g. LAN phone testing.
pub fn allowed_origins() -> Vec<String> {
    let mut v = vec![
        "http://localhost:5173".to_string(),
        "http://127.0.0.1:5173".to_string(),
    ];
    if let Ok(extra) = std::env::var("POS_ALLOWED_ORIGIN") {
        for o in extra.split(',') {
            let o = o.trim();
            if !o.is_empty() {
                v.push(o.to_string());
            }
        }
    }
    v
}

/// Load the API token from `<data_dir>/.token`, creating it on first run.
pub fn load_or_create_token(data_dir: &str) -> std::io::Result<String> {
    let path = format!("{data_dir}/.token");
    if let Ok(existing) = std::fs::read_to_string(&path) {
        let t = existing.trim().to_string();
        if !t.is_empty() {
            return Ok(t);
        }
    }
    let mut buf = [0u8; 32];
    getrandom::getrandom(&mut buf)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;
    let token: String = buf.iter().map(|b| format!("{b:02x}")).collect();
    std::fs::write(&path, &token)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(token)
}

/// Middleware guarding every protected `/v1` route.
pub async fn local_guard(State(st): State<AppState>, req: Request, next: Next) -> Response {
    // 1. Origin allowlist (only enforced when the header is present, i.e. browsers).
    if let Some(origin) = req.headers().get(header::ORIGIN) {
        let ok = origin
            .to_str()
            .map(|o| st.allowed_origins.iter().any(|a| a == o))
            .unwrap_or(false);
        if !ok {
            return (StatusCode::FORBIDDEN, "origin not allowed").into_response();
        }
    }

    // 2. Bearer token.
    let expected = format!("Bearer {}", st.token);
    let provided = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if !constant_time_eq(provided.as_bytes(), expected.as_bytes()) {
        return (StatusCode::UNAUTHORIZED, "missing or invalid API token").into_response();
    }

    next.run(req).await
}

/// Length-independent comparison to avoid leaking the token via timing.
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}
