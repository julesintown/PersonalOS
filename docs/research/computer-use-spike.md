# Computer-use feasibility spike (Gate A) — run BEFORE relying on GUI fallback

Purpose: falsify (or support) the "why now" claim that a personal layer can pay
integration cost unilaterally via GUI automation, without vendor cooperation
(briefing §0, §1A, §15A, §31A Gate A). This is **not** built with PersonalOS —
use an available computer-use agent directly.

## Select three actions
From the trip/project-planning workflow, pick **three concrete actions/services**
with no clean API/MCP path (where you'd otherwise click through a GUI). Examples:
`<booking site search>`, `<portal login + export>`, `<form submission>`.

## Pre-register decision bands (before trials; adjust once, never after results)
- **Green:** ≥85% success on the repeated action; no unapproved consequential
  side effects; acceptable median latency; intervention exceptional.
- **Yellow:** 60–84% success or frequent-but-recoverable intervention; usable as
  fallback, insufficient to claim ecosystem independence.
- **Red:** <60% success; routine manual takeover; ambiguous/destructive
  behavior; latency so high you'd rather do it by hand.

Log trials to `computer-use-spike.csv`.

## Interpretation
A Red result on a critical path does not kill the project, but it invalidates the
claim that GUI agents currently remove vendor cooperation **for that path**
(§44). If viable (green/yellow), Milestone 0 may include **one** narrowly-scoped,
measured computer-use adapter (§32 req. 18, Rule 14) — it must log success,
latency, intervention, and failure class, and must never bypass the broker.
