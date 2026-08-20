# ADR 0005 — The agent is untrusted computation with delegated capabilities

## Context
An LLM must never receive implicit unrestricted access to filesystem, network,
mail, credentials, or shell (briefing §2.4, §15, Rule 3).

## Decision
The agent operates only on object ids, never filesystem paths. Each object read
is a typed `CapabilityRequest` authorized by the broker; unauthorized objects
are skipped and reported in the response (`denied_objects`). The model provider
sits behind a `ModelProvider` trait (mock by default); no vendor state enters
canonical data. The system prompt marks all document content as untrusted data,
but that is defense-in-depth — the real boundary is the broker, not the prompt.

## Consequences
- The full pipeline runs offline with the mock provider.
- A real remote provider plugs in without touching the security model.
- Binary content extraction is deferred; only text is inlined in M0.

## Alternatives rejected
- A single "do everything" agent tool (§13: prefer scoped, two-phase actions).
- Giving the agent broad ambient access "to make demos easier" (Rule 3).

## Revisit when
Consequential capabilities (Communicate/Transact) are introduced — require
stronger confirmation and audit before granting them to the agent.
