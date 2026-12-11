"""Request-local scoped project intent at the local API boundary.

A scoped caller declares one project per request with an opaque catalog
handle plus the catalog revision it was read from. The server resolves the
intent for the server-established actor, binds that project to the request,
and never touches the stored Desktop selection. Invalid intents fail closed
before any route side effect.
"""

import asyncio
from datetime import UTC, datetime
from pathlib import Path

from httpx import ASGITransport, AsyncClient

from projecta_api.config import Settings
from projecta_api.context import TrustedActorContext, TrustedRequestContext
from projecta_api.main import create_app
from projecta_api.models import CaptureRequest, CaptureResponse
from projecta_api.project_workspace import catalog_revision, opaque_project_handle

ACTOR = "actor-1"
ALPHA = "alpha"
BETA = "beta"
CATALOG = "beta,alpha"
REVISION = catalog_revision((ALPHA, BETA))


class EchoCore:
    """Finite Semantic Core fake that echoes the bound project per request."""

    def __init__(self) -> None:
        self.seen: list[tuple[str, str]] = []

    async def project_catalog(
        self, context: TrustedActorContext, project_ids: list[str], limit: int = 100
    ) -> object:
        assert context.actor_id == ACTOR
        return {
            "catalogRevision": catalog_revision(tuple(sorted(project_ids))),
            "projects": [
                {
                    "projectId": project_id,
                    "name": project_id.title(),
                    "summary": None,
                    "status": "active",
                    "counts": {
                        "requirements": 1,
                        "tasks": 0,
                        "questions": 0,
                        "risks": 0,
                        "notes": 1,
                        "candidates": 0,
                    },
                    "lastActivityAt": None,
                    "health": "fresh",
                    "freshnessState": "current",
                    "freshnessRevision": "projection-1",
                }
                for project_id in project_ids[:limit]
            ],
        }

    async def request(
        self,
        context: TrustedRequestContext,
        method: str,
        path: str,
        body: object | None = None,
        key: str | None = None,
    ) -> object:
        await asyncio.sleep(0)
        self.seen.append((path, context.project_id))
        if path.startswith("/v1/retrieval/"):
            return {
                "items": [
                    {
                        "id": f"req-{context.project_id}",
                        "type": "Requirement",
                        "label": f"Requirement-{context.project_id}",
                        "status": "asserted",
                        "citation": {
                            "id": f"cite-{context.project_id}",
                            "sourceId": "note-1",
                            "evidenceText": "Use MFA",
                            "startOffset": 0,
                            "endOffset": 7,
                        },
                    }
                ],
                "meta": {"sourceRevision": "r1", "asOf": "2026-08-04T00:00:00Z"},
            }
        return {
            "project": {
                "projectId": context.project_id,
                "name": context.project_id.title(),
                "summary": None,
                "status": "active",
                "counts": {
                    "requirements": 1,
                    "tasks": 0,
                    "questions": 0,
                    "risks": 0,
                    "notes": 1,
                    "candidates": 0,
                },
                "lastActivityAt": None,
                "health": "fresh",
                "freshnessState": "current",
                "freshnessRevision": "projection-1",
            },
            "currentRequirements": [],
            "openQuestions": [],
            "tasks": [],
            "blockers": [],
            "risks": [],
            "recentNotes": [],
            "pendingCandidates": [],
            "evidenceCoverage": {"covered": 0, "total": 1},
        }

    async def capture(
        self, context: TrustedRequestContext, key: str, request: CaptureRequest
    ) -> CaptureResponse:
        await asyncio.sleep(0)
        self.seen.append(("/v1/quick-notes", context.project_id))
        return CaptureResponse.model_validate(
            {
                "requestId": context.request_id,
                "note": {
                    "id": f"note-{context.project_id}",
                    "recordedAt": datetime(2026, 7, 31, tzinfo=UTC),
                },
                "candidates": [],
            }
        )

    async def readiness(self) -> bool:
        return True


def _settings(tmp_path: Path, *, mode: str = "experience") -> Settings:
    return Settings(
        _env_file=None,
        trusted_context_secret="server-secret",
        runtime_mode=mode,  # type: ignore[arg-type]
        experience_actor_id=ACTOR,
        experience_project_catalog=CATALOG,
        operational_database_path=str(tmp_path / "operational.sqlite3"),
        evidence_root=tmp_path / "evidence",
        PROJECTA_LLM_TYPE="openai-response",
        PROJECTA_LLM_BASE_URL="https://provider.example",
        PROJECTA_LLM_API_KEY="test-key",
        PROJECTA_LLM_MODEL="test-model",
    )


def _handle(project_id: str) -> str:
    return opaque_project_handle(project_id)


def _scoped(project_id: str, revision: str = REVISION) -> dict[str, str]:
    return {
        "X-Projecta-Scoped-Handle": _handle(project_id),
        "X-Projecta-Scoped-Catalog-Revision": revision,
    }


def _client(app: object) -> AsyncClient:
    return AsyncClient(transport=ASGITransport(app=app), base_url="http://testserver")  # type: ignore[arg-type]


async def _select(app: object, client: AsyncClient, project_id: str) -> None:
    catalog = await client.get("/v1/projects")
    assert catalog.status_code == 200
    selected = await client.post(
        "/v1/projects/selection",
        json={
            "handle": _handle(project_id),
            "catalogRevision": catalog.json()["catalogRevision"],
        },
    )
    assert selected.status_code == 200
    assert app.state.project_selection_repository.get(ACTOR).project_id == project_id  # type: ignore[attr-defined]


async def test_scoped_calls_bind_each_project_without_touching_desktop_selection(
    tmp_path: Path,
) -> None:
    core = EchoCore()
    app = create_app(settings=_settings(tmp_path), semantic_client=core)  # type: ignore[arg-type]
    async with _client(app) as client:
        await _select(app, client, ALPHA)

        beta_overview = await client.get(
            f"/v1/projects/{_handle(BETA)}/overview", headers=_scoped(BETA)
        )
        assert beta_overview.status_code == 200
        assert beta_overview.json()["name"] == "Beta"

        alpha_overview = await client.get(
            f"/v1/projects/{_handle(ALPHA)}/overview", headers=_scoped(ALPHA)
        )
        assert alpha_overview.status_code == 200
        assert alpha_overview.json()["name"] == "Alpha"

        beta_answer = await client.post(
            "/v1/project-context/answers",
            headers=_scoped(BETA),
            json={"question": "What are the current requirements?", "limit": 10},
        )
        assert beta_answer.status_code == 200
        assert f"Requirement-{BETA}" in beta_answer.text

        alpha_capture = await client.post(
            "/v1/quick-notes",
            headers=_scoped(ALPHA) | {"Idempotency-Key": "scope-capture-a"},
            json={
                "rawText": "A",
                "segments": [{"type": "task", "startOffset": 0, "endOffset": 1, "text": "A"}],
            },
        )
        assert alpha_capture.status_code == 201
        assert f"note-{ALPHA}" in alpha_capture.text

        # The stored Desktop selection still names alpha and unscoped calls
        # keep using it; scoped calls never rewrote it.
        stored = app.state.project_selection_repository.get(ACTOR)  # type: ignore[attr-defined]
        assert stored.project_id == ALPHA
        assert stored.catalog_revision == REVISION
        unscoped = await client.get(f"/v1/projects/{_handle(ALPHA)}/overview")
        assert unscoped.status_code == 200
        assert unscoped.json()["name"] == "Alpha"
        wrong_unscoped = await client.get(f"/v1/projects/{_handle(BETA)}/overview")
        assert wrong_unscoped.status_code == 404


async def test_concurrent_scoped_calls_keep_project_binding(tmp_path: Path) -> None:
    core = EchoCore()
    app = create_app(settings=_settings(tmp_path), semantic_client=core)  # type: ignore[arg-type]
    async with _client(app) as client:
        await _select(app, client, ALPHA)
        core.seen.clear()

        async def overview(project_id: str) -> tuple[str, str]:
            response = await client.get(
                f"/v1/projects/{_handle(project_id)}/overview", headers=_scoped(project_id)
            )
            assert response.status_code == 200
            return project_id, response.json()["name"]

        async def answer(project_id: str) -> tuple[str, str]:
            response = await client.post(
                "/v1/project-context/answers",
                headers=_scoped(project_id),
                json={"question": "What are the current requirements?", "limit": 10},
            )
            assert response.status_code == 200
            return project_id, f"Requirement-{project_id}"

        async def capture(project_id: str, index: int) -> tuple[str, str]:
            response = await client.post(
                "/v1/quick-notes",
                headers=_scoped(project_id) | {"Idempotency-Key": f"conc-{index}"},
                json={
                    "rawText": "A",
                    "segments": [{"type": "task", "startOffset": 0, "endOffset": 1, "text": "A"}],
                },
            )
            assert response.status_code == 201
            return project_id, f"note-{project_id}"

        jobs: list[asyncio.Task[tuple[str, str]]] = []
        expected: list[tuple[str, str]] = []
        for index in range(12):
            for project_id in (ALPHA, BETA):
                jobs.append(asyncio.create_task(overview(project_id)))
                expected.append((project_id, project_id.title()))
                jobs.append(asyncio.create_task(answer(project_id)))
                expected.append((project_id, f"Requirement-{project_id}"))
                jobs.append(asyncio.create_task(capture(project_id, index * 2 + len(jobs) % 2)))
                expected.append((project_id, f"note-{project_id}"))
        results = await asyncio.gather(*jobs)
        assert results == expected
        assert app.state.project_selection_repository.get(ACTOR).project_id == ALPHA  # type: ignore[attr-defined]


async def test_scoped_mutation_fences_stay_inside_their_project(tmp_path: Path) -> None:
    core = EchoCore()
    app = create_app(settings=_settings(tmp_path), semantic_client=core)  # type: ignore[arg-type]
    body = {"title": "One", "items": [{"itemType": "task", "content": "A"}]}
    async with _client(app) as client:
        await _select(app, client, ALPHA)

        created = await client.post(
            f"/v1/projects/{_handle(ALPHA)}/notes/drafts",
            headers=_scoped(ALPHA) | {"Idempotency-Key": "draft-scope-1"},
            json=body,
        )
        assert created.status_code == 201
        draft_handle = created.json()["draftHandle"]

        replay = await client.post(
            f"/v1/projects/{_handle(ALPHA)}/notes/drafts",
            headers=_scoped(ALPHA) | {"Idempotency-Key": "draft-scope-1"},
            json=body,
        )
        assert replay.status_code == 200
        assert replay.json()["draftHandle"] == draft_handle

        cross_read = await client.get(
            f"/v1/projects/{_handle(BETA)}/notes/drafts/{draft_handle}",
            headers=_scoped(BETA),
        )
        assert cross_read.status_code == 404

        updated = await client.put(
            f"/v1/projects/{_handle(ALPHA)}/notes/drafts/{draft_handle}",
            headers=_scoped(ALPHA) | {"If-Match": "1"},
            json={"title": "Two", "items": [{"itemType": "task", "content": "B"}]},
        )
        assert updated.status_code == 200
        assert updated.json()["revision"] == 2

        stale_update = await client.put(
            f"/v1/projects/{_handle(ALPHA)}/notes/drafts/{draft_handle}",
            headers=_scoped(ALPHA) | {"If-Match": "1"},
            json=body,
        )
        assert stale_update.status_code == 409
        assert stale_update.json()["code"] == "NOTE_DRAFT_CONFLICT"

        reused_key = await client.post(
            f"/v1/projects/{_handle(ALPHA)}/notes/drafts",
            headers=_scoped(ALPHA) | {"Idempotency-Key": "draft-scope-1"},
            json={"title": "Different", "items": []},
        )
        assert reused_key.status_code == 409
        assert reused_key.json()["code"] == "IDEMPOTENCY_KEY_REUSED"

        other_project = await client.post(
            f"/v1/projects/{_handle(BETA)}/notes/drafts",
            headers=_scoped(BETA) | {"Idempotency-Key": "draft-scope-1"},
            json=body,
        )
        assert other_project.status_code == 201
        assert other_project.json()["draftHandle"] != draft_handle


async def test_invalid_scoped_intents_fail_closed_without_side_effects(
    tmp_path: Path,
) -> None:
    core = EchoCore()
    settings = _settings(tmp_path)
    app = create_app(settings=settings, semantic_client=core)  # type: ignore[arg-type]
    async with _client(app) as client:
        await _select(app, client, ALPHA)
        seen_before = list(core.seen)

        invalid: list[dict[str, str]] = [
            _scoped("gamma"),
            _scoped(ALPHA, revision="catalog-r-" + "0" * 40),
            {"X-Projecta-Scoped-Handle": _handle(ALPHA)},
            {"X-Projecta-Scoped-Catalog-Revision": REVISION},
            {"X-Projecta-Scoped-Handle": "short", "X-Projecta-Scoped-Catalog-Revision": REVISION},
            _scoped(ALPHA, revision=""),
        ]
        for headers in invalid:
            refused = await client.get(f"/v1/projects/{_handle(ALPHA)}/overview", headers=headers)
            assert refused.status_code == 409, headers
            assert refused.json()["code"] == "PROJECT_SCOPE_STALE"

        # Raw latin-1 bytes (0xE9) decoded by the server as non-ASCII text:
        # malformed intent, still the finite 409 stale problem, never a 500.
        latin1_cases = [
            [
                (b"x-projecta-scoped-handle", (_handle(ALPHA) + "é").encode("latin-1")),
                (b"x-projecta-scoped-catalog-revision", REVISION.encode("ascii")),
            ],
            [
                (b"x-projecta-scoped-handle", _handle(ALPHA).encode("ascii")),
                (b"x-projecta-scoped-catalog-revision", (REVISION + "é").encode("latin-1")),
            ],
        ]
        for raw_headers in latin1_cases:
            refused = await client.get(
                f"/v1/projects/{_handle(ALPHA)}/overview", headers=raw_headers
            )
            assert refused.status_code == 409, raw_headers
            assert refused.json()["code"] == "PROJECT_SCOPE_STALE"

        refused_selection = await client.post(
            "/v1/projects/selection",
            headers=_scoped("gamma"),
            json={"handle": _handle(BETA), "catalogRevision": REVISION},
        )
        assert refused_selection.status_code == 409
        assert refused_selection.json()["code"] == "PROJECT_SCOPE_STALE"

        refused_catalog = await client.get("/v1/projects", headers=_scoped("gamma"))
        assert refused_catalog.status_code == 409

        assert core.seen == seen_before
        stored = app.state.project_selection_repository.get(ACTOR)  # type: ignore[attr-defined]
        assert stored.project_id == ALPHA
        still_ok = await client.get(f"/v1/projects/{_handle(ALPHA)}/overview")
        assert still_ok.status_code == 200

        # A catalog generation change invalidates the intent, while the
        # stored selection row is left untouched by the scoped path.
        settings.experience_project_catalog = "alpha"
        shrunk = await client.get(f"/v1/projects/{_handle(BETA)}/overview", headers=_scoped(BETA))
        assert shrunk.status_code == 409
        assert shrunk.json()["code"] == "PROJECT_SCOPE_STALE"
        assert app.state.project_selection_repository.get(ACTOR) is not None  # type: ignore[attr-defined]


async def test_scoped_path_handle_mismatch_never_reaches_core(tmp_path: Path) -> None:
    core = EchoCore()
    app = create_app(settings=_settings(tmp_path), semantic_client=core)  # type: ignore[arg-type]
    async with _client(app) as client:
        await _select(app, client, ALPHA)
        seen_before = list(core.seen)
        mismatch = await client.get(
            f"/v1/projects/{_handle(BETA)}/overview", headers=_scoped(ALPHA)
        )
        assert mismatch.status_code == 404
        assert mismatch.json()["code"] == "PROJECT_NOT_FOUND"
        assert core.seen == seen_before


async def test_forged_trusted_headers_cannot_override_scoped_scope(tmp_path: Path) -> None:
    core = EchoCore()
    app = create_app(settings=_settings(tmp_path), semantic_client=core)  # type: ignore[arg-type]
    async with _client(app) as client:
        await _select(app, client, ALPHA)
        forged = await client.get(
            f"/v1/projects/{_handle(BETA)}/overview",
            headers=_scoped(BETA)
            | {
                "X-Projecta-Project-Id": ALPHA,
                "X-Projecta-Actor-Id": "attacker",
                "X-Projecta-Context-Secret": "attacker-secret",
                "X-Projecta-Selection-Handle": _handle(ALPHA),
                "X-Projecta-Selection-Revision": "selection-r-forged",
            },
        )
        assert forged.status_code == 200
        assert forged.json()["name"] == "Beta"
        assert app.state.project_selection_repository.get("attacker") is None  # type: ignore[attr-defined]


async def test_headless_guard_unchanged_and_scoped_intent_must_agree(
    tmp_path: Path,
) -> None:
    core = EchoCore()
    app = create_app(settings=_settings(tmp_path, mode="headless"), semantic_client=core)  # type: ignore[arg-type]
    trusted = {
        "X-Projecta-Project-Id": BETA,
        "X-Projecta-Actor-Id": ACTOR,
        "X-Projecta-Context-Secret": "server-secret",
        "X-Request-Id": "req-headless-1",
        "X-Projecta-Selection-Handle": _handle(BETA),
    }
    async with _client(app) as client:
        legacy = await client.get(f"/v1/projects/{_handle(BETA)}/overview", headers=trusted)
        assert legacy.status_code == 200
        assert legacy.json()["name"] == "Beta"

        scoped = await client.get(
            f"/v1/projects/{_handle(BETA)}/overview", headers=trusted | _scoped(BETA)
        )
        assert scoped.status_code == 200

        mismatched = await client.get(
            f"/v1/projects/{_handle(BETA)}/overview", headers=trusted | _scoped(ALPHA)
        )
        assert mismatched.status_code == 409

        unauthenticated = await client.get(
            f"/v1/projects/{_handle(BETA)}/overview",
            headers={
                "X-Projecta-Project-Id": BETA,
                "X-Projecta-Actor-Id": ACTOR,
                "X-Request-Id": "req-headless-2",
                **_scoped(BETA),
            },
        )
        assert unauthenticated.status_code == 401

        latin1 = await client.get(
            f"/v1/projects/{_handle(BETA)}/overview",
            headers=[
                (b"x-projecta-project-id", BETA.encode("ascii")),
                (b"x-projecta-actor-id", ACTOR.encode("ascii")),
                (b"x-projecta-context-secret", b"server-secret"),
                (b"x-request-id", b"req-headless-latin1"),
                (b"x-projecta-selection-handle", _handle(BETA).encode("ascii")),
                (b"x-projecta-scoped-handle", (_handle(BETA) + "é").encode("latin-1")),
                (b"x-projecta-scoped-catalog-revision", REVISION.encode("ascii")),
            ],
        )
        assert latin1.status_code == 409
