# ADR 0001 — Linux as the initial substrate (not exposed as the ABI)

## Context
We need enormous existing hardware support (storage, USB, Wi-Fi, GPU, audio,
input, power) without building it (briefing §3). But Linux must not become the
platform contract applications depend on (§2.5).

## Decision
Run on an existing Linux desktop session (here: Ubuntu 24.04, x86-64 on a Mac
Mini — the preferred Intel/x86-64 reference over Apple Silicon/Asahi, §5). The
prototype is a normal user-session app: no custom kernel, no root. The upper
platform will later ask for capabilities via a Device Capability API (§4), never
for hardware brands or a specific kernel number.

## Consequences
- Fast iteration; hardware "just works".
- No kernel/driver project distracting from the interaction model (§0 anti-goal).
- Kernel version is an implementation detail (track an LTS branch later).

## Alternatives rejected
- Custom kernel/distro/compositor first (§0, Appendix D #12).
- Apple Silicon as first reference (adds an enablement project, teaches nothing
  about the interaction model, §5).

## Revisit when
Milestone 4 — a bootable NixOS-based image after the product thesis is proven
(§37).
