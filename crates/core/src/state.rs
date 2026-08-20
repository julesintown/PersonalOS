//! Shared daemon state + HTTP error mapping.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use pos_activity_service::ActivityService;
use pos_agent_runtime::Agent;
use pos_capability_broker::Broker;
use pos_common::CoreError;
use pos_model_provider::ModelProvider;
use pos_object_store::Store;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub store: Arc<Store>,
    pub broker: Arc<Broker>,
    pub activities: Arc<ActivityService>,
    pub agent: Arc<Agent>,
    pub model_name: String,
    /// Bearer token required on protected routes (see `security`).
    pub token: String,
    /// Origins permitted to call the API from a browser.
    pub allowed_origins: Arc<Vec<String>>,
}

impl AppState {
    pub fn new(
        store: Arc<Store>,
        model: Arc<dyn ModelProvider>,
        token: String,
        allowed_origins: Vec<String>,
    ) -> Self {
        let broker = Arc::new(Broker::new(store.clone()));
        let activities = Arc::new(ActivityService::new(store.clone()));
        let model_name = model.name().to_string();
        let agent = Arc::new(Agent::new(store.clone(), broker.clone(), model));
        Self {
            store,
            broker,
            activities,
            agent,
            model_name,
            token,
            allowed_origins: Arc::new(allowed_origins),
        }
    }
}

/// Wrapper so `CoreError` maps to a sensible HTTP status + JSON body.
pub struct ApiError(pub CoreError);

impl From<CoreError> for ApiError {
    fn from(e: CoreError) -> Self {
        ApiError(e)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match &self.0 {
            CoreError::NotFound(_) => StatusCode::NOT_FOUND,
            CoreError::Denied(_) => StatusCode::FORBIDDEN,
            CoreError::Invalid(_) => StatusCode::BAD_REQUEST,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        };
        let body = Json(serde_json::json!({
            "error": self.0.to_string(),
            "kind": format!("{:?}", self.0).split('(').next().unwrap_or("Error"),
        }));
        (status, body).into_response()
    }
}

pub type ApiResult<T> = std::result::Result<T, ApiError>;
