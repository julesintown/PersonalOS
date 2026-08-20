# ADR 0007 — The web engine is a replaceable backend, not the ABI

## Context
The web must be first-class content (briefing §19), and eventually PersonalOS
boots on NixOS with no browser chrome (§37). But building a browser engine is an
explicit anti-goal (§0), and no single engine may become the platform ABI
(Appendix D #3). "Where do websites render, sustainably?" must have an answer
that survives from prototype to bootable image.

## Decision
Web rendering sits behind a `WebEngineAdapter` / `WebSurface` boundary
(`crates/web-runtime-api`). A web resource is a canonical **Object** (URI +
cached bytes + provenance + persistence) in the Rust core; the engine only
*draws* it. Backends, in order of maturity:

- **now:** the shell renders a web object in an `<iframe>` — the shell already
  runs inside a webview, so this is free and proves the interaction model.
- **next:** an embedded **WPE WebKit** hosts the shell fullscreen and renders
  surfaces, no browser chrome (the NixOS image, §37).
- **alt:** Servo (Rust, experimental) or Chromium (max site compatibility).

Swapping the backend changes only the adapter implementation.

## Consequences
- We do not build or maintain a browser engine.
- Stored web objects never depend on the engine (Invariant #3); "view" and
  "keep" remain one concept across backends.
- Prototype limitation: sites sending `X-Frame-Options`/`frame-ancestors` refuse
  the iframe; the surface falls back to cached content. A native engine (WPE)
  does not have this constraint.

## Alternatives rejected
- Building a custom engine (anti-goal, §0).
- Coupling the shell to Chromium-specific APIs (Appendix D #3).
- Treating the iframe as the final architecture (it is one backend, not the ABI).

## Revisit when
The interaction model is proven and a fullscreen/bootable shell is needed →
implement the WPE (or Servo/Chromium) `WebEngineAdapter` behind this same trait.
