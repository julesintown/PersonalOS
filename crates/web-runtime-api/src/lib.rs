//! `pos-web-runtime-api` — the replaceable web-engine boundary (briefing §19).
//!
//! **Why this crate exists (the sustainability answer):** the web must be a
//! first-class content source, but *no single browser engine may become the
//! platform ABI* (§19, Appendix D #3). So rendering sits behind this adapter.
//! Stored web objects (URI, cached bytes, provenance, persistence) live in the
//! Rust core and never depend on which engine draws them.
//!
//! ## Backends over time
//! ```text
//! now  : shell <iframe>        (prototype; the shell already runs in a webview)
//! next : WPE WebKit  fullscreen host, no browser chrome  (§19, §37 NixOS image)
//! alt  : Servo (Rust, experimental) | Chromium (max site compat)
//! ```
//! Swapping the backend changes only the `WebEngineAdapter` implementation —
//! not the object model, permissions, or activities. That is what makes the
//! iframe today non-throwaway: it is one backend behind a stable contract.
//!
//! In Milestone 0 the *implementation* is the shell iframe (TypeScript side);
//! this crate defines the contract a native backend (WPE/Servo/Chromium) will
//! satisfy when the shell is hosted by an embedded engine instead of a browser.

use async_trait::async_trait;
use pos_common::{ObjectId, Result};
use serde::{Deserialize, Serialize};

/// Observable state of a rendered surface (kept small and engine-neutral).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebState {
    pub uri: String,
    pub title: Option<String>,
    pub loading: bool,
    /// True when the origin refused embedding (e.g. X-Frame-Options), so the
    /// host can fall back to the cached object content.
    pub embedding_blocked: bool,
}

/// One live web surface — a rendered site presented as an OS surface (§20),
/// without address bar or tabs.
#[async_trait]
pub trait WebSurface: Send + Sync {
    async fn navigate(&self, uri: &str) -> Result<()>;
    async fn snapshot_state(&self) -> Result<WebState>;
    async fn set_visibility(&self, visible: bool) -> Result<()>;
}

/// A pluggable web engine. WPE/Servo/Chromium each provide one implementation;
/// the prototype's implementation is the browser-hosted shell itself.
#[async_trait]
pub trait WebEngineAdapter: Send + Sync {
    fn name(&self) -> &str;
    /// Open a web `Object` as a surface. The object id ties the surface back to
    /// canonical state (provenance, persistence) so "view" and "keep" stay one
    /// concept regardless of engine.
    async fn open(&self, object: &ObjectId, uri: &str) -> Result<Box<dyn WebSurface>>;
}
