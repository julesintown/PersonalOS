# ADR 0003 — User-owned object model

## Context
Apps must not be the canonical owner of personal data (briefing §2.1, §9). The
"download" workflow should disappear as a user concept (§10).

## Decision
Everything the user brings in becomes an **Object** with a stable UUIDv7 id,
schema version, origin, control state, persistence, provenance, and content
pointer. Bytes live in a BLAKE3 content-addressed store; metadata in SQLite.
Mutable identity (object id) is separate from immutable content identity (blob
hash). Remote resources are Objects in `cached` state; **Keep** flips them to
`pinned`. Provenance is preserved across every transition.

## Consequences
- Dedup, integrity, immutable versions come for free from CAS.
- The UI speaks "cached/pinned/remote", not "Downloads folder".
- Derived state (embeddings, thumbnails, summaries) is never stored here (§2.6).

## Alternatives rejected
- Content hash as sole object id (breaks mutable identity, §9).
- Storing blobs inside SQLite (§9: don't).
- A WinFS-style magical semantic filesystem (§1B: keep boring bytes underneath).

## Revisit when
An object type needs richer versioning/merge (e.g. collaborative text → CRDT,
§24) — handled per-type, not by changing the base model.
