//! Event / audit model (briefing §30). Every important state change is
//! inspectable: who acted, what capability, which activity authorized it, what
//! changed, whether the user confirmed. Agent actions must be especially
//! visible.

use crate::ids::{ActivityId, ObjectId, Principal};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    pub id: i64,
    /// e.g. "object.import", "object.pin", "capability.grant",
    /// "capability.deny", "agent.tool_call".
    pub event_type: String,
    pub principal: Option<Principal>,
    pub activity: Option<ActivityId>,
    pub object: Option<ObjectId>,
    /// Whether an explicit user confirmation occurred for this action.
    pub user_confirmed: bool,
    pub payload: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

/// A new event to append (id + timestamp assigned by the store).
#[derive(Debug, Clone, Default)]
pub struct NewEvent {
    pub event_type: String,
    pub principal: Option<Principal>,
    pub activity: Option<ActivityId>,
    pub object: Option<ObjectId>,
    pub user_confirmed: bool,
    pub payload: serde_json::Value,
}

impl NewEvent {
    pub fn new(event_type: impl Into<String>) -> Self {
        Self {
            event_type: event_type.into(),
            payload: serde_json::Value::Null,
            ..Default::default()
        }
    }
    pub fn principal(mut self, p: Principal) -> Self {
        self.principal = Some(p);
        self
    }
    pub fn activity(mut self, a: ActivityId) -> Self {
        self.activity = Some(a);
        self
    }
    pub fn object(mut self, o: ObjectId) -> Self {
        self.object = Some(o);
        self
    }
    pub fn confirmed(mut self, yes: bool) -> Self {
        self.user_confirmed = yes;
        self
    }
    pub fn payload(mut self, v: serde_json::Value) -> Self {
        self.payload = v;
        self
    }
}
