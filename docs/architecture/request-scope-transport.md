# Request-Local Project Scope Transport

**Status:** Implemented contract for the local Application API. It defines
how a non-browser local client (for example a locally installed command
line) addresses one project per request without receiving any general
secret and without changing the Desktop experience's stored selection.

## Boundary

- The API keeps one loopback boundary: requests must carry a loopback
  `Host`, and a present `Origin` must be the served loopback origin.
  Cross-origin and DNS-rebinding requests are refused before routing.
- The server-established local actor is the only authority. In experience
  mode the middleware removes every client-supplied trusted-context and
  scope header, then establishes the actor and context server-side for
  that request.
- No client receives the trusted-context secret, database credentials, or
  provider credentials through this transport. The intent below carries
  no credential at all; acceptance depends entirely on server state.
- A process that already runs with the same Windows user's rights is
  inside the local threat model; this transport does not claim isolation
  beyond it. Browser pages and foreign-`Host` requests stay outside it
  through the loopback boundary.

## Scoped intent

A scoped call sends two headers together on that request only:

| Header | Value |
| --- | --- |
| `X-Projecta-Scoped-Handle` | Opaque project handle read from `GET /v1/projects`. |
| `X-Projecta-Scoped-Catalog-Revision` | Catalog revision returned with that handle. |

Resolution, per request, against the server-owned catalog for the
server-established actor:

1. Both headers must be present together and within their finite length
   bounds.
2. The revision must equal the current catalog revision; the handle must
   resolve to a project in the current catalog. Unknown handles and stale
   revisions are indistinguishable in the refusal.
3. On success the resolved project is bound to the request: the trusted
   context, the route handle checks, and downstream Semantic Core calls
   all use that one project. Top-level project-bound operations (grounded
   answers, quick capture) bind the same way.
4. On failure the request is refused before any handler side effect. It
   never falls back to the stored selection and never mutates it.

Problem envelope:

| Situation | Status | Code |
| --- | --- | --- |
| Partial, malformed, unknown, or stale intent | 409 | `PROJECT_SCOPE_STALE` |
| Server catalog configuration invalid | 503 | `PROJECT_CATALOG_UNAVAILABLE` |
| Path handle differs from the bound project | 404 | `PROJECT_NOT_FOUND` |

Error bodies contain only the finite code, a safe title/detail, and
correlation IDs; they never echo the supplied handle or revision.

## Desktop selection

Unscoped experience requests keep the existing behavior: the active
project comes from the server-side selection store (one selection per
actor, replaced or cleared only by the selection endpoint). Scoped
requests neither read nor write that store, so interleaved scoped calls
for other projects cannot change what an unscoped call resolves to, even
when the scoped call is refused.

## Headless mode

Headless mode is unchanged: a trusted adapter must still present the
trusted-context secret, and direct anonymous calls fail closed. When a
headless caller also sends a scoped intent, it must additionally agree
with the trusted project and the current catalog revision; a mismatch is
refused with 409. The intent grants nothing by itself in either mode.

## Same-project fences

Scoping changes how the project is chosen, not how operations guard
themselves. Revision checks, idempotency keys, and double-apply fences
inside a project behave exactly as before for scoped and unscoped calls,
and a draft or record addressed under another project's scope is simply
not visible there. This transport exposes no SPARQL endpoint and no
inference rebuild beyond the existing project-context contract.
