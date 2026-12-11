from __future__ import annotations

import json
import sys
import threading
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from types import SimpleNamespace

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import projecta_local as launcher
import projecta_runtime as runtime


RUNTIME_ID = "3c9fe23bc69b4be0a2c5cfa4859b074a"
PACKAGE_VERSION = "1.0.1"

def _paths(tmp_path: Path) -> SimpleNamespace:
    data_root = tmp_path / "data"
    package_root = tmp_path / "package"
    data_root.mkdir()
    package_root.mkdir()
    state = data_root / "state"
    state.mkdir()
    return SimpleNamespace(
        data_root=data_root,
        package_root=package_root,
        lock_file=state / "runtime.lock",
        status_file=state / "runtime.json",
    )


def _status(paths: SimpleNamespace, **overrides: object) -> dict[str, object]:
    return {
        "formatVersion": 1,
        "controlProtocol": runtime.CONTROL_PROTOCOL,
        "packageVersion": PACKAGE_VERSION,
        "dataRoot": str(paths.data_root),
        "packageRoot": str(paths.package_root),
        "runtimeId": RUNTIME_ID,
        "managerPid": 42,
        "managerStartTime": 1234,
        "state": "ready",
        "url": "http://127.0.0.1:18732/",
        "services": {"api": "running"},
        **overrides,
    }


def _verified_discovery(
    monkeypatch: pytest.MonkeyPatch,
    paths: SimpleNamespace,
    state: str = "ready",
    *,
    ready_id: str | None = RUNTIME_ID,
) -> runtime.Discovery:
    monkeypatch.setattr(runtime, "lock_is_held", lambda _path: True)
    monkeypatch.setattr(
        runtime,
        "read_status_document",
        lambda _paths: _status(paths, state=state),
    )
    monkeypatch.setattr(runtime, "manager_process_matches", lambda *_args, **_kwargs: True)
    monkeypatch.setattr(runtime, "_health_runtime_id", lambda *_args, **_kwargs: ready_id)
    return runtime.discover(paths, package_version=PACKAGE_VERSION)


def test_parse_identity_refuses_stale_and_mismatched_instance_facts(tmp_path: Path) -> None:
    paths = _paths(tmp_path)
    status = _status(paths)

    identity, error = runtime.parse_identity(
        {**status, "managerPid": 0},
        expected_data_root=paths.data_root,
        expected_package_root=paths.package_root,
        expected_package_version=PACKAGE_VERSION,
    )
    assert identity is None
    assert error == "RUNTIME_STATUS_INVALID"

    identity, error = runtime.parse_identity(
        {**status, "dataRoot": str(tmp_path / "foreign-data")},
        expected_data_root=paths.data_root,
        expected_package_root=paths.package_root,
        expected_package_version=PACKAGE_VERSION,
    )
    assert identity is None
    assert error == "RUNTIME_INSTANCE_MISMATCH"


def test_parse_identity_refuses_a_mismatched_package_root(tmp_path: Path) -> None:
    paths = _paths(tmp_path)
    identity, error = runtime.parse_identity(
        _status(paths, packageRoot=str(tmp_path / "foreign-package")),
        expected_data_root=paths.data_root,
        expected_package_root=paths.package_root,
        expected_package_version=PACKAGE_VERSION,
    )
    assert identity is None
    assert error == "RUNTIME_INSTANCE_MISMATCH"


def test_discovery_refuses_incompatible_protocol_or_package(tmp_path: Path) -> None:
    paths = _paths(tmp_path)
    for document in (
        _status(paths, controlProtocol=runtime.CONTROL_PROTOCOL + 1),
        _status(paths, packageVersion="9.9.9"),
    ):
        identity, error = runtime.parse_identity(
            document,
            expected_data_root=paths.data_root,
            expected_package_root=paths.package_root,
            expected_package_version=PACKAGE_VERSION,
        )
        assert identity is None
        assert error == "RUNTIME_PROTOCOL_INCOMPATIBLE"


def test_discovery_refuses_stale_manager_process_identity(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    paths = _paths(tmp_path)
    monkeypatch.setattr(runtime, "lock_is_held", lambda _path: True)
    monkeypatch.setattr(runtime, "read_status_document", lambda _paths: _status(paths))
    monkeypatch.setattr(runtime, "manager_process_matches", lambda *_args, **_kwargs: False)

    found = runtime.discover(paths, package_version=PACKAGE_VERSION)

    assert found.state == "unverified"
    assert found.code == "RUNTIME_IDENTITY_UNVERIFIED"


def test_discovery_treats_stale_status_as_stopped_without_process_probe(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    paths = _paths(tmp_path)
    monkeypatch.setattr(runtime, "lock_is_held", lambda _path: False)
    monkeypatch.setattr(runtime, "read_status_document", lambda _paths: _status(paths))
    monkeypatch.setattr(
        runtime,
        "manager_process_matches",
        lambda *_args, **_kwargs: pytest.fail("stale status must not prove ownership"),
    )

    found = runtime.discover(paths, package_version=PACKAGE_VERSION)

    assert found.state == "stopped"
    assert found.stale_status
    assert found.code == "RUNTIME_STATUS_STALE"


def test_undecidable_foreign_lock_refuses_start(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    paths = _paths(tmp_path)
    monkeypatch.setattr(runtime, "lock_is_held", lambda _path: None)
    monkeypatch.setattr(runtime, "read_status_document", lambda _paths: _status(paths))
    spawn_calls: list[None] = []

    found = runtime.discover(paths, package_version=PACKAGE_VERSION)
    assert found.state == "unverified"
    assert found.code == "RUNTIME_LOCK_UNVERIFIED"

    with pytest.raises(runtime.RuntimeControlError, match="RUNTIME_LOCK_UNVERIFIED"):
        runtime.start_detached(
            paths,
            package_version=PACKAGE_VERSION,
            discover_fn=lambda: found,
            spawn=lambda: spawn_calls.append(None),
        )
    assert spawn_calls == []


def test_discovery_attaches_to_ready_runtime_without_spawning(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    paths = _paths(tmp_path)
    found = _verified_discovery(monkeypatch, paths)
    spawn_calls: list[None] = []
    monkeypatch.setattr(runtime, "spawn_detached_supervisor", lambda **_kwargs: spawn_calls.append(None))

    outcome = runtime.start_detached(
        paths,
        package_version=PACKAGE_VERSION,
        discover_fn=lambda: found,
    )

    assert outcome.discovery.state == "ready"
    assert not outcome.spawned
    assert spawn_calls == []


def test_ready_port_with_another_runtime_id_is_degraded_and_never_attached(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    paths = _paths(tmp_path)
    found = _verified_discovery(monkeypatch, paths, ready_id="0" * 32)

    assert found.state == "degraded"
    assert found.code == "RUNTIME_READINESS_MISMATCH"
    assert found.identity is not None
    assert found.identity.state == "ready"


def test_discovery_preserves_starting_failed_and_shutdown_failed_states(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    paths = _paths(tmp_path)
    expected = {
        "starting": "starting",
        "failed": "failed",
        "shutdown-failed": "shutdown-failed",
    }
    for state, discovered_state in expected.items():
        found = _verified_discovery(monkeypatch, paths, state=state)
        assert found.state == discovered_state


def test_start_refuses_unverified_or_degraded_runtime_without_restarting(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    paths = _paths(tmp_path)
    identity = runtime.parse_identity(
        _status(paths),
        expected_data_root=paths.data_root,
        expected_package_root=paths.package_root,
        expected_package_version=PACKAGE_VERSION,
    )[0]
    assert identity is not None
    spawn_calls: list[None] = []
    for found in (
        runtime.Discovery("unverified", None, code="RUNTIME_INSTANCE_MISMATCH"),
        runtime.Discovery(
            "degraded",
            identity,
            code="RUNTIME_READINESS_MISMATCH",
            lock_held=True,
        ),
    ):
        with pytest.raises(runtime.RuntimeControlError):
            runtime.start_detached(
                paths,
                package_version=PACKAGE_VERSION,
                discover_fn=lambda found=found: found,
                spawn=lambda: spawn_calls.append(None),
                deadline=0,
            )
    assert spawn_calls == []

def test_concurrent_starters_share_one_published_supervisor(
    tmp_path: Path,
) -> None:
    paths = _paths(tmp_path)
    identity = runtime.parse_identity(
        _status(paths),
        expected_data_root=paths.data_root,
        expected_package_root=paths.package_root,
        expected_package_version=PACKAGE_VERSION,
    )[0]
    assert identity is not None
    lock = threading.Lock()
    state = "stopped"
    starting_observations = 0
    starting_seen = threading.Event()
    spawned = threading.Event()
    release_spawn = threading.Event()
    spawn_calls: list[None] = []

    def discover() -> runtime.Discovery:
        nonlocal starting_observations
        with lock:
            current = state
            if current == "starting":
                starting_observations += 1
                if starting_observations >= 2:
                    starting_seen.set()
        return runtime.Discovery(
            current,
            identity if current != "stopped" else None,
            lock_held=current != "stopped",
        )

    class RunningChild:
        def poll(self) -> None:
            return None

    child = RunningChild()

    def spawn() -> RunningChild:
        nonlocal state
        with lock:
            spawn_calls.append(None)
            state = "starting"
        spawned.set()
        assert release_spawn.wait(2)
        return child

    def start() -> runtime.StartOutcome:
        return runtime.start_detached(
            paths,
            package_version=PACKAGE_VERSION,
            discover_fn=discover,
            spawn=spawn,  # type: ignore[arg-type]
            deadline=2,
            poll_interval=0.001,
        )

    with ThreadPoolExecutor(max_workers=2) as executor:
        owner = executor.submit(start)
        assert spawned.wait(1)
        attacher = executor.submit(start)
        assert starting_seen.wait(1)
        with lock:
            state = "ready"
        release_spawn.set()
        owner_outcome = owner.result(timeout=2)
        attached_outcome = attacher.result(timeout=2)

    assert owner_outcome.spawned
    assert not attached_outcome.spawned
    assert owner_outcome.discovery.state == "ready"
    assert attached_outcome.discovery.state == "ready"
    assert spawn_calls == [None]




def test_detached_start_returns_after_ready_without_stopping_supervisor(tmp_path: Path) -> None:
    paths = _paths(tmp_path)
    stopped = runtime.Discovery("stopped", None)
    ready = runtime.Discovery("ready", None, lock_held=True)
    discoveries = iter((stopped, ready))

    class RunningChild:
        def poll(self) -> None:
            return None

    child = RunningChild()
    outcome = runtime.start_detached(
        paths,
        package_version=PACKAGE_VERSION,
        discover_fn=lambda: next(discoveries),
        spawn=lambda: child,  # type: ignore[arg-type]
        deadline=1,
        poll_interval=0,
        clock=iter((0.0, 0.1)).__next__,
        sleep=lambda _seconds: None,
    )

    assert outcome.discovery.state == "ready"
    assert outcome.spawned
    assert child.poll() is None


def test_status_json_is_finite_and_contains_no_filesystem_roots(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    paths = _paths(tmp_path)
    found = _verified_discovery(monkeypatch, paths)
    payload = runtime.status_payload(found)
    rendered = json.dumps(payload)

    assert payload["state"] == "ready"
    assert payload["runtimeId"] == RUNTIME_ID
    assert str(paths.data_root) not in rendered
    assert str(paths.package_root) not in rendered


def test_supervisor_status_does_not_implicitly_start_runtime(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    paths = _paths(tmp_path)
    monkeypatch.setattr(
        launcher.ProjectaPaths,
        "discover",
        classmethod(lambda _cls: paths),
    )
    monkeypatch.setattr(runtime, "discover", lambda *_args, **_kwargs: runtime.Discovery("stopped", None))
    monkeypatch.setattr(
        runtime,
        "spawn_detached_supervisor",
        lambda **_kwargs: pytest.fail("status must never spawn a runtime"),
    )

    assert launcher.main(["status", "--json"]) == 0
    assert json.loads(capsys.readouterr().out)["state"] == "stopped"
