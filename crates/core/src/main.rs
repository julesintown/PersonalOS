//! `personalos-core` — the independent Rust daemon (briefing §7, §8).
//!
//! Critical rule: the core is independently executable and owns all canonical
//! state. The shell talks to it over a localhost HTTP/JSON boundary and holds
//! no canonical data, so the shell can be rebuilt without migrating user data
//! (§33 Test D). No custom RPC, no root required.

mod activities;
mod agent;
mod capabilities;
mod events;
mod objects;
mod security;
mod state;

use axum::http::{header, HeaderValue, Method};
use axum::routing::{get, post};
use axum::Router;
use pos_model_provider::{GeminiProvider, ModelProvider, MockProvider};
use pos_object_store::Store;
use state::AppState;
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load .env for local dev (secrets stay out of source — Rule 4). The keyring
    // is preferred for real use (§18); .env is gitignored.
    let _ = dotenvy::dotenv();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,pos_core=debug".into()),
        )
        .init();

    let data_dir = std::env::var("POS_DATA_DIR").unwrap_or_else(|_| "./data".into());
    let addr = std::env::var("POS_ADDR").unwrap_or_else(|_| "127.0.0.1:8787".into());

    let store = Arc::new(Store::open(&data_dir)?);
    let model = select_model_provider();

    // Local API perimeter (ADR 0017): mint/load the bearer token and pin the
    // origins the shell may call from.
    let token = security::load_or_create_token(&data_dir)?;
    let allowed_origins = security::allowed_origins();
    tracing::info!(
        provider = model.name(),
        data_dir,
        origins = ?allowed_origins,
        "starting personalos-core (API token at {data_dir}/.token)"
    );

    let state = AppState::new(store, model, token, allowed_origins);
    let app = router(state);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("listening on http://{addr}");
    axum::serve(listener, app).await?;
    Ok(())
}

/// The ModelProvider is replaceable (§2.5). Default is the offline mock so the
/// whole pipeline runs with no key. Set `POS_MODEL_PROVIDER` + credentials to
/// plug in a real remote provider (adapter added when the provider is chosen).
fn select_model_provider() -> Arc<dyn ModelProvider> {
    match std::env::var("POS_MODEL_PROVIDER").as_deref() {
        Ok("gemini") => match std::env::var("POS_MODEL_API_KEY") {
            Ok(key) if !key.is_empty() => Arc::new(GeminiProvider::new(
                key,
                std::env::var("POS_MODEL_NAME").ok(),
                std::env::var("POS_MODEL_BASE_URL").ok(),
            )),
            _ => {
                tracing::warn!("POS_MODEL_PROVIDER=gemini but POS_MODEL_API_KEY unset — using mock");
                Arc::new(MockProvider)
            }
        },
        Ok("mock") | Err(_) => Arc::new(MockProvider),
        Ok(other) => {
            tracing::warn!(
                provider = other,
                "no adapter compiled for this provider yet — falling back to mock. \
                 Add it in crates/model-provider and wire it here."
            );
            Arc::new(MockProvider)
        }
    }
}

fn router(state: AppState) -> Router {
    // Tight CORS: only the shell's own origins, only the headers/methods it uses.
    let origins: Vec<HeaderValue> = state
        .allowed_origins
        .iter()
        .filter_map(|o| o.parse().ok())
        .collect();
    let cors = CorsLayer::new()
        .allow_origin(origins)
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE]);

    // All routes below require the API token + an allowed Origin. `route_layer`
    // applies only to routes added before it, so `/health` (added after) stays
    // open for readiness checks.
    let v1 = Router::new()
        // Objects
        .route("/objects", get(objects::list))
        .route("/objects/import-local", post(objects::import_local))
        .route("/objects/import-upload", post(objects::import_upload))
        .route("/objects/open-remote", post(objects::open_remote))
        .route("/objects/:id", get(objects::get))
        .route("/objects/:id/keep", post(objects::keep))
        .route("/objects/:id/content", get(objects::content))
        // Activities
        .route("/activities", get(activities::continue_list).post(activities::start))
        .route("/activities/:id", get(activities::get))
        .route("/activities/:id/attach", post(activities::attach))
        .route("/activities/:id/status", post(activities::set_status))
        // Capabilities
        .route("/capabilities", get(capabilities::list))
        .route("/capabilities/grant", post(capabilities::grant))
        .route("/capabilities/:id/revoke", post(capabilities::revoke))
        // Agent
        .route("/agent/ask", post(agent::ask))
        // Events + experiment export
        .route("/events", get(events::list))
        .route("/experiment/export", get(events::export))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            security::local_guard,
        ))
        // Unauthenticated readiness probe (no state mutation, no data).
        .route("/health", get(|| async { axum::Json(serde_json::json!({"status":"ok"})) }))
        .with_state(state);

    Router::new()
        .nest("/v1", v1)
        .layer(cors)
        .layer(TraceLayer::new_for_http())
}
