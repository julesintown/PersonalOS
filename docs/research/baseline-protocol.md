# Baseline / control-condition protocol (Gate B)

The product thesis is comparative: PersonalOS only has evidence of value if it
beats a **strong** ordinary-2026 setup on the same real workflow (briefing §31A
Gate B, §33 Test E). Do not handicap the control.

## Workflow under test
**Trip / project planning** — research spread across browser tabs, files, and
apps, that must be held as durable context across several days.

Pick one concrete, repeated instance (e.g. planning a specific trip) and run it
as a series of comparable **episodes** (a work session on the plan).

## Control setup (do not weaken)
```
strong general agent  +  normal browser  +  normal files  +  existing apps
```

## Duration
~2 working weeks, or a predefined minimum number of episodes if the workflow is
less frequent. Enough to form a stable behavioral baseline.

## Metrics per episode (log to baseline-log.csv)
- manual copy/paste or transfer events between apps;
- app/browser context switches required;
- times a file/resource had to be located again;
- context-reconstruction events after interruption / next day;
- minutes spent reconstructing context;
- repeated prompts/explanations because the agent lacked prior context;
- permission/authentication interruptions;
- task completion time for comparable episodes;
- notable errors/rework;
- subjective friction 1–5.

Keep logging lightweight so measurement doesn't dominate the work.

## Then
Freeze the two **primary** metrics and their failure thresholds in
`experiment-hypothesis.md` **before** running PersonalOS. Do not move thresholds
after seeing PersonalOS results (Gate C, Invariant #15).
