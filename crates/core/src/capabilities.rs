//! Capability endpoints (briefing §13). Grants are created here — this is the
//! trusted side of the "Permission UI" (once / for-activity / until / always).
//! The agent never creates its own grants.

use crate::state::{ApiResult, AppState};
use axum::extract::{Path, State};
use axum::Json;
use chrono::Utc;
use pos_common::{
    ActivityId, CapabilityGrant, Duration, GrantId, NewEvent, Principal, ResourceSelector,
    RiskLevel,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct GrantReq {
    pub principal: String,
    pub activity: Option<String>,
    pub capability: String,
    pub resource: ResourceSelector,
    #[serde(default = "observe")]
    pub risk: RiskLevel,
    pub duration: Duration,
}
fn observe() -> RiskLevel {
    RiskLevel::Observe
}

/// User grants a capability. Duration::Once starts with a single use.
pub async fn grant(
    State(st): State<AppState>,
    Json(req): Json<GrantReq>,
) -> ApiResult<Json<CapabilityGrant>> {
    let uses_remaining = matches!(req.duration, Duration::Once).then_some(1);
    let g = CapabilityGrant {
        id: GrantId::new(),
        principal: Principal(req.principal),
        activity: req.activity.map(ActivityId),
        capability: req.capability,
        resource: req.resource,
        risk: req.risk,
        duration: req.duration,
        uses_remaining,
        delegable: false,
        created_at: Utc::now(),
    };
    st.store.insert_grant(&g)?;
    st.store.append_event(
        NewEvent::new("capability.grant")
            .principal(Principal::user())
            .confirmed(true)
            .payload(serde_json::json!({
                "grant": g.id, "principal": g.principal, "capability": g.capability,
                "duration": g.duration, "risk": g.risk,
            })),
    )?;
    Ok(Json(g))
}

pub async fn list(State(st): State<AppState>) -> ApiResult<Json<Vec<CapabilityGrant>>> {
    Ok(Json(st.store.all_grants()?))
}

pub async fn revoke(
    State(st): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<serde_json::Value>> {
    let gid = GrantId(id);
    st.store.revoke_grant(&gid)?;
    st.store.append_event(
        NewEvent::new("capability.revoke")
            .principal(Principal::user())
            .confirmed(true)
            .payload(serde_json::json!({ "grant": gid })),
    )?;
    Ok(Json(serde_json::json!({ "revoked": gid })))
}
