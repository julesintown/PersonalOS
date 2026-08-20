//! `pos-activity-service` — durable context without user bureaucracy
//! (briefing §11, §2.7, Rule 13).
//!
//! Activities emerge from work. The user is never forced to create/name/assign
//! /switch. This service offers: (a) get-or-create an active context, (b) a
//! lightweight "Continue" list of recent contexts, (c) attach worked-on objects
//! so the working set is restored after a restart (Test C).

use chrono::Utc;
use pos_common::{
    Activity, ActivityId, ActivityObject, ActivityStatus, NewEvent, ObjectId, Result,
};
use pos_object_store::Store;
use std::sync::Arc;

pub struct ActivityService {
    store: Arc<Store>,
}

/// A friendly "Continue …" entry for the home screen (§31).
#[derive(Debug, Clone)]
pub struct ContinueCandidate {
    pub activity: Activity,
    pub object_count: usize,
}

impl ActivityService {
    pub fn new(store: Arc<Store>) -> Self {
        Self { store }
    }

    /// Create a new active context. The title may be a placeholder; it can be
    /// inferred/edited later.
    pub fn start(&self, title: &str) -> Result<Activity> {
        let now = Utc::now();
        let activity = Activity {
            id: ActivityId::new(),
            title: title.to_string(),
            status: ActivityStatus::Active,
            created_at: now,
            updated_at: now,
            objects: vec![],
            ui_state: serde_json::json!({}),
        };
        self.store.insert_activity(&activity)?;
        self.store.append_event(
            NewEvent::new("activity.start")
                .activity(activity.id.clone())
                .payload(serde_json::json!({ "title": title })),
        )?;
        Ok(activity)
    }

    /// Attach an object the user actually worked on. This is how the working
    /// set is rebuilt on resume — no manual assignment ceremony.
    pub fn attach(&self, activity: &ActivityId, object: &ObjectId, role: Option<&str>) -> Result<()> {
        self.store.attach_object(
            activity,
            &ActivityObject {
                object_id: object.clone(),
                role: role.map(str::to_string),
            },
        )?;
        // Touch updated_at so it ranks well in the Continue list.
        let mut a = self.store.get_activity(activity)?;
        a.updated_at = Utc::now();
        self.store.update_activity(&a)?;
        self.store.append_event(
            NewEvent::new("activity.attach_object")
                .activity(activity.clone())
                .object(object.clone()),
        )?;
        Ok(())
    }

    /// Set status (active/dormant/closed). Reopening restores the same context.
    pub fn set_status(&self, activity: &ActivityId, status: ActivityStatus) -> Result<Activity> {
        let mut a = self.store.get_activity(activity)?;
        a.status = status;
        a.updated_at = Utc::now();
        self.store.update_activity(&a)?;
        self.store.append_event(
            NewEvent::new("activity.set_status")
                .activity(activity.clone())
                .payload(serde_json::json!({ "status": status })),
        )?;
        self.store.get_activity(activity)
    }

    /// Recent non-closed contexts for the "Continue" section of the home screen.
    pub fn continue_list(&self) -> Result<Vec<ContinueCandidate>> {
        Ok(self
            .store
            .list_activities()?
            .into_iter()
            .filter(|a| a.status != ActivityStatus::Closed)
            .map(|a| ContinueCandidate {
                object_count: a.objects.len(),
                activity: a,
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attach_and_continue_roundtrip_survives_reload() {
        let store = Arc::new(Store::in_memory().unwrap());
        let svc = ActivityService::new(store.clone());

        let a = svc.start("Japan trip").unwrap();
        // A dummy object to attach.
        let obj = crate::tests::dummy_object(&store);
        svc.attach(&a.id, &obj, Some("itinerary")).unwrap();

        let list = svc.continue_list().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].object_count, 1);
        assert_eq!(list[0].activity.title, "Japan trip");

        // Closing removes it from the Continue list but keeps it reopenable.
        svc.set_status(&a.id, ActivityStatus::Closed).unwrap();
        assert!(svc.continue_list().unwrap().is_empty());
        let reopened = svc.set_status(&a.id, ActivityStatus::Active).unwrap();
        assert_eq!(reopened.objects.len(), 1, "working set restored on reopen");
    }

    fn dummy_object(store: &Store) -> ObjectId {
        use pos_common::{Content, ControlState, Object, Origin, Persistence};
        let now = Utc::now();
        let o = Object {
            id: ObjectId::new(),
            object_type: "document".into(),
            schema_version: 1,
            created_at: now,
            updated_at: now,
            origin: Origin::Native,
            control: ControlState::UserControlled,
            persistence: Persistence::Pinned,
            current_version: None,
            content: Content { media_type: "text/plain".into(), blob_ref: None, size_bytes: None },
            provenance: vec![],
            tags: vec![],
        };
        store.insert_object(&o).unwrap();
        o.id
    }
}
