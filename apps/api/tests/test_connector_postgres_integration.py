"""PostgreSQL lifecycle, idempotency, concurrency, and rollback evidence."""

from __future__ import annotations

import os
from collections.abc import Iterator
from concurrent.futures import ThreadPoolExecutor
from datetime import UTC, datetime, timedelta
from hashlib import sha256
from pathlib import Path
from urllib.parse import urlsplit
from uuid import uuid4

import anyio
import httpx
import pytest
from sqlalchemy import select

from projecta_api.config import Settings
from projecta_api.connectors.authorization import (
    ConnectorPolicy,
    DeterministicTestPrincipalAdapter,
)
from projecta_api.connectors.contracts import CanonicalEvent
from projecta_api.connectors.github_public_issues import (
    GitHubPublicIssuesAdapter,
    GitHubPublicIssuesHttpTransport,
    GitHubPublicIssuesInstallationConfig,
)
from projecta_api.connectors.github_public_issues_setup import (
    GitHubPublicIssuesSetupError,
    PostgresGitHubPublicIssuesSetupRegistry,
)
from projecta_api.connectors.orchestration import ConnectorSyncOrchestrator, SyncCommand
from projecta_api.connectors.registry import ConnectorRegistry
from projecta_api.connectors.teams_setup import (
    PostgresTeamsSetupRegistry,
    TeamsSetupError,
)
from projecta_api.context import TrustedActorContext
from projecta_api.evidence.local import LocalEvidenceStore
from projecta_api.evidence.ports import EvidenceReceipt
from projecta_api.operational import IdempotencyConflict
from projecta_api.operational.database import ConnectorDatabase
from projecta_api.operational.repository import PostgresConnectorRepository
from projecta_api.operational.schema import (
    GitHubPublicIssuesSetupHandle,
    TeamsSetupHandle,
)

GITHUB_FIXTURE_ROOT = (
    Path(__file__).resolve().parents[3] / "evaluation/sprint-11/github-public-issues"
)

pytestmark = pytest.mark.postgres_integration


@pytest.fixture()
def repository(native_database: ConnectorDatabase) -> PostgresConnectorRepository:
    return PostgresConnectorRepository(native_database)


@pytest.fixture()
def native_database() -> Iterator[ConnectorDatabase]:
    database_name = os.getenv("PROJECTA_NATIVE_SYSTEM_DATABASE_NAME")
    if database_name is None:
        pytest.skip("native PostgreSQL acceptance owns the isolated database")
    suffix = database_name.removeprefix("projecta_native_")
    if len(suffix) != 32 or any(char not in "0123456789abcdef" for char in suffix):
        pytest.fail("native acceptance database name is not runner-owned")
    settings = Settings(_env_file=None)
    parsed_url = urlsplit(settings.connector_sync_database_url())
    if parsed_url.hostname not in {"localhost", "127.0.0.1", "::1"}:
        pytest.fail("native acceptance must connect to loopback PostgreSQL")
    if parsed_url.path != f"/{database_name}":
        pytest.fail("native acceptance must connect only to its owned database")
    database = ConnectorDatabase(settings)
    try:
        database.check_ready()
        yield database
    finally:
        database.dispose()


def test_claim_completion_replay_conflict_and_cursor_rollback(
    repository: PostgresConnectorRepository,
) -> None:
    project = "integration-" + uuid4().hex[:12]
    installation = "install-" + uuid4().hex[:12]
    repository.upsert_installation(
        project_id=project,
        installation_id=installation,
        connector_type="json-mock",
        capability_snapshot={"pull": True},
        secret_reference=None,
        enabled=True,
        expected_revision=None,
    )
    event = "event-" + uuid4().hex
    body_hash = "a" * 64

    def claim() -> str:
        return repository.claim_event(
            project_id=project,
            installation_id=installation,
            event_id=event,
            body_hash=body_hash,
            content_reference="ev_test",
        ).outcome

    with ThreadPoolExecutor(max_workers=2) as pool:
        outcomes = sorted(pool.map(lambda _: claim(), range(2)))
    assert outcomes == ["in_progress", "new"]

    cursor = repository.complete_event(
        project_id=project,
        installation_id=installation,
        event_id=event,
        body_hash=body_hash,
        outcome="accepted",
        checkpoint="opaque-1",
        expected_cursor_revision=0,
    )
    assert cursor is not None and cursor.revision == 1
    assert (
        repository.claim_event(
            project_id=project,
            installation_id=installation,
            event_id=event,
            body_hash=body_hash,
            content_reference="ignored-on-replay",
        ).outcome
        == "replayed"
    )
    with pytest.raises(IdempotencyConflict):
        repository.claim_event(
            project_id=project,
            installation_id=installation,
            event_id=event,
            body_hash="b" * 64,
            content_reference="ev_conflict",
        )

    other_project = "integration-other-" + uuid4().hex[:12]
    other_installation = "install-other-" + uuid4().hex[:12]
    repository.upsert_installation(
        project_id=other_project,
        installation_id=other_installation,
        connector_type="json-mock",
        capability_snapshot={"capabilities": ["inbound-import"]},
        secret_reference=None,
        enabled=True,
        expected_revision=None,
    )
    assert (
        repository.claim_event(
            project_id=other_project,
            installation_id=other_installation,
            event_id=event,
            body_hash=body_hash,
            content_reference="ev_other_scope",
        ).outcome
        == "new"
    )

    failed_event = "event-" + uuid4().hex
    repository.claim_event(
        project_id=project,
        installation_id=installation,
        event_id=failed_event,
        body_hash="c" * 64,
        content_reference="ev_failed",
    )
    failed_cursor = repository.complete_event(
        project_id=project,
        installation_id=installation,
        event_id=failed_event,
        body_hash="c" * 64,
        outcome="failed",
        checkpoint="must-not-advance",
        expected_cursor_revision=1,
    )
    assert failed_cursor is not None and failed_cursor.revision == 1


def test_run_terminal_outcome_retry_lineage_dead_letter_and_audit(
    repository: PostgresConnectorRepository,
) -> None:
    project = "integration-" + uuid4().hex[:12]
    installation = "install-" + uuid4().hex[:12]
    repository.upsert_installation(
        project_id=project,
        installation_id=installation,
        connector_type="json-mock",
        capability_snapshot={"pull": True},
        secret_reference="secret-ref-only",
        enabled=True,
        expected_revision=None,
        audit_operation="installation.create",
        actor_reference="actor-safe",
        correlation_id="corr-install",
    )
    run_id = "run-" + uuid4().hex
    run = repository.start_run(
        project_id=project,
        installation_id=installation,
        run_id=run_id,
        idempotency_key="operation-" + uuid4().hex,
    )
    finished = repository.finish_run(
        project_id=project,
        installation_id=installation,
        run_id=run.run_id,
        outcome="failed",
        failure_code="EVIDENCE_UNAVAILABLE",
        failure_detail="bounded safe failure",
        event_count=3,
        replay_count=1,
    )
    assert finished.terminal_outcome == "failed"
    assert finished.event_count == 3
    assert finished.replay_count == 1
    assert (
        repository.finish_run(
            project_id=project,
            installation_id=installation,
            run_id=run.run_id,
            outcome="accepted",
        ).terminal_outcome
        == "failed"
    )
    dead_letter_id = repository.record_dead_letter(
        project_id=project,
        installation_id=installation,
        run_id=run.run_id,
        failure_code="EVIDENCE_UNAVAILABLE",
        sanitized_detail="bounded safe failure",
    )
    assert dead_letter_id > 0
    repository.record_audit(
        project_id=project,
        installation_id=installation,
        operation="run",
        outcome="failed",
        actor_reference="actor-safe",
        correlation_id="corr-safe",
        revision=1,
    )
    assert repository.list_audit(project, limit=500)[0]["correlationId"] == "corr-safe"
    assert any(
        row["correlationId"] == "corr-install" for row in repository.list_audit(project, limit=500)
    )


def test_postgres_setup_registries_bind_scope_consume_once_and_store_only_digests(
    native_database: ConnectorDatabase,
) -> None:
    teams = PostgresTeamsSetupRegistry(native_database)
    teams_handle = teams.issue(
        "project-a",
        "teams-installation",
        {
            "tenantId": "tenant-fixture",
            "teamId": "team-fixture",
            "channelId": "channel-fixture",
            "secretReference": "secret_ref_fixture",
        },
    )
    with pytest.raises(TeamsSetupError, match="TEAMS_SETUP_INVALID"):
        teams.consume(teams_handle, "project-b")
    teams_record = teams.consume(teams_handle, "project-a")
    assert teams_record.installation_id == "teams-installation"
    with pytest.raises(TeamsSetupError, match="TEAMS_SETUP_INVALID"):
        teams.consume(teams_handle, "project-a")

    github = PostgresGitHubPublicIssuesSetupRegistry(native_database)
    github_config = GitHubPublicIssuesInstallationConfig(
        owner="example-owner",
        repository="example-repo",
    )
    github_handle = github.issue(
        "project-a",
        "operator-a",
        "github-installation",
        github_config,
        expected_revision=2,
    )
    with pytest.raises(GitHubPublicIssuesSetupError, match="GITHUB_SETUP_INVALID"):
        github.consume(github_handle, "project-a", "operator-b", 2)
    github_record = github.consume(github_handle, "project-a", "operator-a", 2)
    assert github_record.installation_id == "github-installation"
    with pytest.raises(GitHubPublicIssuesSetupError, match="GITHUB_SETUP_INVALID"):
        github.consume(github_handle, "project-a", "operator-a", 2)

    with native_database.connection() as connection:
        teams_row = connection.execute(
            select(
                TeamsSetupHandle.setup_hash,
                TeamsSetupHandle.provider_config,
                TeamsSetupHandle.consumed_at,
            ).where(TeamsSetupHandle.setup_hash == sha256(teams_handle.encode()).hexdigest())
        ).one()
        github_row = connection.execute(
            select(
                GitHubPublicIssuesSetupHandle.setup_hash,
                GitHubPublicIssuesSetupHandle.provider_config,
                GitHubPublicIssuesSetupHandle.consumed_at,
            ).where(
                GitHubPublicIssuesSetupHandle.setup_hash
                == sha256(github_handle.encode()).hexdigest()
            )
        ).one()

    assert teams_row.setup_hash == sha256(teams_handle.encode()).hexdigest()
    assert github_row.setup_hash == sha256(github_handle.encode()).hexdigest()
    assert teams_row.consumed_at is not None
    assert github_row.consumed_at is not None
    assert teams_handle not in repr(teams_row)
    assert github_handle not in repr(github_row)
    assert "token" not in str(github_row.provider_config).casefold()


@pytest.mark.asyncio
async def test_github_sanitized_fixture_replays_through_postgres_without_provider_calls(
    native_database: ConnectorDatabase,
    tmp_path: Path,
) -> None:
    fixture_root = anyio.Path(GITHUB_FIXTURE_ROOT)
    issues = await (fixture_root / "issues-page-1.json").read_bytes()
    comments = await (fixture_root / "comments-page-1.json").read_bytes()
    requests: list[httpx.Request] = []

    async def fixture_response(request: httpx.Request) -> httpx.Response:
        requests.append(request)
        body = comments if request.url.path.endswith("/issues/comments") else issues
        return httpx.Response(
            200,
            headers={"X-RateLimit-Remaining": "10"},
            content=body,
        )

    transport = GitHubPublicIssuesHttpTransport(
        http_transport=httpx.MockTransport(fixture_response)
    )
    repository = PostgresConnectorRepository(native_database)
    config = GitHubPublicIssuesInstallationConfig(
        owner="example-owner",
        repository="example-repo",
    )
    repository.upsert_installation(
        project_id="project-a",
        installation_id="github-installation",
        connector_type="github-public-issues",
        capability_snapshot={
            "capabilities": ["inbound-import"],
            "fixtureReference": "fixture://github-public-issues/github-installation",
            "providerConfig": config.model_dump(mode="json", by_alias=True),
        },
        secret_reference=None,
        enabled=True,
        expected_revision=None,
    )
    registry = ConnectorRegistry()
    registry.register(GitHubPublicIssuesAdapter(transport))
    policy = ConnectorPolicy(
        DeterministicTestPrincipalAdapter(
            actor_id="acceptance-operator",
            allowed_projects=("project-a",),
            admin=True,
        ),
        repository,
        repository,
    )

    class SourceSink:
        def __init__(self) -> None:
            self.event_ids: list[str] = []

        async def commit_source(
            self,
            event: CanonicalEvent,
            evidence: EvidenceReceipt,
        ) -> None:
            self.event_ids.append(event.event_id)

    source = SourceSink()
    orchestrator = ConnectorSyncOrchestrator(
        repository,
        policy,
        registry,
        LocalEvidenceStore(tmp_path),
        source,
    )
    context = TrustedActorContext("acceptance-operator", "fixture-request", "fixture-operation")
    command = SyncCommand(
        projectId="project-a",
        installationId="github-installation",
        expectedInstallationRevision=1,
        idempotencyKey="github-public-fixture-replay",
        runId="run-" + uuid4().hex,
        deadline=datetime.now(UTC) + timedelta(seconds=30),
        capability="inbound-import",
    )

    try:
        first = await orchestrator.run(context, command)
        replay = await orchestrator.run(context, command)
    finally:
        await transport.aclose()

    cursor = repository.get_cursor("project-a", "github-installation")
    assert first.outcome == "succeeded"
    assert first.event_count == 2
    assert replay.outcome == "replayed"
    assert replay.event_count == first.event_count
    assert len(source.event_ids) == 2
    assert len(requests) == 2
    assert all(request.url.host == "api.github.com" for request in requests)
    assert all("authorization" not in request.headers for request in requests)
    assert cursor is not None and cursor.revision == 1
