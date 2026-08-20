//! Activities — durable context around a unit of user intent (briefing §11).
//!
//! Design rule (§2.7, Rule 13): an Activity is an *internal* primitive. The
//! user must never be forced to create/name/assign/switch. Prefer inference;
//! expose only a friendly "Continue" affordance.

use crate::ids::{ActivityId, ObjectId};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActivityStatus {
    Active,
    Dormant,
    Closed,
}

/// A member object's role inside an activity (free-form, workflow-specific).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivityObject {
    pub object_id: ObjectId,
    pub role: Option<String>,
}

/// Durable context. `ui_state` holds *semantic* focus (§12), never a raw React
/// component tree (Appendix D invariant #4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Activity {
    pub id: ActivityId,
    /// May be inferred and later edited by the user.
    pub title: String,
    pub status: ActivityStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub objects: Vec<ActivityObject>,
    #[serde(default)]
    pub ui_state: serde_json::Value,
}
