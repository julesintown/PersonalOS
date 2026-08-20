//! `pos-common` — the stable platform vocabulary (briefing §2.5).
//!
//! These concepts are deliberately independent of storage engine, model
//! vendor, UI framework, and web engine. They are the part of the system that
//! must survive shell/compositor/OS rewrites (§33 Test D, Appendix D).

pub mod activity;
pub mod capability;
pub mod error;
pub mod event;
pub mod ids;
pub mod object;

pub use activity::{Activity, ActivityObject, ActivityStatus};
pub use capability::{
    CapabilityGrant, CapabilityRequest, Duration, ResourceSelector, RiskLevel,
};
pub use error::{CoreError, Result};
pub use event::{Event, NewEvent};
pub use ids::{ActivityId, BlobHash, GrantId, ObjectId, Principal, VersionId};
pub use object::{
    Content, ControlState, Object, ObjectVersion, Origin, Persistence, ProvenanceEntry,
};
