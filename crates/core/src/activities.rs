//! Activity endpoints (briefing §11). The shell shows a "Continue" list; it
//! never forces the user to create/name/assign (§2.7).

use crate::state::{ApiResult, AppState};
use axum::extract::{Path, State};
use axum::Json;
use pos_common::{Activity, ActivityId, ActivityStatus, ObjectId};
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct ContinueItem {
    pub activity: Activity,
    pub object_count: usize,
}

pub async fn continue_list(State(st): State<AppState>) -> ApiResult<Json<Vec<ContinueItem>>> {
    let items = st
        .activities
        .continue_list()?
        .into_iter()
        .map(|c| ContinueItem {
            activity: c.activity,
            object_count: c.object_count,
        })
        .collect();
    Ok(Json(items))
}

#[derive(Deserialize)]
pub struct StartActivity {
    pub title: String,
}

pub async fn start(
    State(st): State<AppState>,
    Json(req): Json<StartActivity>,
) -> ApiResult<Json<Activity>> {
    Ok(Json(st.activities.start(&req.title)?))
}

pub async fn get(
    State(st): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<Activity>> {
    Ok(Json(st.store.get_activity(&ActivityId(id))?))
}

#[derive(Deserialize)]
pub struct Attach {
    pub object_id: String,
    pub role: Option<String>,
}

pub async fn attach(
    State(st): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<Attach>,
) -> ApiResult<Json<Activity>> {
    let aid = ActivityId(id);
    st.activities
        .attach(&aid, &ObjectId(req.object_id), req.role.as_deref())?;
    Ok(Json(st.store.get_activity(&aid)?))
}

#[derive(Deserialize)]
pub struct SetStatus {
    pub status: ActivityStatus,
}

pub async fn set_status(
    State(st): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<SetStatus>,
) -> ApiResult<Json<Activity>> {
    Ok(Json(st.activities.set_status(&ActivityId(id), req.status)?))
}
