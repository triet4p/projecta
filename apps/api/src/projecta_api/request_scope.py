"""Request-local project scope intent for the local API boundary.

A scoped caller (for example a local command-line client attached to the
same per-user runtime) declares its project for one request only:

- ``X-Projecta-Scoped-Handle`` carries the opaque project handle obtained
  from the project catalog;
- ``X-Projecta-Scoped-Catalog-Revision`` carries the catalog revision that
  handle was read from.

The server resolves both values against its own catalog for the
server-established local actor and binds the resulting project to that
request. The intent carries no credential: acceptance depends on the
server-established actor context, never on a client-presented secret, and
resolving an intent never reads or mutates the stored Desktop selection.
Partial, malformed, unknown, or stale intents are refused before any route
side effect and never fall back to the stored selection.
"""

from __future__ import annotations

from dataclasses import dataclass
from secrets import compare_digest

from starlette.responses import JSONResponse

from projecta_api.correlation import CorrelationContext
from projecta_api.project_workspace import (
    catalog_revision,
    configured_project_ids,
    opaque_project_handle,
)

SCOPED_HANDLE_HEADER = "X-Projecta-Scoped-Handle"
SCOPED_CATALOG_REVISION_HEADER = "X-Projecta-Scoped-Catalog-Revision"

# Client-supplied trusted-context and scope headers. In experience mode the
# middleware removes every one of these before establishing server-owned
# values, so a browser or a forged header cannot choose actor, project, or
# scope authority.
CLIENT_CONTEXT_HEADERS: tuple[bytes, ...] = (
    b"x-projecta-project-id",
    b"x-projecta-actor-id",
    b"x-projecta-context-secret",
    b"x-projecta-selection-handle",
    b"x-projecta-selection-revision",
    b"x-projecta-scoped-handle",
    b"x-projecta-scoped-catalog-revision",
)

_HANDLE_MIN_LENGTH = 8
_HANDLE_MAX_LENGTH = 96
_REVISION_MIN_LENGTH = 8
_REVISION_MAX_LENGTH = 128


def _equal(left: str, right: str) -> bool:
    """Constant-time equality that never raises on non-ASCII header values."""

    return compare_digest(left.encode("utf-8"), right.encode("utf-8"))


@dataclass(frozen=True, slots=True)
class ScopedProjectScope:
    """One project resolved from a request-local intent against the catalog."""

    project_id: str
    handle: str
    catalog_revision: str


class ScopedIntentProblem(Exception):
    """Finite, safe refusal of a request-local scope intent."""

    def __init__(self, status_code: int, code: str, title: str, detail: str) -> None:
        super().__init__(detail)
        self.status_code = status_code
        self.code = code
        self.title = title
        self.detail = detail


def _stale() -> ScopedIntentProblem:
    return ScopedIntentProblem(
        409,
        "PROJECT_SCOPE_STALE",
        "Project scope is not current",
        "Refresh the project catalog and retry with a current project scope.",
    )


def _catalog_unavailable() -> ScopedIntentProblem:
    return ScopedIntentProblem(
        503,
        "PROJECT_CATALOG_UNAVAILABLE",
        "Project catalog unavailable",
        "The authorized project catalog is temporarily unavailable.",
    )


def resolve_scoped_intent(
    handle: str | None, revision: str | None, catalog_raw: str
) -> ScopedProjectScope | None:
    """Resolve one request-local intent, or return ``None`` when absent.

    Both headers must be present together. A resolved scope proves the
    handle belongs to the current catalog and the revision is the current
    catalog revision; every other combination raises a finite problem.
    """

    if handle is None and revision is None:
        return None
    if (
        handle is None
        or revision is None
        or not _HANDLE_MIN_LENGTH <= len(handle) <= _HANDLE_MAX_LENGTH
        or not _REVISION_MIN_LENGTH <= len(revision) <= _REVISION_MAX_LENGTH
    ):
        raise _stale()
    try:
        project_ids = configured_project_ids(catalog_raw)
    except ValueError as error:
        raise _catalog_unavailable() from error
    current_revision = catalog_revision(project_ids)
    if not _equal(revision, current_revision):
        raise _stale()
    for project_id in project_ids:
        if _equal(handle, opaque_project_handle(project_id)):
            return ScopedProjectScope(
                project_id=project_id,
                handle=handle,
                catalog_revision=current_revision,
            )
    raise _stale()


def headless_scope_matches(
    handle: str | None, revision: str | None, project_id: str, catalog_raw: str
) -> bool:
    """Check a scoped intent against an already-trusted headless project.

    The headless guard itself is unchanged (the trusted secret still
    establishes the context); this only requires a present intent to agree
    with the trusted project and the current catalog revision.
    """

    if handle is None and revision is None:
        return True
    if handle is None or revision is None:
        return False
    try:
        project_ids = configured_project_ids(catalog_raw)
    except ValueError:
        return False
    return bool(
        _equal(handle, opaque_project_handle(project_id))
        and _equal(revision, catalog_revision(project_ids))
    )


def scoped_problem_response(
    correlation: CorrelationContext, problem: ScopedIntentProblem
) -> JSONResponse:
    """Build the public problem envelope for a refused scoped intent."""

    return JSONResponse(
        status_code=problem.status_code,
        content={
            "type": f"https://w3id.org/projecta/problems/{problem.code.lower()}",
            "title": problem.title,
            "status": problem.status_code,
            "code": problem.code,
            "detail": problem.detail,
            "requestId": correlation.request_id,
        },
        headers={
            "X-Request-Id": correlation.request_id,
            "X-Operation-Id": correlation.operation_id,
        },
        media_type="application/problem+json",
    )
