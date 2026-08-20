//! `pos-object-store` — canonical persistence: SQLite metadata + CAS blobs.
//!
//! This is the concrete SQLite implementation behind the ObjectStore boundary
//! (Rule 7). Canonical data is the original content + metadata + version /
//! provenance history; nothing here stores derived state (§2.6).

pub mod cas;
pub mod db;
pub mod store;

pub use cas::Cas;
pub use store::Store;
