//! Event / audit endpoint (briefing §30) and the machine-readable experiment
//! export (§32 req. 20, §47 `just export-experiment`).

use crate::state::{ApiResult, AppState};
use axum::extract::{Query, State};
use axum::Json;
use pos_common::Event;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
pub struct EventParams {
    #[serde(default = "lim")]
    pub limit: u32,
}
fn lim() -> u32 {
    200
}

pub async fn list(
    State(st): State<AppState>,
    Query(p): Query<EventParams>,
) -> ApiResult<Json<Vec<Event>>> {
    Ok(Json(st.store.list_events(p.limit)?))
}

/// Portable experiment report. In M0 this is derived from the audit log: it is
/// the PersonalOS-side of the control comparison (§33 Test E). Deliberately
/// instrument-first — the metrics that matter to the thesis, not vanity counts.
pub async fn export(State(st): State<AppState>) -> ApiResult<Json<serde_json::Value>> {
    let events = st.store.list_events(100_000)?;
    let mut by_type: BTreeMap<String, u64> = BTreeMap::new();
    let mut denials = 0u64;
    let mut agent_answers = 0u64;
    let mut objects_kept = 0u64;
    for e in &events {
        *by_type.entry(e.event_type.clone()).or_default() += 1;
        match e.event_type.as_str() {
            "capability.deny" => denials += 1,
            "agent.answer" => agent_answers += 1,
            "object.pin" => objects_kept += 1,
            _ => {}
        }
    }
    let report = serde_json::json!({
        "schema": "personalos.experiment.v0",
        "generated_at": chrono::Utc::now().to_rfc3339(),
        "model_provider": st.model_name,
        "totals": {
            "objects": st.store.list_objects(100_000)?.len(),
            "activities": st.store.list_activities()?.len(),
            "events": events.len(),
        },
        "friction_proxies": {
            // These map to the baseline metrics in briefing §31A / Appendix E2.
            "agent_answers": agent_answers,
            "capability_denials": denials,
            "objects_kept": objects_kept,
        },
        "event_counts_by_type": by_type,
        "note": "M0 proxies derived from the audit log. Real control comparison \
                 requires the baseline log (docs/research/baseline-log.csv)."
    });
    Ok(Json(report))
}
