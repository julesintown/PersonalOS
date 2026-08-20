//! The Object model — the foundation of the platform (briefing §9).
//!
//! Apps are views; the user owns objects. Location is not ownership (§2.3):
//! `persistence` and `availability` are tracked internally so the UI can speak
//! about "cached / pinned / remote" without the user managing a Downloads
//! folder.

use crate::ids::{BlobHash, ObjectId, VersionId};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Where an object originally came from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum Origin {
    /// Imported from the local machine.
    Local { path: String },
    /// Fetched from a web URI.
    Web { uri: String },
    /// Created inside PersonalOS.
    Native,
    /// Produced by an agent action (records the source it derived from).
    Derived { from: ObjectId },
}

/// Who controls the canonical copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ControlState {
    /// The user holds an authoritative, editable copy.
    UserControlled,
    /// A remote party owns the canonical copy; we hold a reference/cache.
    External,
}

/// How durably we keep the bytes locally. The "no downloads" model (§10)
/// hinges on the cached → pinned transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Persistence {
    /// Reference only; bytes may live solely at the origin.
    Reference,
    /// Opportunistically cached; may be evicted.
    Cached,
    /// User chose "Keep"; retained under user policy.
    Pinned,
}

/// Immutable content pointer for a version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Content {
    pub media_type: String,
    /// None while the object is a pure remote reference (not yet cached).
    pub blob_ref: Option<BlobHash>,
    pub size_bytes: Option<u64>,
}

/// One entry in an object's provenance chain. Provenance survives every
/// transition (§10, Appendix B) — including "Keep" and edits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvenanceEntry {
    pub at: DateTime<Utc>,
    /// e.g. "imported", "fetched", "pinned", "forked", "agent_derived".
    pub action: String,
    pub note: Option<String>,
    /// If this object descends from another, the parent it came from.
    pub source_object: Option<ObjectId>,
    pub source_uri: Option<String>,
}

/// The canonical, mutable Object. Derived state (thumbnails, embeddings,
/// summaries) is never stored here — it is rebuildable (§2.6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Object {
    pub id: ObjectId,
    pub object_type: String,
    pub schema_version: u32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub origin: Origin,
    pub control: ControlState,
    pub persistence: Persistence,
    pub current_version: Option<VersionId>,
    pub content: Content,
    pub provenance: Vec<ProvenanceEntry>,
    pub tags: Vec<String>,
}

/// An immutable version row. Identity is a content hash for the bytes plus a
/// stable VersionId for referencing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObjectVersion {
    pub id: VersionId,
    pub object_id: ObjectId,
    pub blob_hash: Option<BlobHash>,
    pub created_at: DateTime<Utc>,
    pub parent_version: Option<VersionId>,
    pub media_type: String,
    pub size_bytes: Option<u64>,
}
