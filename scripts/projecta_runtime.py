"""Shared local runtime discovery and detached-start control protocol.

The per-user supervisor publishes one runtime identity in
``<data root>/state/runtime.json`` and holds ``<data root>/state/runtime.lock``
for the lifetime of the process tree.  A client (the Desktop or the planned
business CLI) may attach to that runtime, but the lock, the published identity,
the live manager process, and the API readiness document must all describe the
same tree before any control request is allowed.  Neither discovery nor a
status read starts a runtime; ``start_detached`` is the only explicit start
path, and it starts the existing supervisor rather than a second process
manager.

This module is intentionally free of secrets: it only reads the sanitized
status document, probes the fixed loopback API readiness endpoint, and inspects
process metadata for the published manager PID.
"""

from __future__ import annotations

import ctypes
import ctypes.wintypes
import json
import os
import re
import subprocess
import sys
import time
import urllib.error
import urllib.request
from collections.abc import Callable, Mapping
from dataclasses import dataclass, field
from pathlib import Path

CONTROL_PROTOCOL = 1
STATUS_SCHEMA = "projecta.runtime-status/1"
DEFAULT_API_PORT = 18732
RUNTIME_ID_PATTERN = re.compile(r"^[0-9a-f]{32}$")
FINITE_CODE_PATTERN = re.compile(r"^[A-Z][A-Z0-9_]{0,63}$")
SERVICE_NAMES = ("postgres", "fuseki", "semanticCore", "api")
STATUS_STATES = ("starting", "ready", "stopped", "failed", "shutdown-failed")

_PROCESS_QUERY_LIMITED_INFORMATION = 0x1000
_SYNCHRONIZE = 0x00100000
_WAIT_TIMEOUT = 0x102
_ERROR_INVALID_PARAMETER = 87
_ERROR_ACCESS_DENIED = 5

_DETACHED_PROCESS = 0x00000008
_CREATE_NEW_PROCESS_GROUP = 0x00000200
_CREATE_BREAKAWAY_FROM_JOB = 0x01000000


class RuntimeControlError(Exception):
    """Sanitized failure with a stable finite diagnostic code."""

    def __init__(self, code: str, message: str) -> None:
        super().__init__(f"{message} [{code}]")
        self.code = code
        self.message = message


@dataclass(frozen=True, slots=True)
class RuntimeIdentity:
    runtime_id: str
    manager_pid: int
    manager_start_time: int
    state: str
    package_version: str
    control_protocol: int
    url: str | None
    services: Mapping[str, str] = field(default_factory=dict)
    failure_code: str | None = None
    failure_service: str | None = None


@dataclass(frozen=True, slots=True)
class Discovery:
    """Verified view of one data root; only finite, sanitized facts."""

    state: str
    identity: RuntimeIdentity | None
    code: str | None = None
    lock_held: bool | None = None
    stale_status: bool = False

    @property
    def verified(self) -> bool:
        return self.identity is not None and self.state in {
            "starting",
            "ready",
            "degraded",
            "failed",
            "shutdown-failed",
        }

    @property
    def active(self) -> bool:
        return self.verified

    @property
    def ready(self) -> bool:
        return self.state == "ready"


@dataclass(frozen=True, slots=True)
class StartOutcome:
    discovery: Discovery
    spawned: bool


def canonical_path(path: Path) -> str:
    """Canonical comparable form of one local path (case-insensitive on Windows)."""
    return os.path.normcase(os.path.realpath(os.fspath(path)))


def _read_json(path: Path) -> dict[str, object] | None:
    try:
        value = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError, UnicodeDecodeError):
        return None
    return value if isinstance(value, dict) else None


def read_status_document(paths: object) -> dict[str, object] | None:
    """Read the raw status document without trusting or repairing it."""
    return _read_json(Path(getattr(paths, "status_file")))


def _is_int(value: object) -> bool:
    return type(value) is int


def parse_identity(
    document: Mapping[str, object] | None,
    *,
    expected_data_root: Path,
    expected_package_root: Path,
    expected_package_version: str,
) -> tuple[RuntimeIdentity | None, str | None]:
    """Validate one published identity and bind it to these exact roots."""
    if document is None:
        return None, "RUNTIME_STATUS_INVALID"
    if document.get("controlProtocol") != CONTROL_PROTOCOL:
        return None, "RUNTIME_PROTOCOL_INCOMPATIBLE"
    runtime_id = document.get("runtimeId")
    manager_pid = document.get("managerPid")
    manager_start = document.get("managerStartTime")
    state = document.get("state")
    package_version = document.get("packageVersion")
    data_root = document.get("dataRoot")
    package_root = document.get("packageRoot")
    if (
        not isinstance(runtime_id, str)
        or not RUNTIME_ID_PATTERN.fullmatch(runtime_id)
        or not _is_int(manager_pid)
        or int(manager_pid) <= 0
        or not _is_int(manager_start)
        or int(manager_start) <= 0
        or not isinstance(state, str)
        or state not in STATUS_STATES
        or not isinstance(package_version, str)
        or not isinstance(data_root, str)
        or not isinstance(package_root, str)
    ):
        return None, "RUNTIME_STATUS_INVALID"
    if (
        canonical_path(Path(data_root)) != canonical_path(expected_data_root)
        or canonical_path(Path(package_root)) != canonical_path(expected_package_root)
    ):
        return None, "RUNTIME_INSTANCE_MISMATCH"
    if package_version != expected_package_version:
        return None, "RUNTIME_PROTOCOL_INCOMPATIBLE"
    services: dict[str, str] = {}
    raw_services = document.get("services")
    if isinstance(raw_services, dict):
        for name in SERVICE_NAMES:
            value = raw_services.get(name)
            if value in {"running", "stopped"}:
                services[name] = str(value)
    failure_code = document.get("failureCode")
    failure_service = document.get("failedService")
    url = document.get("url")
    return (
        RuntimeIdentity(
            runtime_id=runtime_id,
            manager_pid=int(manager_pid),
            manager_start_time=int(manager_start),
            state=state,
            package_version=package_version,
            control_protocol=CONTROL_PROTOCOL,
            url=url if isinstance(url, str) and url.startswith("http://127.0.0.1:") else None,
            services=services,
            failure_code=(
                failure_code
                if isinstance(failure_code, str) and FINITE_CODE_PATTERN.fullmatch(failure_code)
                else None
            ),
            failure_service=(
                failure_service
                if isinstance(failure_service, str) and failure_service in SERVICE_NAMES
                else None
            ),
        ),
        None,
    )


def lock_is_held(lock_path: Path) -> bool | None:
    """Whether another process holds the per-user runtime lock.

    ``None`` means the probe could not decide; callers fail closed instead of
    assuming "stopped" and starting a second tree.
    """
    if not lock_path.exists():
        return False
    try:
        handle = lock_path.open("a+b")
    except OSError:
        return None
    try:
        if handle.tell() == 0:
            handle.write(b"\0")
            handle.flush()
        handle.seek(0)
        try:
            if os.name == "nt":
                import msvcrt

                msvcrt.locking(handle.fileno(), msvcrt.LK_NBLCK, 1)
                msvcrt.locking(handle.fileno(), msvcrt.LK_UNLCK, 1)
            else:
                import fcntl

                fcntl.flock(handle.fileno(), fcntl.LOCK_EX | fcntl.LOCK_NB)
                fcntl.flock(handle.fileno(), fcntl.LOCK_UN)
        except OSError:
            return True
        return False
    except OSError:
        return None
    finally:
        handle.close()


if os.name == "nt":  # pragma: no branch - the product is Windows per-user only
    _KERNEL32 = ctypes.WinDLL("kernel32", use_last_error=True)
    _KERNEL32.OpenProcess.argtypes = [ctypes.wintypes.DWORD, ctypes.wintypes.BOOL, ctypes.wintypes.DWORD]
    _KERNEL32.OpenProcess.restype = ctypes.wintypes.HANDLE
    _KERNEL32.WaitForSingleObject.argtypes = [ctypes.wintypes.HANDLE, ctypes.wintypes.DWORD]
    _KERNEL32.WaitForSingleObject.restype = ctypes.wintypes.DWORD
    _KERNEL32.QueryFullProcessImageNameW.argtypes = [
        ctypes.wintypes.HANDLE,
        ctypes.wintypes.DWORD,
        ctypes.wintypes.LPWSTR,
        ctypes.POINTER(ctypes.wintypes.DWORD),
    ]
    _KERNEL32.QueryFullProcessImageNameW.restype = ctypes.wintypes.BOOL
    _KERNEL32.GetProcessTimes.argtypes = [
        ctypes.wintypes.HANDLE,
        ctypes.POINTER(ctypes.wintypes.FILETIME),
        ctypes.POINTER(ctypes.wintypes.FILETIME),
        ctypes.POINTER(ctypes.wintypes.FILETIME),
        ctypes.POINTER(ctypes.wintypes.FILETIME),
    ]
    _KERNEL32.GetProcessTimes.restype = ctypes.wintypes.BOOL
    _KERNEL32.CloseHandle.argtypes = [ctypes.wintypes.HANDLE]
    _KERNEL32.CloseHandle.restype = ctypes.wintypes.BOOL


@dataclass(frozen=True, slots=True)
class _ProcessProbe:
    running: bool
    start_time: int | None
    image: str | None
    denied: bool


def _windows_process_probe(pid: int) -> _ProcessProbe:
    handle = _KERNEL32.OpenProcess(_PROCESS_QUERY_LIMITED_INFORMATION | _SYNCHRONIZE, False, pid)
    if not handle:
        error = ctypes.get_last_error()
        if error == _ERROR_INVALID_PARAMETER:
            return _ProcessProbe(False, None, None, False)
        return _ProcessProbe(False, None, None, error == _ERROR_ACCESS_DENIED)
    try:
        running = _KERNEL32.WaitForSingleObject(handle, 0) == _WAIT_TIMEOUT
        if not running:
            return _ProcessProbe(False, None, None, False)
        created = ctypes.wintypes.FILETIME()
        exited = ctypes.wintypes.FILETIME()
        kernel = ctypes.wintypes.FILETIME()
        user = ctypes.wintypes.FILETIME()
        start_time: int | None = None
        if _KERNEL32.GetProcessTimes(
            handle,
            ctypes.byref(created),
            ctypes.byref(exited),
            ctypes.byref(kernel),
            ctypes.byref(user),
        ):
            start_time = (created.dwHighDateTime << 32) | created.dwLowDateTime
        buffer = ctypes.create_unicode_buffer(32768)
        size = ctypes.wintypes.DWORD(len(buffer))
        image: str | None = None
        if _KERNEL32.QueryFullProcessImageNameW(handle, 0, buffer, ctypes.byref(size)):
            image = buffer.value
        return _ProcessProbe(True, start_time, image, False)
    finally:
        _KERNEL32.CloseHandle(handle)


def process_probe(pid: int) -> _ProcessProbe:
    if os.name == "nt":
        return _windows_process_probe(pid)
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return _ProcessProbe(False, None, None, False)
    except PermissionError:
        return _ProcessProbe(True, None, None, True)
    except OSError:
        return _ProcessProbe(False, None, None, False)
    return _ProcessProbe(True, None, None, False)


def process_start_time(pid: int) -> int | None:
    return process_probe(pid).start_time


def manager_process_matches(
    identity: RuntimeIdentity,
    *,
    expected_image: Path | None,
) -> bool:
    probe = process_probe(identity.manager_pid)
    if not probe.running:
        return False
    if probe.start_time is None or probe.start_time != identity.manager_start_time:
        return False
    if expected_image is not None and probe.image is not None:
        if canonical_path(Path(probe.image)) != canonical_path(expected_image):
            return False
    return True


def expected_supervisor_image(package_root: Path, *, frozen: bool | None = None) -> Path | None:
    if frozen is None:
        frozen = bool(getattr(sys, "frozen", False))
    if frozen:
        return package_root / "ProjectaLocal.exe"
    return None


def _api_readiness(api_port: int, *, timeout: float) -> dict[str, object] | None:
    opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))
    request = urllib.request.Request(
        f"http://127.0.0.1:{api_port}/health/ready",
        headers={"Accept": "application/json"},
    )
    try:
        with opener.open(request, timeout=timeout) as response:
            body = response.read(8192)
    except urllib.error.HTTPError as error:
        try:
            body = error.read(8192)
        except OSError:
            return None
    except (urllib.error.URLError, OSError, ValueError):
        return None
    try:
        parsed = json.loads(body.decode("utf-8"))
    except (UnicodeDecodeError, json.JSONDecodeError):
        return None
    return parsed if isinstance(parsed, dict) else None


def _health_runtime_id(api_port: int, *, timeout: float) -> str | None:
    body = _api_readiness(api_port, timeout=timeout)
    if body is None or body.get("status") != "ready":
        return None
    runtime_id = body.get("runtimeId")
    if isinstance(runtime_id, str) and RUNTIME_ID_PATTERN.fullmatch(runtime_id):
        return runtime_id
    return None


def discover(
    paths: object,
    *,
    api_port: int = DEFAULT_API_PORT,
    package_version: str | None = None,
    check_readiness: bool = True,
    readiness_timeout: float = 4.0,
    frozen: bool | None = None,
) -> Discovery:
    """Discover the runtime published for this exact data root.

    A verified identity requires the held per-user lock, a published identity
    bound to the same canonical install/data roots, a live manager process with
    the published creation time (and the packaged image when frozen), and, for
    a ready state, an API readiness document carrying the same ``runtimeId``.
    Status alone, a PID alone, or a listening port alone is never sufficient.
    """
    lock_path = Path(getattr(paths, "lock_file"))
    data_root = Path(getattr(paths, "data_root"))
    package_root = Path(getattr(paths, "package_root"))
    status_path = Path(getattr(paths, "status_file"))
    held = lock_is_held(lock_path)
    document = read_status_document(paths)
    if held is False:
        return Discovery(
            "stopped",
            None,
            code="RUNTIME_STATUS_STALE" if document is not None else None,
            lock_held=False,
            stale_status=document is not None,
        )
    if held is None:
        return Discovery("unverified", None, code="RUNTIME_LOCK_UNVERIFIED", lock_held=None)
    identity, error = parse_identity(
        document,
        expected_data_root=data_root,
        expected_package_root=package_root,
        expected_package_version=package_version or "1.0.1",
    )
    if identity is None:
        return Discovery("unverified", None, code=error, lock_held=True)
    if not manager_process_matches(
        identity, expected_image=expected_supervisor_image(package_root, frozen=frozen)
    ):
        return Discovery("unverified", None, code="RUNTIME_IDENTITY_UNVERIFIED", lock_held=True)
    if identity.state == "ready" and check_readiness:
        health_id = _health_runtime_id(api_port, timeout=readiness_timeout)
        if health_id != identity.runtime_id:
            return Discovery(
                "degraded",
                identity,
                code="RUNTIME_READINESS_MISMATCH",
                lock_held=True,
            )
    if identity.state == "failed":
        return Discovery(
            "failed",
            identity,
            code=identity.failure_code or "RUNTIME_START_FAILED",
            lock_held=True,
        )
    if identity.state == "shutdown-failed":
        return Discovery(
            "shutdown-failed",
            identity,
            code=identity.failure_code or "GRACEFUL_STOP_TIMEOUT",
            lock_held=True,
        )
    return Discovery(identity.state, identity, lock_held=True)


def status_payload(discovery: Discovery) -> dict[str, object]:
    """Sanitized machine-readable status for the planned business CLI."""
    identity = discovery.identity
    return {
        "schema": STATUS_SCHEMA,
        "state": discovery.state,
        "verified": discovery.verified,
        "runtimeId": identity.runtime_id if identity is not None else None,
        "managerPid": identity.manager_pid if identity is not None else None,
        "packageVersion": identity.package_version if identity is not None else None,
        "url": identity.url if identity is not None else None,
        "services": dict(identity.services) if identity is not None else {},
        "failureCode": (
            discovery.code
            if discovery.code is not None
            else (identity.failure_code if identity is not None else None)
        ),
        "failureService": identity.failure_service if identity is not None else None,
        "staleStatus": discovery.stale_status,
    }


def _detached_command(script_path: Path | None) -> list[str]:
    if getattr(sys, "frozen", False):
        return [sys.executable, "start"]
    if script_path is None:
        raise RuntimeControlError(
            "RUNTIME_LAUNCH_UNAVAILABLE",
            "The source supervisor entry point could not be resolved.",
        )
    return [sys.executable, "-X", "utf8", str(script_path), "start"]


def _detached_environment(paths: object) -> dict[str, str]:
    environment = dict(os.environ)
    data_root = Path(getattr(paths, "data_root"))
    package_root = Path(getattr(paths, "package_root"))
    if getattr(sys, "frozen", False):
        if data_root.name != "Projecta":
            raise RuntimeControlError(
                "RUNTIME_INSTANCE_MISMATCH",
                "The packaged supervisor only supports the per-user Projecta data root.",
            )
        environment["LOCALAPPDATA"] = str(data_root.parent)
        environment.pop("PROJECTA_LAUNCHER_PACKAGE_ROOT", None)
        environment.pop("PROJECTA_LAUNCHER_DATA_ROOT", None)
    else:
        environment["PROJECTA_LAUNCHER_PACKAGE_ROOT"] = str(package_root)
        environment["PROJECTA_LAUNCHER_DATA_ROOT"] = str(data_root)
    return environment


def spawn_detached_supervisor(paths: object, *, script_path: Path | None = None) -> subprocess.Popen[bytes]:
    """Start the existing supervisor in its own detached process group.

    The supervisor keeps its kill-on-close Job Object for the service tree, so a
    supervisor crash still reaps its services even when the starting client has
    already exited.  ``CREATE_BREAKAWAY_FROM_JOB`` is attempted first so a
    client's own job cannot take the runtime down with it; Windows refuses
    breakaway from a non-breakaway job, in which case the same detached start is
    retried without that flag.
    """
    command = _detached_command(script_path)
    environment = _detached_environment(paths)
    base = {
        "args": command,
        "cwd": str(getattr(paths, "package_root")),
        "env": environment,
        "stdin": subprocess.DEVNULL,
        "stdout": subprocess.DEVNULL,
        "stderr": subprocess.DEVNULL,
        "close_fds": True,
    }
    flags = _DETACHED_PROCESS | _CREATE_NEW_PROCESS_GROUP | _CREATE_BREAKAWAY_FROM_JOB
    try:
        return subprocess.Popen(creationflags=flags, **base)
    except OSError:
        return subprocess.Popen(
            creationflags=_DETACHED_PROCESS | _CREATE_NEW_PROCESS_GROUP,
            **base,
        )


def start_detached(
    paths: object,
    *,
    api_port: int = DEFAULT_API_PORT,
    package_version: str | None = None,
    script_path: Path | None = None,
    deadline: float = 180.0,
    poll_interval: float = 0.5,
    spawn: Callable[[], subprocess.Popen[bytes]] | None = None,
    discover_fn: Callable[[], Discovery] | None = None,
    clock: Callable[[], float] = time.monotonic,
    sleep: Callable[[float], None] = time.sleep,
) -> StartOutcome:
    """Explicitly start or attach, then return once the shared runtime is ready.

    A business/status call never reaches this function.  Discovery is re-run
    after the spawn instead of trusting the child: when two clients start at
    the same time, the loser observes the winner's published identity and
    returns it rather than creating a second tree.
    """
    discover_fn = discover_fn or (
        lambda: discover(
            paths,
            api_port=api_port,
            package_version=package_version,
        )
    )
    current = discover_fn()
    if current.state == "ready":
        return StartOutcome(current, False)
    if current.state == "unverified":
        raise RuntimeControlError(
            current.code or "RUNTIME_IDENTITY_UNVERIFIED",
            "The shared runtime identity could not be verified; no start was attempted.",
        )
    if current.active and current.state in {"failed", "shutdown-failed"}:
        raise RuntimeControlError(
            current.code or "RUNTIME_START_FAILED",
            "The existing shared runtime is not ready; stop it before starting again.",
        )
    spawned = False
    child: subprocess.Popen[bytes] | None = None
    if not current.active:
        child = (spawn or (lambda: spawn_detached_supervisor(paths, script_path=script_path)))()
        spawned = True
    started = clock()
    last = current
    while clock() - started < deadline:
        last = discover_fn()
        if last.state == "ready":
            return StartOutcome(last, spawned)
        if last.state == "unverified":
            raise RuntimeControlError(
                last.code or "RUNTIME_IDENTITY_UNVERIFIED",
                "The shared runtime identity could not be verified after start.",
            )
        if last.active and last.state in {"failed", "shutdown-failed"}:
            raise RuntimeControlError(
                last.code or "RUNTIME_START_FAILED",
                "The shared runtime reported a finite startup failure.",
            )
        if child is not None and child.poll() is not None:
            # The child may have lost the race to another starter; a ready
            # discovery wins, otherwise this start produced no usable runtime.
            final = discover_fn()
            if final.state == "ready":
                return StartOutcome(final, spawned)
            raise RuntimeControlError(
                final.code or "RUNTIME_START_FAILED",
                "The supervisor exited before publishing a ready runtime.",
            )
        sleep(poll_interval)
    raise RuntimeControlError(
        last.code or "SERVICE_READINESS_TIMEOUT",
        "The shared runtime did not become ready before the start deadline.",
    )
