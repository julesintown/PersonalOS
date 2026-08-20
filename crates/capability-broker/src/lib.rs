//! `pos-capability-broker` — the trusted gate (briefing §13, §15).
//!
//! Every agent/app action is checked here *before* it runs. The model's text
//! output is never authority (§15, Rule 3): a request is matched against stored
//! grants along principal / capability / resource / activity / risk / validity.
//! Absence of a matching grant is denial. Denials are enforced here, not by
//! prompt instruction — and they are unit-tested (Rule 8).

use chrono::Utc;
use pos_common::{
    ActivityId, ActivityStatus, CapabilityGrant, CapabilityRequest, CoreError, Duration,
    NewEvent, ResourceSelector, Result,
};
use pos_object_store::Store;
use std::sync::Arc;

pub struct Broker {
    store: Arc<Store>,
}

/// The broker's verdict. `Allow` carries the grant that authorized the action.
#[derive(Debug, Clone)]
pub enum Decision {
    Allow { grant: CapabilityGrant },
    Deny { reason: String },
}

impl Broker {
    pub fn new(store: Arc<Store>) -> Self {
        Self { store }
    }

    /// Evaluate a request. Read-only; does not consume `Once` uses.
    pub fn evaluate(&self, req: &CapabilityRequest) -> Result<Decision> {
        let grants = self.store.grants_for(&req.principal)?;
        for g in grants {
            if self.matches(&g, req)? {
                return Ok(Decision::Allow { grant: g });
            }
        }
        Ok(Decision::Deny {
            reason: format!(
                "no grant for principal '{}' capability '{}' on {}",
                req.principal,
                req.capability,
                req.object
                    .as_ref()
                    .map(|o| o.to_string())
                    .unwrap_or_else(|| "<none>".into())
            ),
        })
    }

    /// Authorize an action: evaluate, write an audit event either way, and
    /// consume a `Once` use on allow. Returns the authorizing grant or a
    /// `Denied` error. This is the method callers (agent runtime) must use.
    pub fn authorize(&self, req: &CapabilityRequest) -> Result<CapabilityGrant> {
        match self.evaluate(req)? {
            Decision::Allow { grant } => {
                if matches!(grant.duration, Duration::Once) {
                    self.store.consume_use(&grant.id)?;
                }
                self.store.append_event(
                    NewEvent::new("capability.allow")
                        .principal(req.principal.clone())
                        .payload(serde_json::json!({
                            "capability": req.capability,
                            "object": req.object,
                            "grant": grant.id,
                            "risk": req.risk,
                        })),
                )?;
                Ok(grant)
            }
            Decision::Deny { reason } => {
                self.store.append_event(
                    NewEvent::new("capability.deny")
                        .principal(req.principal.clone())
                        .payload(serde_json::json!({
                            "capability": req.capability,
                            "object": req.object,
                            "reason": reason,
                        })),
                )?;
                Err(CoreError::Denied(reason))
            }
        }
    }

    fn matches(&self, g: &CapabilityGrant, req: &CapabilityRequest) -> Result<bool> {
        // Capability name must match exactly (no wildcard in M0).
        if g.capability != req.capability {
            return Ok(false);
        }
        // Grant must authorize at least the requested risk level.
        if g.risk < req.risk {
            return Ok(false);
        }
        // Resource scope.
        if !self.resource_matches(g, req)? {
            return Ok(false);
        }
        // Temporal / usage validity.
        if !self.valid_now(g, req.activity.as_ref())? {
            return Ok(false);
        }
        Ok(true)
    }

    fn resource_matches(&self, g: &CapabilityGrant, req: &CapabilityRequest) -> Result<bool> {
        match &g.resource {
            ResourceSelector::Object { id } => Ok(req.object.as_ref() == Some(id)),
            ResourceSelector::ActivityObjects => {
                let (Some(gact), Some(obj)) = (&g.activity, &req.object) else {
                    return Ok(false);
                };
                // The requested object must actually belong to the grant's activity.
                let activity = self.store.get_activity(gact)?;
                Ok(activity.objects.iter().any(|m| &m.object_id == obj))
            }
        }
    }

    fn valid_now(&self, g: &CapabilityGrant, req_activity: Option<&ActivityId>) -> Result<bool> {
        match &g.duration {
            Duration::Always => Ok(true),
            Duration::Once => Ok(g.uses_remaining.map(|n| n > 0).unwrap_or(true)),
            Duration::Until { at } => Ok(Utc::now() < *at),
            Duration::ForActivity => {
                let Some(gact) = &g.activity else {
                    return Ok(false);
                };
                // Request must be made in the same activity, and it must be active.
                if req_activity != Some(gact) {
                    return Ok(false);
                }
                let activity = self.store.get_activity(gact)?;
                Ok(activity.status == ActivityStatus::Active)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pos_common::{
        Activity, ActivityObject, ActivityStatus, Content, ControlState, GrantId, Object, Origin,
        Persistence, Principal, ResourceSelector, RiskLevel,
    };

    fn store() -> Arc<Store> {
        Arc::new(Store::in_memory().unwrap())
    }

    fn make_object() -> Object {
        let now = Utc::now();
        Object {
            id: pos_common::ObjectId::new(),
            object_type: "document".into(),
            schema_version: 1,
            created_at: now,
            updated_at: now,
            origin: Origin::Native,
            control: ControlState::UserControlled,
            persistence: Persistence::Pinned,
            current_version: None,
            content: Content {
                media_type: "text/plain".into(),
                blob_ref: None,
                size_bytes: None,
            },
            provenance: vec![],
            tags: vec![],
        }
    }

    fn read_req(principal: Principal, activity: Option<ActivityId>, obj: &Object) -> CapabilityRequest {
        CapabilityRequest {
            principal,
            activity,
            capability: "objects.read".into(),
            object: Some(obj.id.clone()),
            risk: RiskLevel::Observe,
        }
    }

    #[test]
    fn denies_when_no_grant_exists() {
        let s = store();
        let obj = make_object();
        s.insert_object(&obj).unwrap();
        let broker = Broker::new(s.clone());

        let req = read_req(Principal::agent("default"), None, &obj);
        assert!(matches!(broker.evaluate(&req).unwrap(), Decision::Deny { .. }));
        assert!(broker.authorize(&req).is_err());
    }

    #[test]
    fn allows_explicit_object_grant_but_not_other_objects() {
        // This is briefing Test B: agent can inspect A, cannot inspect B.
        let s = store();
        let obj_a = make_object();
        let obj_b = make_object();
        s.insert_object(&obj_a).unwrap();
        s.insert_object(&obj_b).unwrap();

        let agent = Principal::agent("default");
        s.insert_grant(&CapabilityGrant {
            id: GrantId::new(),
            principal: agent.clone(),
            activity: None,
            capability: "objects.read".into(),
            resource: ResourceSelector::Object { id: obj_a.id.clone() },
            risk: RiskLevel::Observe,
            duration: Duration::Always,
            uses_remaining: None,
            delegable: false,
            created_at: Utc::now(),
        })
        .unwrap();

        let broker = Broker::new(s.clone());
        // A is allowed.
        assert!(broker.authorize(&read_req(agent.clone(), None, &obj_a)).is_ok());
        // B is denied by the broker, not by any prompt.
        assert!(matches!(
            broker.authorize(&read_req(agent.clone(), None, &obj_b)),
            Err(CoreError::Denied(_))
        ));
    }

    #[test]
    fn for_activity_grant_covers_only_active_activity_members() {
        let s = store();
        let obj = make_object();
        s.insert_object(&obj).unwrap();

        let now = Utc::now();
        let activity = Activity {
            id: ActivityId::new(),
            title: "Japan trip".into(),
            status: ActivityStatus::Active,
            created_at: now,
            updated_at: now,
            objects: vec![ActivityObject { object_id: obj.id.clone(), role: None }],
            ui_state: serde_json::json!({}),
        };
        s.insert_activity(&activity).unwrap();

        let agent = Principal::agent("default");
        s.insert_grant(&CapabilityGrant {
            id: GrantId::new(),
            principal: agent.clone(),
            activity: Some(activity.id.clone()),
            capability: "objects.read".into(),
            resource: ResourceSelector::ActivityObjects,
            risk: RiskLevel::Observe,
            duration: Duration::ForActivity,
            uses_remaining: None,
            delegable: false,
            created_at: now,
        })
        .unwrap();

        let broker = Broker::new(s.clone());
        // Member object, correct activity -> allowed.
        assert!(broker
            .authorize(&read_req(agent.clone(), Some(activity.id.clone()), &obj))
            .is_ok());
        // Same object but request without the activity context -> denied.
        assert!(broker.authorize(&read_req(agent.clone(), None, &obj)).is_err());

        // Closing the activity revokes the grant's effect.
        let mut closed = activity.clone();
        closed.status = ActivityStatus::Closed;
        s.update_activity(&closed).unwrap();
        assert!(broker
            .authorize(&read_req(agent, Some(activity.id.clone()), &obj))
            .is_err());
    }

    #[test]
    fn once_grant_is_spent_after_one_use() {
        let s = store();
        let obj = make_object();
        s.insert_object(&obj).unwrap();
        let agent = Principal::agent("default");
        s.insert_grant(&CapabilityGrant {
            id: GrantId::new(),
            principal: agent.clone(),
            activity: None,
            capability: "objects.read".into(),
            resource: ResourceSelector::Object { id: obj.id.clone() },
            risk: RiskLevel::Observe,
            duration: Duration::Once,
            uses_remaining: Some(1),
            delegable: false,
            created_at: Utc::now(),
        })
        .unwrap();

        let broker = Broker::new(s.clone());
        assert!(broker.authorize(&read_req(agent.clone(), None, &obj)).is_ok());
        // Second use is denied: the grant was consumed.
        assert!(broker.authorize(&read_req(agent, None, &obj)).is_err());
    }
}
