# ADR 0017 — The local API perimeter is a trust boundary

## Context
The whole security pitch is "the agent can only touch what you allow", enforced
by the capability broker (ADR 0004). But the core exposes that broker over an
HTTP API on `127.0.0.1:8787`. **`localhost` is not a trust boundary in a browser
world:** any web page you have open can issue `fetch()` to a localhost port.

The original prototype used `CorsLayer::very_permissive()` and no authentication.
That meant a malicious page could `POST /v1/capabilities/grant`, give the agent
`objects.read` with duration `always` on any object, and read the content via
`GET /v1/objects/:id/content`. Authority would be granted *around* the broker —
the exact failure the architecture claims to prevent, one layer lower than the
model. This is a real regression against Invariant "permissions live outside the
attacker's reach", not a theoretical one.

## Decision
Defense in depth on the local perimeter (`crates/core/src/security.rs`):

1. **Bearer token.** On first run the core mints 32 random bytes into
   `<data_dir>/.token` (mode 0600) and requires `Authorization: Bearer <token>`
   on every `/v1` route except `/health`. A cross-site page cannot read the file,
   so direct calls to :8787 fail with 401. Compared in constant time.
2. **Origin allowlist.** If an `Origin` header is present it must be an allowed
   shell origin (`http://localhost:5173`, `http://127.0.0.1:5173`, plus
   `POS_ALLOWED_ORIGIN`). This defeats a request proxied with the injected token
   from a disallowed page, and DNS-rebinding attempts. Returns 403.
3. **Tight CORS.** Only the shell origins, only `GET/POST/OPTIONS` and the
   `authorization`/`content-type` headers — so browsers refuse cross-origin reads
   and preflight-blocked JSON POSTs from evil origins never execute.

The dev shell never sees the token: the Vite proxy injects it **server-side**.

## Consequences
- Non-browser clients (curl, tests) must send the token — read it from
  `<data_dir>/.token`.
- `/health` stays open for readiness probes (no data, no mutation).
- This protects the *local* perimeter only; it is not network auth. Remote/sync
  access (M3) needs peer identity + real transport security, out of scope here.

## Alternatives rejected
- CORS alone (bypassable via simple requests / content-type tricks; does not stop
  request *execution*, only response reading).
- Unix domain socket only (loses browser-based shell; still needs origin checks
  if bridged). May be added as an additional transport later.
- Token embedded in the shell JS (readable by any script; defeats the purpose).

## Revisit when
The shell is hosted by an embedded engine instead of a browser (no proxy) → the
host injects the token directly; or a UDS transport replaces the TCP port.
