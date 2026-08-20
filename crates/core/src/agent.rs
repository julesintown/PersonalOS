//! Agent endpoint (briefing §15). The agent answers over an *explicit* set of
//! objects; each read is authorized by the broker. Denied objects come back in
//! the response so the UI can show what was and wasn't in scope.

use crate::state::{ApiResult, AppState};
use axum::extract::State;
use axum::Json;
use pos_agent_runtime::AgentAnswer;
use pos_common::{ActivityId, ObjectId};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct AskReq {
    pub activity: Option<String>,
    pub prompt: String,
    #[serde(default)]
    pub objects: Vec<String>,
}

pub async fn ask(
    State(st): State<AppState>,
    Json(req): Json<AskReq>,
) -> ApiResult<Json<AgentAnswer>> {
    let activity = req.activity.map(ActivityId);
    let objects: Vec<ObjectId> = req.objects.into_iter().map(ObjectId).collect();
    let answer = st.agent.ask(activity, &req.prompt, &objects).await?;
    Ok(Json(answer))
}
