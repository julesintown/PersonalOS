//! Repositories over SQLite + CAS. Concrete SQLite implementation of the
//! `ObjectStore` boundary (Rule 7). The crate seam keeps the engine
//! replaceable; callers never see SQL.

use crate::cas::Cas;
use crate::db;
use chrono::{DateTime, Utc};
use pos_common::{
    Activity, ActivityId, ActivityObject, ActivityStatus, CapabilityGrant, Content, ControlState,
    CoreError, Event, GrantId, NewEvent, Object, ObjectId, ObjectVersion, Origin, Persistence,
    Principal, Result, RiskLevel,
};
use rusqlite::{params, Connection, Row};
use serde::{de::DeserializeOwned, Serialize};
use std::sync::Mutex;

pub struct Store {
    conn: Mutex<Connection>,
    cas: Cas,
}

impl Store {
    /// Open a persistent store: `<data_dir>/personalos.db` + `<data_dir>/blobs`.
    pub fn open(data_dir: &str) -> Result<Self> {
        std::fs::create_dir_all(data_dir).map_err(|e| CoreError::Io(e.to_string()))?;
        let conn = db::open(&format!("{data_dir}/personalos.db"))?;
        let cas = Cas::new(format!("{data_dir}/blobs"))?;
        Ok(Self {
            conn: Mutex::new(conn),
            cas,
        })
    }

    /// In-memory store for tests.
    pub fn in_memory() -> Result<Self> {
        let conn = db::open_in_memory()?;
        let tmp = std::env::temp_dir().join(format!("pos-cas-{}", uuid::Uuid::now_v7()));
        let cas = Cas::new(tmp)?;
        Ok(Self {
            conn: Mutex::new(conn),
            cas,
        })
    }

    pub fn cas(&self) -> &Cas {
        &self.cas
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().expect("store mutex poisoned")
    }

    // ---- Objects -------------------------------------------------------

    pub fn insert_object(&self, o: &Object) -> Result<()> {
        let conn = self.lock();
        conn.execute(
            "INSERT INTO objects
             (id, object_type, schema_version, current_version_id, created_at, updated_at,
              origin_json, control_state, persistence, content_json, provenance_json, tags_json)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
            params![
                o.id.0,
                o.object_type,
                o.schema_version,
                o.current_version.as_ref().map(|v| v.0.clone()),
                o.created_at.to_rfc3339(),
                o.updated_at.to_rfc3339(),
                json(&o.origin)?,
                enum_str(&o.control),
                enum_str(&o.persistence),
                json(&o.content)?,
                json(&o.provenance)?,
                json(&o.tags)?,
            ],
        )
        .map_err(sql)?;
        Ok(())
    }

    pub fn get_object(&self, id: &ObjectId) -> Result<Object> {
        let conn = self.lock();
        conn.query_row(
            "SELECT id, object_type, schema_version, current_version_id, created_at, updated_at,
                    origin_json, control_state, persistence, content_json, provenance_json, tags_json
             FROM objects WHERE id = ?1",
            params![id.0],
            row_to_object,
        )
        .map_err(|_| CoreError::NotFound(format!("object {id}")))
    }

    pub fn list_objects(&self, limit: u32) -> Result<Vec<Object>> {
        let conn = self.lock();
        let mut stmt = conn
            .prepare(
                "SELECT id, object_type, schema_version, current_version_id, created_at, updated_at,
                        origin_json, control_state, persistence, content_json, provenance_json, tags_json
                 FROM objects ORDER BY created_at DESC LIMIT ?1",
            )
            .map_err(sql)?;
        let rows = stmt
            .query_map(params![limit], row_to_object)
            .map_err(sql)?;
        rows.collect::<std::result::Result<_, _>>().map_err(sql)
    }

    /// Persist the full object (used after mutating persistence/provenance).
    pub fn update_object(&self, o: &Object) -> Result<()> {
        let conn = self.lock();
        let n = conn
            .execute(
                "UPDATE objects SET
                   object_type=?2, schema_version=?3, current_version_id=?4, updated_at=?5,
                   origin_json=?6, control_state=?7, persistence=?8, content_json=?9,
                   provenance_json=?10, tags_json=?11
                 WHERE id=?1",
                params![
                    o.id.0,
                    o.object_type,
                    o.schema_version,
                    o.current_version.as_ref().map(|v| v.0.clone()),
                    Utc::now().to_rfc3339(),
                    json(&o.origin)?,
                    enum_str(&o.control),
                    enum_str(&o.persistence),
                    json(&o.content)?,
                    json(&o.provenance)?,
                    json(&o.tags)?,
                ],
            )
            .map_err(sql)?;
        if n == 0 {
            return Err(CoreError::NotFound(format!("object {}", o.id)));
        }
        Ok(())
    }

    pub fn insert_version(&self, v: &ObjectVersion) -> Result<()> {
        let conn = self.lock();
        conn.execute(
            "INSERT INTO object_versions
             (id, object_id, blob_hash, media_type, size_bytes, created_at, parent_version_id)
             VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![
                v.id.0,
                v.object_id.0,
                v.blob_hash.as_ref().map(|h| h.0.clone()),
                v.media_type,
                v.size_bytes,
                v.created_at.to_rfc3339(),
                v.parent_version.as_ref().map(|p| p.0.clone()),
            ],
        )
        .map_err(sql)?;
        Ok(())
    }

    // ---- Activities ----------------------------------------------------

    pub fn insert_activity(&self, a: &Activity) -> Result<()> {
        let conn = self.lock();
        conn.execute(
            "INSERT INTO activities (id, title, status, ui_state_json, created_at, updated_at)
             VALUES (?1,?2,?3,?4,?5,?6)",
            params![
                a.id.0,
                a.title,
                enum_str(&a.status),
                json(&a.ui_state)?,
                a.created_at.to_rfc3339(),
                a.updated_at.to_rfc3339(),
            ],
        )
        .map_err(sql)?;
        for m in &a.objects {
            self.attach_object_locked(&conn, &a.id, m)?;
        }
        Ok(())
    }

    pub fn get_activity(&self, id: &ActivityId) -> Result<Activity> {
        let conn = self.lock();
        let mut a = conn
            .query_row(
                "SELECT id, title, status, ui_state_json, created_at, updated_at
                 FROM activities WHERE id=?1",
                params![id.0],
                row_to_activity,
            )
            .map_err(|_| CoreError::NotFound(format!("activity {id}")))?;
        a.objects = self.activity_objects_locked(&conn, id)?;
        Ok(a)
    }

    pub fn list_activities(&self) -> Result<Vec<Activity>> {
        let conn = self.lock();
        let mut stmt = conn
            .prepare(
                "SELECT id, title, status, ui_state_json, created_at, updated_at
                 FROM activities ORDER BY updated_at DESC",
            )
            .map_err(sql)?;
        let base: Vec<Activity> = stmt
            .query_map([], row_to_activity)
            .map_err(sql)?
            .collect::<std::result::Result<_, _>>()
            .map_err(sql)?;
        drop(stmt);
        base.into_iter()
            .map(|mut a| {
                a.objects = self.activity_objects_locked(&conn, &a.id)?;
                Ok(a)
            })
            .collect()
    }

    pub fn update_activity(&self, a: &Activity) -> Result<()> {
        let conn = self.lock();
        conn.execute(
            "UPDATE activities SET title=?2, status=?3, ui_state_json=?4, updated_at=?5 WHERE id=?1",
            params![
                a.id.0,
                a.title,
                enum_str(&a.status),
                json(&a.ui_state)?,
                Utc::now().to_rfc3339(),
            ],
        )
        .map_err(sql)?;
        Ok(())
    }

    pub fn attach_object(&self, activity: &ActivityId, m: &ActivityObject) -> Result<()> {
        let conn = self.lock();
        self.attach_object_locked(&conn, activity, m)
    }

    fn attach_object_locked(
        &self,
        conn: &Connection,
        activity: &ActivityId,
        m: &ActivityObject,
    ) -> Result<()> {
        conn.execute(
            "INSERT OR REPLACE INTO activity_objects (activity_id, object_id, role)
             VALUES (?1,?2,?3)",
            params![activity.0, m.object_id.0, m.role],
        )
        .map_err(sql)?;
        Ok(())
    }

    fn activity_objects_locked(
        &self,
        conn: &Connection,
        activity: &ActivityId,
    ) -> Result<Vec<ActivityObject>> {
        let mut stmt = conn
            .prepare("SELECT object_id, role FROM activity_objects WHERE activity_id=?1")
            .map_err(sql)?;
        let rows = stmt
            .query_map(params![activity.0], |r| {
                Ok(ActivityObject {
                    object_id: ObjectId(r.get::<_, String>(0)?),
                    role: r.get(1)?,
                })
            })
            .map_err(sql)?;
        rows.collect::<std::result::Result<_, _>>().map_err(sql)
    }

    // ---- Capability grants --------------------------------------------

    pub fn insert_grant(&self, g: &CapabilityGrant) -> Result<()> {
        let conn = self.lock();
        conn.execute(
            "INSERT INTO capability_grants
             (id, principal, activity_id, capability, resource_json, risk, duration_json,
              uses_remaining, delegable, created_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
            params![
                g.id.0,
                g.principal.0,
                g.activity.as_ref().map(|a| a.0.clone()),
                g.capability,
                json(&g.resource)?,
                enum_str(&g.risk),
                json(&g.duration)?,
                g.uses_remaining,
                g.delegable as i64,
                g.created_at.to_rfc3339(),
            ],
        )
        .map_err(sql)?;
        Ok(())
    }

    pub fn grants_for(&self, principal: &Principal) -> Result<Vec<CapabilityGrant>> {
        let conn = self.lock();
        let mut stmt = conn
            .prepare(
                "SELECT id, principal, activity_id, capability, resource_json, risk, duration_json,
                        uses_remaining, delegable, created_at
                 FROM capability_grants WHERE principal=?1 ORDER BY created_at DESC",
            )
            .map_err(sql)?;
        let rows = stmt
            .query_map(params![principal.0], row_to_grant)
            .map_err(sql)?;
        rows.collect::<std::result::Result<_, _>>().map_err(sql)
    }

    pub fn all_grants(&self) -> Result<Vec<CapabilityGrant>> {
        let conn = self.lock();
        let mut stmt = conn
            .prepare(
                "SELECT id, principal, activity_id, capability, resource_json, risk, duration_json,
                        uses_remaining, delegable, created_at
                 FROM capability_grants ORDER BY created_at DESC",
            )
            .map_err(sql)?;
        let rows = stmt.query_map([], row_to_grant).map_err(sql)?;
        rows.collect::<std::result::Result<_, _>>().map_err(sql)
    }

    /// Consume one use of a `Once` grant. Deletes the grant when spent.
    pub fn consume_use(&self, id: &GrantId) -> Result<()> {
        let conn = self.lock();
        conn.execute(
            "UPDATE capability_grants SET uses_remaining = uses_remaining - 1
             WHERE id=?1 AND uses_remaining IS NOT NULL",
            params![id.0],
        )
        .map_err(sql)?;
        conn.execute(
            "DELETE FROM capability_grants WHERE id=?1 AND uses_remaining IS NOT NULL AND uses_remaining <= 0",
            params![id.0],
        )
        .map_err(sql)?;
        Ok(())
    }

    pub fn revoke_grant(&self, id: &GrantId) -> Result<()> {
        let conn = self.lock();
        conn.execute("DELETE FROM capability_grants WHERE id=?1", params![id.0])
            .map_err(sql)?;
        Ok(())
    }

    // ---- Events (audit) ------------------------------------------------

    pub fn append_event(&self, e: NewEvent) -> Result<Event> {
        let conn = self.lock();
        let now = Utc::now();
        conn.execute(
            "INSERT INTO events
             (event_type, principal, activity_id, object_id, user_confirmed, payload_json, created_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![
                e.event_type,
                e.principal.as_ref().map(|p| p.0.clone()),
                e.activity.as_ref().map(|a| a.0.clone()),
                e.object.as_ref().map(|o| o.0.clone()),
                e.user_confirmed as i64,
                serde_json::to_string(&e.payload).map_err(CoreError::from)?,
                now.to_rfc3339(),
            ],
        )
        .map_err(sql)?;
        let id = conn.last_insert_rowid();
        Ok(Event {
            id,
            event_type: e.event_type,
            principal: e.principal,
            activity: e.activity,
            object: e.object,
            user_confirmed: e.user_confirmed,
            payload: e.payload,
            created_at: now,
        })
    }

    pub fn list_events(&self, limit: u32) -> Result<Vec<Event>> {
        let conn = self.lock();
        let mut stmt = conn
            .prepare(
                "SELECT id, event_type, principal, activity_id, object_id, user_confirmed,
                        payload_json, created_at
                 FROM events ORDER BY id DESC LIMIT ?1",
            )
            .map_err(sql)?;
        let rows = stmt.query_map(params![limit], row_to_event).map_err(sql)?;
        rows.collect::<std::result::Result<_, _>>().map_err(sql)
    }
}

// ---- row mappers -------------------------------------------------------

fn row_to_object(r: &Row) -> rusqlite::Result<Object> {
    Ok(Object {
        id: ObjectId(r.get(0)?),
        object_type: r.get(1)?,
        schema_version: r.get(2)?,
        current_version: r.get::<_, Option<String>>(3)?.map(Into::into),
        created_at: parse_ts(r, 4)?,
        updated_at: parse_ts(r, 5)?,
        origin: de_col::<Origin>(r, 6)?,
        control: enum_col::<ControlState>(r, 7)?,
        persistence: enum_col::<Persistence>(r, 8)?,
        content: de_col::<Content>(r, 9)?,
        provenance: de_col(r, 10)?,
        tags: de_col(r, 11)?,
    })
}

fn row_to_activity(r: &Row) -> rusqlite::Result<Activity> {
    Ok(Activity {
        id: ActivityId(r.get(0)?),
        title: r.get(1)?,
        status: enum_col::<ActivityStatus>(r, 2)?,
        ui_state: de_col(r, 3)?,
        created_at: parse_ts(r, 4)?,
        updated_at: parse_ts(r, 5)?,
        objects: Vec::new(),
    })
}

fn row_to_grant(r: &Row) -> rusqlite::Result<CapabilityGrant> {
    Ok(CapabilityGrant {
        id: GrantId(r.get(0)?),
        principal: Principal(r.get(1)?),
        activity: r.get::<_, Option<String>>(2)?.map(Into::into),
        capability: r.get(3)?,
        resource: de_col(r, 4)?,
        risk: enum_col::<RiskLevel>(r, 5)?,
        duration: de_col(r, 6)?,
        uses_remaining: r.get(7)?,
        delegable: r.get::<_, i64>(8)? != 0,
        created_at: parse_ts(r, 9)?,
    })
}

fn row_to_event(r: &Row) -> rusqlite::Result<Event> {
    Ok(Event {
        id: r.get(0)?,
        event_type: r.get(1)?,
        principal: r.get::<_, Option<String>>(2)?.map(Principal),
        activity: r.get::<_, Option<String>>(3)?.map(Into::into),
        object: r.get::<_, Option<String>>(4)?.map(Into::into),
        user_confirmed: r.get::<_, i64>(5)? != 0,
        payload: de_col(r, 6)?,
        created_at: parse_ts(r, 7)?,
    })
}

// ---- helpers -----------------------------------------------------------

fn sql(e: rusqlite::Error) -> CoreError {
    CoreError::Storage(e.to_string())
}

fn json<T: Serialize>(v: &T) -> Result<String> {
    serde_json::to_string(v).map_err(CoreError::from)
}

/// Serialize a unit enum to its bare snake_case string (e.g. `cached`).
fn enum_str<T: Serialize>(v: &T) -> String {
    match serde_json::to_value(v) {
        Ok(serde_json::Value::String(s)) => s,
        other => other.map(|v| v.to_string()).unwrap_or_default(),
    }
}

fn parse_ts(r: &Row, idx: usize) -> rusqlite::Result<DateTime<Utc>> {
    let s: String = r.get(idx)?;
    DateTime::parse_from_rfc3339(&s)
        .map(|dt| dt.with_timezone(&Utc))
        .map_err(|e| rusqlite::Error::FromSqlConversionFailure(idx, rusqlite::types::Type::Text, Box::new(e)))
}

fn de_col<T: DeserializeOwned>(r: &Row, idx: usize) -> rusqlite::Result<T> {
    let s: String = r.get(idx)?;
    serde_json::from_str(&s)
        .map_err(|e| rusqlite::Error::FromSqlConversionFailure(idx, rusqlite::types::Type::Text, Box::new(e)))
}

fn enum_col<T: DeserializeOwned>(r: &Row, idx: usize) -> rusqlite::Result<T> {
    let s: String = r.get(idx)?;
    serde_json::from_value(serde_json::Value::String(s))
        .map_err(|e| rusqlite::Error::FromSqlConversionFailure(idx, rusqlite::types::Type::Text, Box::new(e)))
}
