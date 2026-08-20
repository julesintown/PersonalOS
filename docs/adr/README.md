# Architectural Decision Records

Each ADR: Context · Decision · Consequences · Alternatives rejected · Revisit
conditions (briefing §39).

## Written (grounded in Milestone-0 code)
- [0001 — Linux as initial substrate](0001-linux-as-initial-substrate.md)
- [0002 — Core is an independent daemon](0002-core-is-independent-daemon.md)
- [0003 — User-owned object model](0003-user-owned-object-model.md)
- [0004 — Capability broker](0004-capability-broker.md)
- [0005 — Agent is untrusted](0005-agent-is-untrusted.md)
- [0007 — Web engine is replaceable](0007-web-engine-is-replaceable.md)
- [0017 — The local API perimeter is a trust boundary](0017-local-api-perimeter.md)

## Planned (write before the relevant work; §39)
- 0006 — Derived state is disposable
- 0008 — UI framework is replaceable
- 0009 — No custom kernel before product proof
- 0010 — Mobile runs on existing Android first
- 0011 — Personal Node is optional
- 0012 — Sync is object-specific, not universal CRDT
- 0013 — Activities are implicit by default
- 0014 — No universal intent taxonomy before second workflow
- 0015 — Computer-use is a measured fallback
- 0016 — Control condition required before product claim

Several "planned" ADRs are already honored by the code (0006, 0008, 0013); their
documents are pending, not their enforcement.
