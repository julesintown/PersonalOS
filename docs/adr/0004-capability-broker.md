# ADR 0004 — Capability broker mediates every agent action

## Context
The security question is "what operation, on what resource, for how long, for
which activity?" — not "does the AI have filesystem access?" (briefing §13).

## Decision
All agent/app actions pass through `Broker::authorize(request)` before running.
A request is matched against stored grants along principal, capability, resource
selector (specific object | activity objects), risk level, and validity
(once / for-activity / until / always). **Absence of a matching grant is
denial.** Grants are created only by the user side (Permission UI), never by the
agent. `Once` grants are consumed on use. Every allow/deny is audited.

## Consequences
- Prompt injection cannot widen authority: permissions live outside model
  context (§15).
- Denials are unit-tested (Rule 8); see `crates/capability-broker` and Test B.
- Capability names are exact-match in M0 (no wildcards) to avoid scope creep.

## Alternatives rejected
- Trusting the model to self-limit (§15: model text is not authority).
- App-level ACLs only, without a broker (insufficient for a system agent).

## Revisit when
Risk tiers above Observe are needed → add two-phase `prepare → authorize →
commit` (§13) and possibly delegation semantics.
