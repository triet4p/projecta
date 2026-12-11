from __future__ import annotations

import base64
import hashlib
import importlib.util
import json
import os
import socket
import sys
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

import pytest

_launcher_path = Path(__file__).resolve().parents[1] / "projecta_local.py"
sys.path.insert(0, str(_launcher_path.parent))
_launcher_spec = importlib.util.spec_from_file_location("projecta_local_launcher", _launcher_path)
if _launcher_spec is None or _launcher_spec.loader is None:
    raise RuntimeError("could not load the per-user launcher module")
launcher = importlib.util.module_from_spec(_launcher_spec)
sys.modules[_launcher_spec.name] = launcher
_launcher_spec.loader.exec_module(launcher)


def _signed_update_package(
    package: Path,
) -> tuple[bytes, bytes, Path]:
    from cryptography.hazmat.primitives import serialization
    from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey

    required = (
        "ProjectaLocal.exe",
        "Projecta.exe",
        "ProjectaStart.ps1",
        "runtime/vc-runtime-policy.json",
        "runtime/vc_runtime_prerequisite.ps1",
        "runtime/webview2-runtime-policy.json",
        "runtime/webview2_runtime_prerequisite.ps1",
        "runtime/python/python.exe",
        "runtime/python/python312._pth",
        "runtime/python/uv.lock",
        "runtime/python/wheel-requirements.txt",
        "runtime/python/wheel-manifest.json",
        "runtime/native-dependency-manifest.json",
        "runtime/java/bin/java.exe",
        "runtime/postgresql/bin/initdb.exe",
        "runtime/postgresql/bin/postgres.exe",
        "runtime/postgresql/bin/pg_ctl.exe",
        "runtime/postgresql/bin/createdb.exe",
        "runtime/postgresql/bin/pg_isready.exe",
        "runtime/postgresql/bin/psql.exe",
        "runtime/postgresql/server_license.txt",
        "runtime/postgresql/commandlinetools_3rd_party_licenses.txt",
        "projecta/api/src/projecta_api/main.py",
        "projecta/semantic-core/classes/org/projecta/semanticcore/SemanticCoreApplication.class",
        "projecta/semantic-core/classes/org/projecta/semanticcore/LocalFusekiServer.class",
        "projecta/semantic-core/runtime-manifest.json",
        "projecta/semantic-core/java-third-party-notices.json",
        "projecta/fuseki-config.template.ttl",
        "projecta/ontology/core.ttl",
        "projecta/ontology/runtime-manifest.json",
        "projecta/web/index.html",
        "projecta/web/runtime-manifest.json",
        "THIRD-PARTY-NOTICES.md",
        "PROJECTA-LICENSE.txt",
    )
    for index, relative in enumerate(required):
        path = package / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        if relative == "Projecta.exe":
            path.write_bytes(
                b"MZ" + b"\x00" * 58 + b"\x40\x00\x00\x00" + b"PE\0\0" + b"\x64\x86"
            )
        else:
            path.write_bytes(f"test payload {index}\n".encode())
    policy_path = package / "runtime" / "vc-runtime-policy.json"
    policy_path.write_text(json.dumps(launcher.VC_RUNTIME_PREREQUISITE), encoding="utf-8")
    webview2_policy_path = package / "runtime" / "webview2-runtime-policy.json"
    webview2_policy_path.write_text(json.dumps(launcher.WEBVIEW2_RUNTIME_PREREQUISITE), encoding="utf-8")
    files = [
        {
            "path": relative,
            "size": (package / relative).stat().st_size,
            "sha256": hashlib.sha256((package / relative).read_bytes()).hexdigest(),
        }
        for relative in required
    ]
    private_key = Ed25519PrivateKey.generate()
    public_key = private_key.public_key().public_bytes(
        encoding=serialization.Encoding.Raw,
        format=serialization.PublicFormat.Raw,
    )
    manifest_bytes = (
        json.dumps(
            {
                "formatVersion": 1,
                "projectaVersion": "0.7.0",
                "dataContractVersion": 1,
                "releaseEligible": True,
                "distributionChannel": "signed-release",
                "signatureAlgorithm": "Ed25519",
                "runtimeVersions": dict(launcher.RUNTIME_VERSIONS),
                "vcRuntimePrerequisite": dict(launcher.VC_RUNTIME_PREREQUISITE),
                "webview2RuntimePrerequisite": dict(launcher.WEBVIEW2_RUNTIME_PREREQUISITE),
                "noticeFiles": ["THIRD-PARTY-NOTICES.md"],
                "publicKeyFingerprint": hashlib.sha256(public_key).hexdigest(),
                "files": files,
            },
            indent=2,
        )
        + "\n"
    ).encode("utf-8")
    (package / "runtime-manifest.json").write_bytes(manifest_bytes)
    signature = base64.b64encode(private_key.sign(manifest_bytes))
    signature_path = package / "runtime-manifest.sig"
    signature_path.write_bytes(signature)
    return public_key, manifest_bytes, package / required[1]


@pytest.fixture
def local_paths(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> launcher.ProjectaPaths:
    paths = launcher.ProjectaPaths(tmp_path / "package", tmp_path / "user-data")
    paths.package_root.mkdir(parents=True)
    paths.ensure_user_directories()
    (paths.data / "postgres" / "database.bin").write_bytes(b"original database")
    (paths.data / "fuseki" / "store.bin").write_bytes(b"original graph store")
    (paths.data / "sqlite" / "catalog.db").write_bytes(b"original catalog")
    (paths.data / "evidence" / "record.json").write_text("original evidence", encoding="utf-8")
    paths.local_config.write_text("{}", encoding="utf-8")
    paths.installation_config.write_text("{}", encoding="utf-8")
    paths.protected_secrets.write_bytes(b"test protected-secret blob")
    monkeypatch.setattr(
        launcher,
        "load_runtime_manifest",
        lambda _: {
            "projectaVersion": launcher.APP_VERSION,
            "runtimeVersions": dict(launcher.RUNTIME_VERSIONS),
            "dataContractVersion": launcher.DATA_CONTRACT_VERSION,
        },
    )
    monkeypatch.setattr(launcher, "PORTS", {"unused": 0})
    return paths


def _windows_version(build: int, product_type: int = 1) -> object:
    class _Version:
        pass

    version = _Version()
    version.build = build
    version.product_type = product_type
    return version


def _on_supported_host(monkeypatch: pytest.MonkeyPatch, *, build: int = 26100) -> None:
    monkeypatch.setattr(launcher.os, "name", "nt")
    monkeypatch.setattr(launcher.platform, "machine", lambda: "AMD64")
    monkeypatch.setattr(launcher, "_native_windows_machine", lambda: launcher.IMAGE_FILE_MACHINE_AMD64)
    monkeypatch.setattr(launcher.sys, "getwindowsversion", lambda: _windows_version(build))


@pytest.mark.parametrize(
    ("build", "product_type", "accepted"),
    [
        (19045, 1, True),  # Windows 10 22H2 is the Windows 10 floor
        (26100, 1, True),  # Windows 11 24H2 is the Windows 11 floor
        (26200, 1, True),  # Windows 11 25H2 is the current annual release
        (19044, 1, False),  # Windows 10 21H2 and older are out of scope
        (10240, 1, False),  # Windows 10 1507 is out of scope
        (22000, 1, False),  # Windows 11 21H2 is out of scope
        (22631, 1, False),  # Windows 11 23H2 is out of scope
        (19045, 3, False),  # Server product types are out of scope
        (26100, 3, False),
    ],
)
def test_platform_guard_matches_the_windows_10_22h2_and_windows_11_24h2_matrix(
    monkeypatch: pytest.MonkeyPatch, build: int, product_type: int, accepted: bool
) -> None:
    _on_supported_host(monkeypatch, build=build)
    monkeypatch.setattr(launcher.sys, "getwindowsversion", lambda: _windows_version(build, product_type))
    if accepted:
        launcher._require_supported_windows_x64()
        return
    with pytest.raises(launcher.RuntimeFailure) as failure:
        launcher._require_supported_windows_x64()
    assert failure.value.code == "PLATFORM_UNSUPPORTED"


def test_platform_guard_refuses_unsupported_os_architecture_and_arm64_hosts(monkeypatch: pytest.MonkeyPatch) -> None:
    _on_supported_host(monkeypatch)
    monkeypatch.setattr(launcher.os, "name", "posix")
    with pytest.raises(launcher.RuntimeFailure):
        launcher._require_supported_windows_x64()

    monkeypatch.setattr(launcher.os, "name", "nt")
    monkeypatch.setattr(launcher.platform, "machine", lambda: "ARM64")
    with pytest.raises(launcher.RuntimeFailure):
        launcher._require_supported_windows_x64()

    # An x64 process emulated on ARM64 Windows reports x64 itself; the host
    # machine type is what refuses the ARM64 host.
    monkeypatch.setattr(launcher.platform, "machine", lambda: "AMD64")
    monkeypatch.setattr(launcher, "_native_windows_machine", lambda: 0xAA64)
    with pytest.raises(launcher.RuntimeFailure):
        launcher._require_supported_windows_x64()

    monkeypatch.setattr(launcher, "_native_windows_machine", lambda: launcher.IMAGE_FILE_MACHINE_AMD64)
    launcher._require_supported_windows_x64()


def test_runtime_start_refuses_an_unsupported_build_before_creating_state(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    _on_supported_host(monkeypatch, build=22631)
    paths = launcher.ProjectaPaths(tmp_path / "package", tmp_path / "user-data")
    with pytest.raises(launcher.RuntimeFailure) as failure:
        launcher.RuntimeManager(paths).start()
    assert failure.value.code == "PLATFORM_UNSUPPORTED"
    assert not paths.data_root.exists()


_RUNTIME_ID = "3c9fe23bc69b4be0a2c5cfa4859b074a"


def _active_runtime(
    monkeypatch: pytest.MonkeyPatch, runtime_id: str = _RUNTIME_ID
) -> list[dict[str, str]]:
    """Make `request_stop` observe one active runtime and record stop-file writes."""
    writes: list[dict[str, str]] = []
    monkeypatch.setattr(launcher, "runtime_is_active", lambda _: True)
    monkeypatch.setattr(
        launcher,
        "load_json",
        lambda *_args, **_kwargs: {
            "formatVersion": 1,
            "state": "ready",
            "runtimeId": runtime_id,
            "managerPid": 4321,
        },
    )
    monkeypatch.setattr(
        launcher, "atomic_json", lambda path, value: writes.append({"path": str(path), **value})
    )
    return writes


def test_stop_without_runtime_id_requests_the_active_runtime(
    local_paths: launcher.ProjectaPaths, monkeypatch: pytest.MonkeyPatch
) -> None:
    writes = _active_runtime(monkeypatch)
    launcher.request_stop(local_paths)
    assert [write["runtimeId"] for write in writes] == [_RUNTIME_ID]
    assert writes[0]["path"] == str(local_paths.stop_file)


def test_stop_with_the_matching_runtime_id_requests_that_runtime(
    local_paths: launcher.ProjectaPaths, monkeypatch: pytest.MonkeyPatch
) -> None:
    writes = _active_runtime(monkeypatch)
    launcher.request_stop(local_paths, expected_runtime_id=_RUNTIME_ID)
    assert [write["runtimeId"] for write in writes] == [_RUNTIME_ID]
    assert writes[0]["managerPid"] == 4321
    assert writes[0]["controlProtocol"] == launcher.projecta_runtime.CONTROL_PROTOCOL

def test_stop_with_a_stale_or_foreign_runtime_id_refuses_without_writing(
    local_paths: launcher.ProjectaPaths, monkeypatch: pytest.MonkeyPatch
) -> None:
    writes = _active_runtime(monkeypatch)
    for stale in ("0" * 32, "", "3c9fe23b"):
        with pytest.raises(launcher.RuntimeFailure) as failure:
            launcher.request_stop(local_paths, expected_runtime_id=stale)
        assert failure.value.code == "PROCESS_OWNERSHIP_CONFLICT"
    assert writes == []


def test_stop_on_a_stopped_runtime_requests_nothing_even_with_a_runtime_id(
    local_paths: launcher.ProjectaPaths, monkeypatch: pytest.MonkeyPatch
) -> None:
    writes: list[dict[str, str]] = []
    monkeypatch.setattr(launcher, "runtime_is_active", lambda _: False)
    monkeypatch.setattr(
        launcher, "atomic_json", lambda path, value: writes.append({"path": str(path), **value})
    )
    launcher.request_stop(local_paths, expected_runtime_id=_RUNTIME_ID)
    assert writes == []


def test_stop_cli_binds_the_runtime_id_argument_to_the_active_runtime(
    local_paths: launcher.ProjectaPaths, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    writes = _active_runtime(monkeypatch)
    monkeypatch.setattr(launcher.ProjectaPaths, "discover", classmethod(lambda cls: local_paths))
    assert launcher.main(["stop", "--runtime-id", _RUNTIME_ID]) == 0
    assert [write["runtimeId"] for write in writes] == [_RUNTIME_ID]
    writes.clear()
    assert launcher.main(["stop", "--runtime-id", "0" * 32]) == 2
    assert writes == []
    assert "PROCESS_OWNERSHIP_CONFLICT" in capsys.readouterr().err


def test_stop_manager_pid_mismatch_refuses_without_writing(
    local_paths: launcher.ProjectaPaths, monkeypatch: pytest.MonkeyPatch
) -> None:
    writes = _active_runtime(monkeypatch)

    with pytest.raises(launcher.RuntimeFailure) as failure:
        launcher.request_stop(local_paths, expected_manager_pid=1234)

    assert failure.value.code == "PROCESS_OWNERSHIP_CONFLICT"
    assert writes == []


def test_api_readiness_probe_accepts_nested_dependency_latency() -> None:
    class DelayedReadyHandler(BaseHTTPRequestHandler):
        def do_GET(self) -> None:
            time.sleep(2.2)
            self.send_response(200)
            self.end_headers()

        def log_message(self, format: str, *args: object) -> None:
            return

    server = ThreadingHTTPServer(("127.0.0.1", 0), DelayedReadyHandler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    try:
        probe = launcher._http_probe(
            f"http://127.0.0.1:{server.server_port}/health/ready",
            timeout=launcher.API_READINESS_TIMEOUT_SECONDS,
        )
    finally:
        server.shutdown()
        server.server_close()
        thread.join(timeout=5)

    assert probe.status_code == 200
    assert probe.elapsed_ms >= 2_000


def test_semantic_core_probe_accepts_nested_fuseki_latency() -> None:
    class DelayedReadyHandler(BaseHTTPRequestHandler):
        def do_GET(self) -> None:
            time.sleep(3.2)
            self.send_response(200)
            self.end_headers()

        def log_message(self, format: str, *args: object) -> None:
            return

    server = ThreadingHTTPServer(("127.0.0.1", 0), DelayedReadyHandler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    try:
        probe = launcher._http_probe(
            f"http://127.0.0.1:{server.server_port}/health/ready",
            timeout=launcher.READINESS_PROBE_TIMEOUTS["semanticCore"],
        )
    finally:
        server.shutdown()
        server.server_close()
        thread.join(timeout=5)

    assert probe.status_code == 200
    assert probe.elapsed_ms >= 3_000


def test_semantic_core_probe_fails_once_at_its_bounded_deadline() -> None:
    attempts: list[None] = []

    class DelayedReadyHandler(BaseHTTPRequestHandler):
        def do_GET(self) -> None:
            attempts.append(None)
            time.sleep(5.0)
            try:
                self.send_response(200)
                self.end_headers()
            except OSError:
                pass

        def log_message(self, format: str, *args: object) -> None:
            return

    server = ThreadingHTTPServer(("127.0.0.1", 0), DelayedReadyHandler)
    server.daemon_threads = True
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    started = time.monotonic()
    try:
        probe = launcher._http_probe(
            f"http://127.0.0.1:{server.server_port}/health/ready",
            timeout=launcher.READINESS_PROBE_TIMEOUTS["semanticCore"],
        )
    finally:
        elapsed = time.monotonic() - started
        server.shutdown()
        server.server_close()
        thread.join(timeout=5)

    assert probe.status_code is None
    assert probe.failure == "timeout"
    assert 3.5 <= elapsed < 5.0
    assert len(attempts) == 1


def test_readiness_probe_keeps_the_status_when_an_error_body_stalls() -> None:
    """A non-200 whose body stalls must surface its status code, not escape as an
    unexpected exception: the supervisor's finite readiness-failure handling and
    its sanitized log line depend on the probe returning normally."""

    class StalledErrorHandler(BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.1"

        def do_GET(self) -> None:
            self.send_response(503)
            self.send_header("Content-Length", "100")
            self.end_headers()
            self.wfile.write(b'{"status":"not-ready"')
            self.wfile.flush()
            time.sleep(2.0)

        def log_message(self, format: str, *args: object) -> None:
            return

    server = ThreadingHTTPServer(("127.0.0.1", 0), StalledErrorHandler)
    server.daemon_threads = True
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    try:
        probe = launcher._http_probe(
            f"http://127.0.0.1:{server.server_port}/health/ready",
            timeout=0.5,
            capture_error_body=True,
        )
    finally:
        server.shutdown()
        server.server_close()
        thread.join(timeout=5)

    assert probe.status_code == 503
    assert probe.response_body is None
    assert probe.failure is None


def test_readiness_probe_treats_a_malformed_response_as_a_transport_failure() -> None:
    """A service that answers with a non-HTTP status line is a connection-level
    probe failure, never an escaping `http.client.HTTPException`."""

    class MalformedHandler(BaseHTTPRequestHandler):
        def do_GET(self) -> None:
            self.wfile.write(b"NOT-HTTP xyz\r\n\r\n")
            self.wfile.flush()
            self.close_connection = True

        def log_message(self, format: str, *args: object) -> None:
            return

    server = ThreadingHTTPServer(("127.0.0.1", 0), MalformedHandler)
    server.daemon_threads = True
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    try:
        probe = launcher._http_probe(
            f"http://127.0.0.1:{server.server_port}/health/ready",
            timeout=launcher.HTTP_PROBE_TIMEOUT_SECONDS,
        )
    finally:
        server.shutdown()
        server.server_close()
        thread.join(timeout=5)

    assert probe.status_code is None
    assert probe.failure == "connection-error"


def test_readiness_failure_log_keeps_only_safe_health_fields(tmp_path: Path) -> None:
    log_path = tmp_path / "logs" / "launcher.log"
    probe = launcher.HttpProbeResult(
        503,
        json.dumps(
            {
                "status": "not-ready",
                "semanticCore": "ready",
                "reasonCode": "SEMANTIC_CORE_UNAVAILABLE",
                "detail": "source content and secret",
            }
        ),
        None,
        2_100,
    )

    launcher._append_readiness_failure(log_path, "api", 4.0, probe)

    log = log_path.read_text(encoding="utf-8")
    assert "event=readiness-probe-failed service=api timeoutMs=4000 elapsedMs=2100 httpStatus=503" in log
    assert 'response={"reasonCode":"SEMANTIC_CORE_UNAVAILABLE","semanticCore":"ready","status":"not-ready"}' in log
    assert "source content" not in log
    assert "secret" not in log




def test_owned_console_services_are_created_without_a_console_window() -> None:
    """User-visible regression: no terminal may open for an owned service."""
    if os.name != "nt":
        return
    flags = launcher._child_creation_flags()
    assert flags & getattr(launcher.subprocess, "CREATE_NO_WINDOW", 0x0800_0000)
    assert flags & getattr(launcher.subprocess, "CREATE_NEW_PROCESS_GROUP", 0x0000_0200)


def test_supervise_tolerates_transient_probe_misses_but_aborts_on_sustained_failure(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    """A live service missing one or two probes survives; three misses abort."""
    monkeypatch.setattr(launcher.time, "sleep", lambda *_args: None)

    def manager_with(api_statuses: list[int], postgres: int) -> tuple[launcher.RuntimeManager, list[str]]:
        paths = launcher.ProjectaPaths(tmp_path / "package", tmp_path / "user-data")
        manager = launcher.RuntimeManager(paths)
        writes: list[str] = []
        manager.host.check_alive = lambda _name: None  # type: ignore[method-assign]
        manager._postgres_probe = lambda: postgres  # type: ignore[method-assign]
        manager._write_status = lambda state, **_kwargs: writes.append(state)  # type: ignore[method-assign]
        remaining = iter(api_statuses)

        def fake_probe(url: str, **_kwargs: object) -> launcher.HttpProbeResult:
            status = next(remaining) if "18732" in url else 200
            return launcher.HttpProbeResult(status, None, None, 1)

        monkeypatch.setattr(launcher, "_http_probe", fake_probe)
        return manager, writes

    manager, writes = manager_with([503, 503, 200], postgres=0)
    stops = iter([False, False, False, True])
    manager._consume_stop_request = lambda: next(stops)  # type: ignore[method-assign]
    manager._supervise()
    assert writes == ["ready"]

    manager, writes = manager_with([503, 503, 503], postgres=0)
    manager._consume_stop_request = lambda: False  # type: ignore[method-assign]
    with pytest.raises(launcher.RuntimeFailure) as failure:
        manager._supervise()
    assert failure.value.code == "SERVICE_BECAME_UNREADY"
    assert failure.value.service == "api"
    assert writes == []

    manager, writes = manager_with([200, 200, 200], postgres=1)
    manager._consume_stop_request = lambda: False  # type: ignore[method-assign]
    with pytest.raises(launcher.RuntimeFailure) as failure:
        manager._supervise()
    assert failure.value.code == "SERVICE_BECAME_UNREADY"
    assert failure.value.service == "postgres"
    assert writes == []


def test_setup_task_and_postgres_probe_run_without_a_console_window(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    """Setup tasks and the readiness probe must not flash a console either."""
    if os.name != "nt":
        return
    calls: list[dict[str, object]] = []

    def fake_run(command: object, **kwargs: object) -> object:
        calls.append(kwargs)
        return launcher.subprocess.CompletedProcess(command, 0, stdout="")

    monkeypatch.setattr(launcher.subprocess, "run", fake_run)
    host = launcher.ProcessHost()
    host.run_task("setup", [sys.executable, "-c", "pass"], os.environ, tmp_path, timeout=5)
    paths = launcher.ProjectaPaths(tmp_path / "package", tmp_path / "user-data")
    manager = launcher.RuntimeManager(paths)
    manager.host.check_alive = lambda _name: None  # type: ignore[method-assign]
    assert manager._postgres_probe() == 0
    manager._wait_postgres_ready(timeout=5)
    assert len(calls) == 3
    for kwargs in calls:
        assert int(kwargs["creationflags"]) & getattr(launcher.subprocess, "CREATE_NO_WINDOW", 0x0800_0000)  # type: ignore[arg-type]


def test_process_host_sends_private_graceful_stop(tmp_path: Path) -> None:
    host = launcher.ProcessHost()
    child = host.start(
        "test-service",
        [sys.executable, "-u", "-c", "import sys\nfor line in sys.stdin:\n if line.strip() == 'stop': break"],
        os.environ,
        tmp_path,
    )

    host.check_alive("test-service")
    host.stop("test-service", timeout=5)

    assert child.process.returncode == 0
    assert not host.alive_names()


def test_process_host_assigns_owned_child_to_kill_on_close_job(tmp_path: Path) -> None:
    """Crash-safety consumer behavior: the manager owns the child in a Job Object.

    On Windows the Job Object carries KILL_ON_JOB_CLOSE, so a manager crash takes
    its PostgreSQL/Core/Fuseki/API children down instead of orphaning them with
    locked files and ports. Only the manager's own children are assigned; the
    test never touches foreign processes.
    """
    host = launcher.ProcessHost()
    child = host.start(
        "owned-service",
        [sys.executable, "-u", "-c", "import sys, time\nfor line in sys.stdin:\n time.sleep(60)"],
        os.environ,
        tmp_path,
    )
    try:
        if os.name == "nt":
            assert host.job_handle is not None
            assert host.job_owned("owned-service") is True
        host.check_alive("owned-service")
    finally:
        child.process.kill()
        child.process.wait(timeout=10)
        host.processes.pop("owned-service", None)
        host.close_job()
    assert not host.alive_names()


def test_first_run_provisioning_writes_valid_workspace_once(tmp_path: Path) -> None:
    """Approved first-run contract: selected display name, generated ID, fixed actor."""
    target = tmp_path / "local-runtime.json"
    config = launcher.provision_first_run_workspace(target, display_name="My Projecta Workspace")

    assert launcher.PROJECT_ID_PATTERN.fullmatch(config.project_id)
    assert config.project_name == "My Projecta Workspace"
    assert config.actor_id == launcher.FIRST_RUN_ACTOR_ID
    reread = launcher.read_workspace_config(target)
    assert reread == config
    with pytest.raises(launcher.RuntimeFailure):
        launcher.provision_first_run_workspace(target, display_name="My Projecta Workspace")


def test_first_run_provisioning_never_overwrites_existing_config(tmp_path: Path) -> None:
    target = tmp_path / "local-runtime.json"
    target.write_text('{"formatVersion": 1}', encoding="utf-8")
    with pytest.raises(launcher.RuntimeFailure) as failure:
        launcher.provision_first_run_workspace(target)

    assert failure.value.code == "LOCAL_PROJECT_CONFIGURATION_INVALID"


@pytest.fixture
def fresh_paths(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> launcher.ProjectaPaths:
    """A genuinely fresh data root with no workspace, installation, or secrets."""
    paths = launcher.ProjectaPaths(tmp_path / "package", tmp_path / "user-data")
    paths.package_root.mkdir(parents=True)
    (paths.package_root / "runtime-manifest.json").write_text("{}", encoding="utf-8")
    monkeypatch.setattr(
        launcher,
        "load_runtime_manifest",
        lambda _: {
            "projectaVersion": launcher.APP_VERSION,
            "runtimeVersions": dict(launcher.RUNTIME_VERSIONS),
            "releaseEligible": True,
            "distributionChannel": "signed-release",
            "signatureAlgorithm": "Ed25519",
            "dataContractVersion": launcher.DATA_CONTRACT_VERSION,
        },
    )
    monkeypatch.setattr(launcher, "PORTS", {"unused": 0})
    return paths


def test_provision_writes_workspace_without_os_installation(
    fresh_paths: launcher.ProjectaPaths,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """The in-window first-run operation performs no OS installation.

    `provision` must write the workspace registry, the installation record, and
    the DPAPI-protected secrets, and must never call the shortcut installer --
    regardless of frozen or unfrozen execution, because it does not reach that
    code path at all.
    """
    shortcut_calls: list[launcher.ProjectaPaths] = []

    def record_shortcuts(paths: launcher.ProjectaPaths, *, package_root: Path | None = None) -> None:
        shortcut_calls.append(paths)

    monkeypatch.setattr(launcher, "_create_shortcuts", record_shortcuts)

    launcher.provision(fresh_paths, workspace_name="In-Window Workspace")

    assert shortcut_calls == []
    config = launcher.read_workspace_config(fresh_paths.local_config)
    assert config.project_name == "In-Window Workspace"
    assert config.actor_id == launcher.FIRST_RUN_ACTOR_ID
    assert launcher.PROJECT_ID_PATTERN.fullmatch(config.project_id)
    installation = launcher.load_json(fresh_paths.installation_config, "LOCAL_INSTALLATION_INVALID")
    assert installation["projectaVersion"] == launcher.APP_VERSION
    assert fresh_paths.protected_secrets.is_file()
    # No installer artifact was placed in the per-user programs directory.
    assert not Path(fresh_paths.package_root).joinpath("installed-marker").exists()


def test_install_still_performs_os_installation(
    fresh_paths: launcher.ProjectaPaths,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """`install` keeps the full OS installation behavior: shortcut creation is
    still part of it, so the boundary is a real separation and not a shared
    no-op."""
    shortcut_calls: list[launcher.ProjectaPaths] = []
    monkeypatch.setattr(
        launcher,
        "_create_shortcuts",
        lambda paths, *, package_root=None: shortcut_calls.append(paths),
    )
    monkeypatch.setattr(launcher, "_is_staged_runtime", lambda: False)

    launcher.install(fresh_paths, workspace_name="Installed Workspace")

    assert shortcut_calls == [fresh_paths]


def test_provision_refuses_to_rewrite_an_existing_workspace(
    fresh_paths: launcher.ProjectaPaths,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Re-running the in-window provisioning keeps the existing workspace exactly
    as-is: no reseed, no overwrite, no second secret."""
    monkeypatch.setattr(launcher, "_create_shortcuts", lambda paths, *, package_root=None: None)
    launcher.provision(fresh_paths, workspace_name="First Name")
    original_config = fresh_paths.local_config.read_bytes()
    original_secrets = fresh_paths.protected_secrets.read_bytes()

    launcher.provision(fresh_paths, workspace_name="Replacement Name")

    assert fresh_paths.local_config.read_bytes() == original_config
    assert launcher.read_workspace_config(fresh_paths.local_config).project_name == "First Name"
    assert fresh_paths.protected_secrets.read_bytes() == original_secrets


def test_contract_mismatch_refuses_the_upgrade_without_repairing_the_record(
    fresh_paths: launcher.ProjectaPaths,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """An installed data root whose recorded runtime contract differs from the
    package refuses with UPDATE_RECOVERY_REQUIRED and is left byte-for-byte
    unchanged: no silent migration, no destructive repair (S15-11 upgrade
    contract)."""
    monkeypatch.setattr(launcher, "_create_shortcuts", lambda paths, *, package_root=None: None)
    launcher.provision(fresh_paths, workspace_name="Upgraded Workspace")
    installed = json.loads(fresh_paths.installation_config.read_text(encoding="utf-8"))
    mismatched = {
        **installed,
        "runtimeVersions": {**installed["runtimeVersions"], "python": "3.11.9"},
    }
    fresh_paths.installation_config.write_text(json.dumps(mismatched, indent=2) + "\n", encoding="utf-8")
    record_before = fresh_paths.installation_config.read_bytes()
    workspace_before = fresh_paths.local_config.read_bytes()
    secrets_before = fresh_paths.protected_secrets.read_bytes()

    with pytest.raises(launcher.RuntimeFailure) as failure:
        launcher.provision(fresh_paths)

    assert failure.value.code == "UPDATE_RECOVERY_REQUIRED"
    assert fresh_paths.installation_config.read_bytes() == record_before
    assert fresh_paths.local_config.read_bytes() == workspace_before
    assert fresh_paths.protected_secrets.read_bytes() == secrets_before


def test_provision_rejects_invalid_name_without_partial_state(
    fresh_paths: launcher.ProjectaPaths,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """An invalid display name writes nothing at all: no workspace registry, no
    installation record, no DPAPI secret file."""
    monkeypatch.setattr(launcher, "_create_shortcuts", lambda paths, *, package_root=None: None)

    with pytest.raises(launcher.RuntimeFailure) as failure:
        launcher.provision(fresh_paths, workspace_name="   ")

    assert failure.value.code == "LOCAL_PROJECT_CONFIGURATION_INVALID"
    assert not fresh_paths.local_config.exists()
    assert not fresh_paths.installation_config.exists()
    assert not fresh_paths.protected_secrets.exists()


def test_provision_rejects_overlong_name_without_partial_state(
    fresh_paths: launcher.ProjectaPaths,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(launcher, "_create_shortcuts", lambda paths, *, package_root=None: None)

    with pytest.raises(launcher.RuntimeFailure) as failure:
        launcher.provision(fresh_paths, workspace_name="x" * 129)

    assert failure.value.code == "LOCAL_PROJECT_CONFIGURATION_INVALID"
    assert not fresh_paths.local_config.exists()
    assert not fresh_paths.protected_secrets.exists()


def test_backup_restore_preserves_pre_restore_state(local_paths: launcher.ProjectaPaths) -> None:
    manager = launcher.BackupManager(local_paths)
    backup_id = manager.create()
    (local_paths.data / "postgres" / "database.bin").write_bytes(b"changed database")
    (local_paths.data / "fuseki" / "store.bin").write_bytes(b"changed graph store")
    local_paths.protected_secrets.write_bytes(b"changed protected-secret blob")

    previous_state = manager.restore(backup_id)

    assert ((local_paths.data / "postgres" / "database.bin").read_bytes(), (local_paths.data / "fuseki" / "store.bin").read_bytes(), local_paths.protected_secrets.read_bytes()) == (b"original database", b"original graph store", b"test protected-secret blob")
    assert ((previous_state / "data" / "postgres" / "database.bin").read_bytes(), (previous_state / "data" / "fuseki" / "store.bin").read_bytes(), (previous_state / "secrets" / "launcher.dpapi").read_bytes()) == (b"changed database", b"changed graph store", b"changed protected-secret blob")


def test_restore_failure_rolls_back_and_retains_attempted_state(
    local_paths: launcher.ProjectaPaths,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    manager = launcher.BackupManager(local_paths)
    backup_id = manager.create()
    (local_paths.data / "postgres" / "database.bin").write_bytes(b"changed database")
    original_move = launcher._move_state
    calls = 0

    def fail_during_placement(source: Path, destination: Path) -> None:
        nonlocal calls
        calls += 1
        # Phase one moves every live entry aside (4 snapshot roots); fail on the
        # first phase-two placement so rollback must restore all four originals.
        if calls == 5:
            raise OSError("synthetic restore failure during staged placement")
        original_move(source, destination)

    monkeypatch.setattr(launcher, "_move_state", fail_during_placement)
    with pytest.raises(launcher.RuntimeFailure) as failure:
        manager.restore(backup_id)

    assert failure.value.code == "BACKUP_RESTORE_ROLLED_BACK"
    assert (local_paths.data / "postgres" / "database.bin").read_bytes() == b"changed database"
    failed_state = next(local_paths.recovery.glob(f"failed-restore-{backup_id}-*"))
    assert (failed_state / "data" / "postgres" / "database.bin").read_bytes() == b"original database"


def test_restore_replaces_existing_directories_without_winerror5(
    local_paths: launcher.ProjectaPaths,
) -> None:
    """Windows boundary: restoring over existing non-empty directories must not raise WinError 5."""
    manager = launcher.BackupManager(local_paths)
    backup_id = manager.create()
    (local_paths.data / "postgres" / "database.bin").write_bytes(b"changed database")
    (local_paths.data / "fuseki" / "extra-live-file.bin").write_bytes(b"live-only file")

    previous_state = manager.restore(backup_id)

    assert (local_paths.data / "postgres" / "database.bin").read_bytes() == b"original database"
    assert not (local_paths.data / "fuseki" / "extra-live-file.bin").exists()
    assert (previous_state / "data" / "postgres" / "database.bin").read_bytes() == b"changed database"


def test_restore_partial_failure_preserves_full_original_state(
    local_paths: launcher.ProjectaPaths,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Partial restore failure must leave every original store intact, not a mixed state."""
    manager = launcher.BackupManager(local_paths)
    backup_id = manager.create()
    (local_paths.data / "fuseki" / "store.bin").write_bytes(b"changed graph store")
    local_paths.protected_secrets.write_bytes(b"changed protected-secret blob")
    original_move = launcher._move_state
    state = {"failed": False}

    def fail_once_on_secrets_placement(source: Path, destination: Path) -> None:
        if destination == local_paths.data_root / "secrets" / "launcher.dpapi" and not state["failed"]:
            state["failed"] = True
            raise OSError("synthetic late restore failure")
        original_move(source, destination)

    monkeypatch.setattr(launcher, "_move_state", fail_once_on_secrets_placement)
    with pytest.raises(launcher.RuntimeFailure) as failure:
        manager.restore(backup_id)

    assert failure.value.code == "BACKUP_RESTORE_ROLLED_BACK"
    assert ((local_paths.data / "postgres" / "database.bin").read_bytes(), (local_paths.data / "fuseki" / "store.bin").read_bytes(), (local_paths.data / "sqlite" / "catalog.db").read_bytes()) == (b"original database", b"changed graph store", b"original catalog")
    assert ((local_paths.data / "evidence" / "record.json").read_text(encoding="utf-8"), local_paths.protected_secrets.read_bytes()) == ("original evidence", b"changed protected-secret blob")


def test_backup_restore_rejects_unmanifested_files(local_paths: launcher.ProjectaPaths) -> None:
    manager = launcher.BackupManager(local_paths)
    backup_id = manager.create()
    (local_paths.backups / backup_id / "items" / "data" / "unverified.bin").write_bytes(b"injected")
    local_paths.protected_secrets.write_bytes(b"changed protected-secret blob")
    with pytest.raises(launcher.RuntimeFailure, match="incomplete or changed") as failure:
        manager.restore(backup_id)
    assert failure.value.code == "BACKUP_CONTENT_INVALID"
    assert ((local_paths.data / "postgres" / "database.bin").read_bytes(), local_paths.protected_secrets.read_bytes()) == (b"original database", b"changed protected-secret blob")


def test_backup_requires_runtime_ports_to_be_quiescent(
    local_paths: launcher.ProjectaPaths,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as listener:
        listener.bind(("127.0.0.1", 0))
        listener.listen()
        monkeypatch.setattr(launcher, "PORTS", {"occupied": listener.getsockname()[1]})

        with pytest.raises(launcher.RuntimeFailure) as failure:
            launcher.BackupManager(local_paths).create()

    assert failure.value.code == "RUNTIME_MUST_BE_STOPPED"


def test_unsigned_update_package_is_refused(local_paths: launcher.ProjectaPaths) -> None:
    package = local_paths.package_root / "update-candidate"
    package.mkdir(parents=True)
    (package / "runtime-manifest.json").write_text(
        json.dumps(
            {
                "formatVersion": 1,
                "projectaVersion": "0.7.0",
                "dataContractVersion": 1,
                "releaseEligible": True,
                "distributionChannel": "signed-release",
                "signatureAlgorithm": "Ed25519",
                "runtimeVersions": dict(launcher.RUNTIME_VERSIONS),
                "noticeFiles": ["THIRD-PARTY-NOTICES.md"],
                "files": [],
            }
        ),
        encoding="utf-8",
    )

    with pytest.raises(launcher.RuntimeFailure) as failure:
        launcher.apply_update(local_paths, package)

    assert failure.value.code == "UPDATE_SIGNATURE_REQUIRED"

def test_staged_runtime_override_never_authorizes_host_validation(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setenv("PROJECTA_LAUNCHER_PACKAGE_ROOT", "staged-package")
    monkeypatch.setenv("PROJECTA_LAUNCHER_DATA_ROOT", "staged-data")
    manifest = {
        "projectaVersion": "0.7.0",
        "releaseEligible": False,
        "distributionChannel": "host-validation",
    }

    for public_key in (None, "owner-key"):
        monkeypatch.setattr(launcher, "RELEASE_UPDATE_PUBLIC_KEY_B64", public_key)
        with pytest.raises(launcher.RuntimeFailure) as failure:
            launcher._require_package_distribution(manifest)
        assert failure.value.code == "PACKAGE_SIGNATURE_REQUIRED"


def test_unsigned_pre_release_exception_is_scoped_to_its_own_release() -> None:
    """The historical unsigned test channel is not an enabled distribution here.

    The 0.7.1 unsigned exception is authorized only for the release it names, so
    a launcher at another version refuses that package (and every variant of it)
    instead of treating it as a distributable release.
    """
    historical_exception = {
        "projectaVersion": launcher.UNSIGNED_PRE_RELEASE_VERSION,
        "releaseEligible": False,
        "distributionChannel": launcher.UNSIGNED_PRE_RELEASE_CHANNEL,
        "unsignedPreReleaseException": launcher.UNSIGNED_PRE_RELEASE_EXCEPTION,
    }
    assert launcher.APP_VERSION != launcher.UNSIGNED_PRE_RELEASE_VERSION

    refused = (
        historical_exception,
        {
            **historical_exception,
            "projectaVersion": "0.7.0",
            "unsignedPreReleaseException": "projecta-0.7.0-unsigned-pre-release-test",
        },
        {**historical_exception, "unsignedPreReleaseException": "another-exception"},
        {**historical_exception, "distributionChannel": "host-validation"},
    )
    for manifest in refused:
        with pytest.raises(launcher.RuntimeFailure) as failure:
            launcher._require_package_distribution(manifest)
        assert failure.value.code == "PACKAGE_SIGNATURE_REQUIRED"


def test_signed_update_manifest_verifies_with_explicit_owner_key(tmp_path: Path) -> None:
    package = tmp_path / "update"
    package.mkdir()
    public_key, _, _ = _signed_update_package(package)

    manifest = launcher._verify_update_package(package, trusted_public_key=public_key)

    assert manifest["projectaVersion"] == "0.7.0"
    assert manifest["releaseEligible"] is True


def test_signed_update_rejects_wrong_key_and_tampered_payload(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    from cryptography.hazmat.primitives import serialization
    from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey

    package = tmp_path / "update"
    package.mkdir()
    public_key, _, payload = _signed_update_package(package)
    monkeypatch.setattr(launcher, "RELEASE_UPDATE_PUBLIC_KEY_B64", None)
    with pytest.raises(launcher.RuntimeFailure) as missing_anchor:
        launcher._verify_update_package(package)
    assert missing_anchor.value.code == "UPDATE_TRUST_ANCHOR_MISSING"
    wrong_key = Ed25519PrivateKey.generate().public_key().public_bytes(
        encoding=serialization.Encoding.Raw,
        format=serialization.PublicFormat.Raw,
    )
    with pytest.raises(launcher.RuntimeFailure) as wrong_signature:
        launcher._verify_update_package(package, trusted_public_key=wrong_key)
    assert wrong_signature.value.code == "UPDATE_SIGNATURE_INVALID"

    assert len(public_key) == 32
    launcher._require_tauri_desktop_executable(package / "Projecta.exe")
    payload.write_bytes(
        b"MZ" + b"\x00" * 58 + b"\x40\x00\x00\x00" + b"PE\0\0" + b"\x64\x86" + b"tampered"
    )
    with pytest.raises(launcher.RuntimeFailure) as bad_contents:
        launcher._verify_update_package(package, trusted_public_key=public_key)
    assert bad_contents.value.code == "UPDATE_PACKAGE_CONTENT_INVALID"


def test_packaged_desktop_executable_must_be_the_tauri_host(tmp_path: Path) -> None:
    good = tmp_path / "Projecta.exe"
    good.write_bytes(
        b"MZ" + b"\x00" * 58 + b"\x40\x00\x00\x00" + b"PE\0\0" + b"\x64\x86"
    )
    launcher._require_tauri_desktop_executable(good)

    legacy = tmp_path / "legacy.exe"
    legacy.write_bytes(
        b"MZ" + b"\x00" * 58 + b"\x40\x00\x00\x00" + b"PE\0\0" + b"\x64\x86"
        + b"PyInstaller:archive"
    )
    with pytest.raises(launcher.RuntimeFailure) as failure:
        launcher._require_tauri_desktop_executable(legacy)
    assert failure.value.code == "PACKAGE_RUNTIME_INCOMPLETE"

    missing = tmp_path / "absent.exe"
    with pytest.raises(launcher.RuntimeFailure) as absent:
        launcher._require_tauri_desktop_executable(missing)
    assert absent.value.code == "PACKAGE_RUNTIME_INCOMPLETE"


@pytest.mark.parametrize(
    "filename",
    [
        "vcruntime140.dll",
        "msvcr120.dll",
        "VC_redist.x64.exe",
        "vcredist_x64.exe",
    ],
)
def test_package_inventory_rejects_visual_cpp_runtime_payload(filename: str, tmp_path: Path) -> None:
    package = tmp_path / "package"
    runtime = package / "runtime"
    runtime.mkdir(parents=True)
    payload = runtime / filename
    payload.write_bytes(b"prohibited Microsoft Visual C++ payload")
    manifest = {
        "files": [
            {
                "path": f"runtime/{filename}",
                "size": payload.stat().st_size,
                "sha256": hashlib.sha256(payload.read_bytes()).hexdigest(),
            }
        ]
    }

    with pytest.raises(launcher.RuntimeFailure) as failure:
        launcher._verify_package_inventory(package, manifest, error_code="PACKAGE_CONTENT_INVALID")

    assert failure.value.code == "PACKAGE_CONTENT_INVALID"


def test_webview2_prerequisite_contract_pins_guid_floor_and_source(tmp_path: Path) -> None:
    policy = launcher.WEBVIEW2_RUNTIME_PREREQUISITE
    assert policy["formatVersion"] == 1
    assert policy["architecture"] == "x64"
    assert policy["runtimeGuid"] == "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
    assert policy["minimumVersion"] == "109.0.1518.78"
    assert policy["sourceUrl"] == "https://go.microsoft.com/fwlink/p/?LinkId=2124703"
    assert policy["publisher"] == "Microsoft Corporation"
    assert policy["installerFileName"] == "MicrosoftEdgeWebview2Setup.exe"
    assert (
        policy["integrityContract"]
        == "sha256-of-authenticode-verified-download-rechecked-before-launch"
    )


def test_webview2_prerequisite_refuses_tampered_manifest_or_policy(tmp_path: Path) -> None:
    package = tmp_path / "package"
    runtime = package / "runtime"
    runtime.mkdir(parents=True)
    policy_path = runtime / "webview2-runtime-policy.json"
    policy_path.write_text(json.dumps(launcher.WEBVIEW2_RUNTIME_PREREQUISITE), encoding="utf-8")
    good_manifest = {"webview2RuntimePrerequisite": dict(launcher.WEBVIEW2_RUNTIME_PREREQUISITE)}
    launcher._validate_webview2_runtime_prerequisite(
        package, good_manifest, error_code="PACKAGE_MANIFEST_INVALID"
    )
    tampered_manifest = {
        "webview2RuntimePrerequisite": {
            **launcher.WEBVIEW2_RUNTIME_PREREQUISITE,
            "minimumVersion": "1.0.0.0",
        }
    }
    with pytest.raises(launcher.RuntimeFailure) as failure:
        launcher._validate_webview2_runtime_prerequisite(
            package, tampered_manifest, error_code="PACKAGE_MANIFEST_INVALID"
        )
    assert failure.value.code == "PACKAGE_MANIFEST_INVALID"
    policy_path.write_text(json.dumps({**launcher.WEBVIEW2_RUNTIME_PREREQUISITE, "sourceUrl": "https://example.invalid/x"}), encoding="utf-8")
    with pytest.raises(launcher.RuntimeFailure) as bad_policy:
        launcher._validate_webview2_runtime_prerequisite(
            package, good_manifest, error_code="PACKAGE_MANIFEST_INVALID"
        )
    assert bad_policy.value.code == "PACKAGE_MANIFEST_INVALID"
def _workspace_registry(
    tmp_path: Path,
    header: tuple[str, str],
    projects: list[tuple[str, str]],
) -> Path:
    target = tmp_path / "local-runtime.json"
    target.write_text(
        json.dumps(
            {
                "formatVersion": 1,
                "projectId": header[0],
                "projectName": header[1],
                "actorId": launcher.FIRST_RUN_ACTOR_ID,
                "projects": [
                    {"projectId": project_id, "projectName": name}
                    for project_id, name in projects
                ],
            }
        ),
        encoding="utf-8",
    )
    return target


def test_allowlist_accepts_repaired_primary_after_fresh_import(tmp_path: Path) -> None:
    """A fresh import after last-project deletion re-points the serving primary.

    The header and first entry agree with each other even though the stale
    first-run identity is gone; the allowlist must serve the repaired set.
    """
    primary = launcher.WorkspaceConfig(
        "my-projecta-workspace", "My Projecta Workspace", launcher.FIRST_RUN_ACTOR_ID
    )
    target = _workspace_registry(
        tmp_path, ("fresh-project", "Fresh Project"), [("fresh-project", "Fresh Project")]
    )
    assert launcher.workspace_project_ids(target, primary) == ["fresh-project"]


def test_allowlist_still_refuses_header_entry_disagreement(tmp_path: Path) -> None:
    """A registry whose header disagrees with its first entry stays invalid."""
    primary = launcher.WorkspaceConfig(
        "my-projecta-workspace", "My Projecta Workspace", launcher.FIRST_RUN_ACTOR_ID
    )
    target = _workspace_registry(
        tmp_path, ("evil-project", "Evil"), [("fresh-project", "Fresh Project")]
    )
    with pytest.raises(launcher.RuntimeFailure) as failure:
        launcher.workspace_project_ids(target, primary)
    assert failure.value.code == "LOCAL_PROJECT_CONFIGURATION_INVALID"


def test_allowlist_keeps_serving_empty_catalog_without_resurrection(tmp_path: Path) -> None:
    """The persisted empty catalog still serves zero projects after the fix."""
    primary = launcher.WorkspaceConfig(
        "my-projecta-workspace", "My Projecta Workspace", launcher.FIRST_RUN_ACTOR_ID
    )
    target = _workspace_registry(
        tmp_path, ("my-projecta-workspace", "My Projecta Workspace"), []
    )
    assert launcher.workspace_project_ids(target, primary) == []


def _queued_journal(token: str, old_revision: str) -> dict[str, object]:
    return {
        "formatVersion": 1,
        "phase": "queued",
        "token": token,
        "projectId": "fresh-project",
        "projectName": "Fresh Project",
        "exportId": "export-1",
        "archiveSha256": "a" * 64,
        "archiveSize": 7,
        "adoptPlaceholder": False,
        "placeholderName": "",
        "actorId": launcher.FIRST_RUN_ACTOR_ID,
        "expectedPostgresRows": 0,
        "oldCatalogRevision": old_revision,
    }


def _legacy_queued_manager(tmp_path: Path, journal: dict[str, object]) -> launcher.RuntimeManager:
    token = str(journal["token"])
    paths = launcher.ProjectaPaths(tmp_path / "package", tmp_path / "user-data")
    paths.ensure_user_directories()
    registry = {
        "formatVersion": 1,
        "projectId": "my-projecta-workspace",
        "projectName": "My Projecta Workspace",
        "actorId": launcher.FIRST_RUN_ACTOR_ID,
        "projects": [{"projectId": "my-projecta-workspace", "projectName": "My Projecta Workspace"}],
    }
    paths.local_config.write_text(json.dumps(registry), encoding="utf-8")
    (paths.data / "imports" / "journal.json").write_text(json.dumps(journal), encoding="utf-8")
    preview = paths.data / "imports" / "previews" / token
    preview.mkdir(parents=True)
    (preview / "package.projecta").write_bytes(b"queued!")
    (paths.data / "imports" / "ledger.json").write_text(
        json.dumps({"formatVersion": 1, "imports": {}}), encoding="utf-8"
    )
    return launcher.RuntimeManager(paths)


def test_legacy_queued_journal_resolves_finite_without_catalog_check(tmp_path: Path) -> None:
    """A never-started legacy queued journal resolves before any catalog comparison.

    Both the same-revision and the changed-revision journal must record the
    same finite IMPORT_SUPERSEDED_RESTART_PATH receipt with zero state change:
    no 90s staging wait, no uncaught IMPORT_RECOVERY_REQUIRED, and the registry,
    ledger, and staged bytes all unchanged.
    """
    for old_revision in ("sha256:" + "0" * 64, "sha256:" + "f" * 64):
        token = "62b8c1d6-ccc9-4b70-9d93-bf152081c885"
        manager = _legacy_queued_manager(tmp_path, _queued_journal(token, old_revision))
        registry_before = manager.paths.local_config.read_bytes()
        ledger_before = (manager.paths.data / "imports" / "ledger.json").read_bytes()
        manager._fail_legacy_queued_import_if_present()
        assert not (manager.paths.data / "imports" / "journal.json").exists()
        assert not (manager.paths.data / "imports" / "previews" / token).exists()
        assert manager.paths.local_config.read_bytes() == registry_before
        assert (manager.paths.data / "imports" / "ledger.json").read_bytes() == ledger_before
        receipt = json.loads((manager.paths.data / "imports" / "results" / f"{token}.json").read_text(encoding="utf-8"))
        assert receipt["status"] == "failed"
        assert receipt["failureCode"] == "IMPORT_SUPERSEDED_RESTART_PATH"
        assert receipt["projectId"] == "fresh-project"
        assert receipt["exportId"] == "export-1"


def test_live_publication_journal_is_not_a_legacy_queued_journal(tmp_path: Path) -> None:
    """The legacy resolver must leave a genuine live journal untouched for API recovery."""
    token = "62b8c1d6-ccc9-4b70-9d93-bf152081c885"
    journal = _queued_journal(token, "sha256:" + "0" * 64)
    journal["phase"] = "prepared"
    del journal["oldCatalogRevision"]
    manager = _legacy_queued_manager(tmp_path, journal)
    manager._fail_legacy_queued_import_if_present()
    assert (manager.paths.data / "imports" / "journal.json").is_file()
    assert not (manager.paths.data / "imports" / "results" / f"{token}.json").exists()
