//! Stable identifiers.
//!
//! Architectural rule (briefing §9): mutable entities use a stable, sortable,
//! content-independent id (UUIDv7). Immutable blob/version identity uses a
//! BLAKE3 content hash. Never use a content hash as the sole id of a mutable
//! entity.

use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

macro_rules! uuid_id {
    ($(#[$m:meta])* $name:ident, $prefix:literal) => {
        $(#[$m])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub struct $name(pub String);

        impl $name {
            /// Mint a fresh, time-sortable id.
            pub fn new() -> Self {
                Self(format!("{}:{}", $prefix, Uuid::now_v7()))
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        impl From<String> for $name {
            fn from(s: String) -> Self {
                Self(s)
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }
    };
}

uuid_id!(
    /// Identity of a mutable Object. Survives every version change.
    ObjectId, "obj");
uuid_id!(
    /// Identity of one immutable Object version row.
    VersionId, "ver");
uuid_id!(
    /// Identity of a durable Activity / context.
    ActivityId, "act");
uuid_id!(
    /// Identity of a capability grant.
    GrantId, "grant");

/// Content address of an immutable blob (BLAKE3, hex-encoded, prefixed).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BlobHash(pub String);

impl BlobHash {
    /// Wrap an already-computed `blake3:<hex>` address. Hashing itself lives in
    /// `pos-object-store::cas`, which owns the BLAKE3 dependency.
    pub fn from_prefixed(s: impl Into<String>) -> Self {
        Self(s.into())
    }

    /// Build from a bare hex digest.
    pub fn from_digest(hex: &str) -> Self {
        Self(format!("blake3:{hex}"))
    }

    /// The hex digest without the `blake3:` prefix.
    pub fn digest(&self) -> &str {
        self.0.strip_prefix("blake3:").unwrap_or(&self.0)
    }
}

impl fmt::Display for BlobHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Who is acting. Kept as a small typed string so grants can target agents,
/// apps, or the user without a rigid enum that we would have to migrate.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Principal(pub String);

impl Principal {
    pub fn user() -> Self {
        Self("user".to_string())
    }
    pub fn agent(name: &str) -> Self {
        Self(format!("agent:{name}"))
    }
    pub fn is_user(&self) -> bool {
        self.0 == "user"
    }
}

impl fmt::Display for Principal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
