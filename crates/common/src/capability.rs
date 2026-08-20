//! Capability model (briefing §13) — the most important security subsystem.
//!
//! The question is never "does the agent have filesystem access?" but: *what
//! operation, on which resource, for how long, for which activity?* The model's
//! text output is not authority (§15); permissions live outside model context.

use crate::ids::{ActivityId, GrantId, ObjectId, Principal};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Action risk levels (§13). Default confirmation requirement grows with risk.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    /// Read local/remote information.
    Observe,
    /// Summaries, transforms, embeddings — no external side effect.
    Derive,
    /// Edit user-controlled local data.
    MutateLocal,
    /// Send mail/message/post externally.
    Communicate,
    /// Purchase, book, sign, submit legally meaningful action.
    Transact,
    /// Change permissions, identity, security config.
    Admin,
}

/// How long a grant lives (§13, "permission duration").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum Duration {
    /// One use, then the grant is spent.
    Once,
    /// Valid while the given activity is active.
    ForActivity,
    /// Valid until a wall-clock time.
    Until { at: DateTime<Utc> },
    /// Standing grant.
    Always,
}

/// Which objects a grant covers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum ResourceSelector {
    /// A specific, explicitly authorized object.
    Object { id: ObjectId },
    /// Every object attached to the grant's activity.
    ActivityObjects,
}

/// A single capability grant. Absence of a matching grant = denial.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilityGrant {
    pub id: GrantId,
    pub principal: Principal,
    pub activity: Option<ActivityId>,
    /// Dotted capability name, e.g. "objects.read", "calendar.read".
    pub capability: String,
    pub resource: ResourceSelector,
    pub risk: RiskLevel,
    pub duration: Duration,
    /// Remaining uses for `Duration::Once` grants; None = unlimited.
    pub uses_remaining: Option<u32>,
    pub delegable: bool,
    pub created_at: DateTime<Utc>,
}

/// A typed request the agent submits to the broker before any action runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilityRequest {
    pub principal: Principal,
    pub activity: Option<ActivityId>,
    pub capability: String,
    pub object: Option<ObjectId>,
    pub risk: RiskLevel,
}
