# ADR 0002 — The core is an independent daemon

## Context
The shell must be replaceable (prototype window → fullscreen → compositor → OS
image) without migrating user data (briefing §7, §27, Test D).

## Decision
`personalos-core` is a standalone Rust process that owns all canonical state and
exposes a localhost HTTP/JSON API (`/v1`, Axum). The shell holds no canonical
state and talks only over this boundary. No Rust-specific ABI, no custom RPC.

## Consequences
- Shell can be deleted/rebuilt; objects, activities, grants, provenance, events
  survive.
- Slight overhead vs. in-process calls; acceptable for a prototype.
- API is language-neutral and browser-debuggable.

## Alternatives rejected
- Embedding domain logic in React (violates §2.9, Appendix D #4).
- Native FFI between shell and core (unstable ABI, §8).
- A custom binary RPC protocol in v0 (§8: "do not invent a custom RPC").

## Revisit when
A measured need for lower latency or a WASM component boundary makes WIT-defined
interfaces preferable for specific paths (§8).
