# One-page experiment hypothesis (Gate C) — FILL IN BEFORE MILESTONE-0 TRIAL

Freeze this before running PersonalOS on the workflow. Do not rewrite thresholds
after seeing PersonalOS results (briefing §31A Gate C, Appendix E3, Invariant #15).

```
Workflow:                Trip / project planning (one concrete repeated instance)
Primary user:            <you>
Control setup:           strong general agent + browser + files + existing apps
Three integration pain points:
  1. <e.g. re-finding the same booking/reference across tabs>
  2. <e.g. rebuilding context each morning>
  3. <e.g. moving data between a doc, the browser, and mail>

Computer-use spike result:  <green | yellow | red>  (see computer-use-spike.md)

Primary metric 1:        <e.g. context-reconstruction minutes per episode>
Expected improvement:    <e.g. -50%>
Failure threshold:       <e.g. <20% improvement = no meaningful advantage>

Primary metric 2:        <e.g. manual transfers per episode>
Expected improvement:    <e.g. -40%>
Failure threshold:       <e.g. <15% improvement>

Security/permission non-regression:
  Permission/auth interruptions must not increase materially vs. control.

What result would make us stop:
  <Test E/G shows no advantage in ≥2 primary metrics, or permission friction worsens>

What result would justify Milestone 1:
  <≥2 primary metrics clearly improved, non-regression on permissions,
   and a second (different) workflow is worth implementing (§34)>
```

## Note on this prototype
Milestone-0 instruments PersonalOS with the same friction proxies via the audit
log (`GET /v1/experiment/export`, `just export-experiment`). Those proxies are a
starting point; the primary metrics above are what actually decide the thesis.
