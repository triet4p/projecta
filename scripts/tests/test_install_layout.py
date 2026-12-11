"""Two-entry-point install layout transaction tests.

The installer owns a stable ``cli`` directory (the only directory it
adds to the per-user PATH) and an active-package pointer beside the
CLI binary there. These tests drive that transaction against a
file-backed PATH store in throwaway directories: fresh install,
repeat install, upgrade, rollback on failure, and ownership-checked
uninstall for the current and a superseded previous version. Nothing
here touches the owner profile or HKCU.
"""

from __future__ import annotations

import hashlib
import json
import os
import subprocess
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))

import install_layout as layout


def _package(base: Path, version: str, cli_bytes: bytes) -> Path:
    package = base / version
    (package / "cli").mkdir(parents=True)
    (package / "cli" / "projecta.exe").write_bytes(cli_bytes)
    (package / "runtime-manifest.json").write_bytes(
        json.dumps({"projectaVersion": version}).encode("utf-8") + b"\n"
    )
    return package


def _layout(tmp_path: Path):
    cli_dir = tmp_path / "Programs" / "Projecta" / "cli"
    store_path = tmp_path / "path-store.json"
    store = layout.JsonPathStore(store_path)
    other = str(tmp_path / "Other Tools")
    store.write_entries([other, r"C:\Windows\System32"])
    return cli_dir, store, other


def _pointer(cli_dir: Path) -> dict:
    return json.loads((cli_dir / layout.POINTER_NAME).read_text(encoding="utf-8"))


def test_fresh_install_copies_cli_writes_pointer_and_adds_path_once(tmp_path: Path) -> None:
    cli_dir, store, other = _layout(tmp_path)
    package = _package(tmp_path / "Programs" / "Projecta", "1.0.1", b"cli-v101")

    pointer = layout.install_layout(package, cli_dir, store)
    assert pointer["projectaVersion"] == "1.0.1"

    assert (cli_dir / "projecta.exe").read_bytes() == b"cli-v101"
    assert pointer["packageRoot"] == str(package.resolve())
    assert pointer["runtimeManifestSha256"] == hashlib.sha256(
        (package / "runtime-manifest.json").read_bytes()
    ).hexdigest()
    assert pointer["cliSha256"] == hashlib.sha256(b"cli-v101").hexdigest()
    assert pointer["formatVersion"] == 1
    assert store.read_entries() == [other, r"C:\Windows\System32", str(cli_dir)]
    assert _pointer(cli_dir) == pointer


def test_repeat_install_and_upgrade_keep_single_path_entry(tmp_path: Path) -> None:
    cli_dir, store, _other = _layout(tmp_path)
    programs = tmp_path / "Programs" / "Projecta"
    first = _package(programs, "1.0.0", b"cli-v100")
    second = _package(programs, "1.0.1", b"cli-v101")

    layout.install_layout(first, cli_dir, store)
    layout.install_layout(first, cli_dir, store)
    layout.install_layout(second, cli_dir, store)

    entries = store.read_entries()
    assert entries.count(str(cli_dir)) == 1
    assert (cli_dir / "projecta.exe").read_bytes() == b"cli-v101"
    assert _pointer(cli_dir)["packageRoot"] == str(second.resolve())


def test_install_with_wrong_manifest_digest_refuses_before_touching_layout(tmp_path: Path) -> None:
    cli_dir, store, _other = _layout(tmp_path)
    package = _package(tmp_path / "Programs" / "Projecta", "1.0.1", b"cli-v101")

    with pytest.raises(layout.LayoutError, match="pinned target digest"):
        layout.install_layout(package, cli_dir, store, manifest_sha256="0" * 64)

    assert not (cli_dir / "projecta.exe").exists()
    assert not (cli_dir / layout.POINTER_NAME).exists()


class _FailingStore:
    """PATH store whose writes always fail, after a readable snapshot."""

    def __init__(self, entries: list[str]) -> None:
        self._entries = entries

    def read_entries(self) -> list[str]:
        return list(self._entries)

    def write_entries(self, entries) -> None:
        raise OSError("simulated PATH write failure")


def test_failed_activation_restores_previous_cli_and_pointer(tmp_path: Path) -> None:
    cli_dir, store, _other = _layout(tmp_path)
    programs = tmp_path / "Programs" / "Projecta"
    first = _package(programs, "1.0.0", b"cli-v100")
    second = _package(programs, "1.0.1", b"cli-v101")
    layout.install_layout(first, cli_dir, store)
    cli_before = (cli_dir / "projecta.exe").read_bytes()
    pointer_before = (cli_dir / layout.POINTER_NAME).read_bytes()

    failing = _FailingStore([entry for entry in store.read_entries() if entry != str(cli_dir)])
    with pytest.raises(layout.LayoutError, match="rolled back"):
        layout.install_layout(second, cli_dir, failing)

    assert (cli_dir / "projecta.exe").read_bytes() == cli_before
    assert (cli_dir / layout.POINTER_NAME).read_bytes() == pointer_before


def test_failed_activation_without_previous_install_leaves_no_stable_cli(tmp_path: Path) -> None:
    cli_dir, _store, _other = _layout(tmp_path)
    package = _package(tmp_path / "Programs" / "Projecta", "1.0.1", b"cli-v101")

    with pytest.raises(layout.LayoutError, match="rolled back"):
        layout.install_layout(package, cli_dir, _FailingStore([r"C:\Windows"]))

    assert not (cli_dir / "projecta.exe").exists()
    assert not (cli_dir / layout.POINTER_NAME).exists()


def test_uninstall_current_version_removes_only_owned_stable_cli(tmp_path: Path) -> None:
    cli_dir, store, other = _layout(tmp_path)
    package = _package(tmp_path / "Programs" / "Projecta", "1.0.1", b"cli-v101")
    layout.install_layout(package, cli_dir, store)

    removed = layout.uninstall_layout(package, cli_dir, store)

    assert removed is True
    assert not (cli_dir / "projecta.exe").exists()
    assert not (cli_dir / layout.POINTER_NAME).exists()
    assert store.read_entries() == [other, r"C:\Windows\System32"]


def test_uninstall_previous_version_after_upgrade_leaves_current_layout(tmp_path: Path) -> None:
    cli_dir, store, _other = _layout(tmp_path)
    programs = tmp_path / "Programs" / "Projecta"
    first = _package(programs, "1.0.0", b"cli-v100")
    second = _package(programs, "1.0.1", b"cli-v101")
    layout.install_layout(first, cli_dir, store)
    layout.install_layout(second, cli_dir, store)
    entries_before = store.read_entries()

    removed = layout.uninstall_layout(first, cli_dir, store)

    assert removed is False
    assert (cli_dir / "projecta.exe").read_bytes() == b"cli-v101"
    assert _pointer(cli_dir)["packageRoot"] == str(second.resolve())
    assert store.read_entries() == entries_before


def test_uninstall_without_pointer_removes_cli_only_on_digest_match(tmp_path: Path) -> None:
    cli_dir, store, _other = _layout(tmp_path)
    package = _package(tmp_path / "Programs" / "Projecta", "1.0.1", b"cli-v101")
    other_package = _package(tmp_path / "Programs" / "Projecta", "1.0.0", b"cli-v100")
    layout.install_layout(package, cli_dir, store)
    (cli_dir / layout.POINTER_NAME).unlink()

    assert layout.uninstall_layout(other_package, cli_dir, store) is False
    assert (cli_dir / "projecta.exe").exists()

    assert layout.uninstall_layout(package, cli_dir, store) is True
    assert not (cli_dir / "projecta.exe").exists()


def test_path_entry_matching_ignores_case_trailing_separator_and_dotdot(tmp_path: Path) -> None:
    cli_dir = tmp_path / "Programs" / "Projecta" / "cli"
    entries = [str(cli_dir).upper() + "\\", str(tmp_path / "Programs" / "Projecta" / "x" / ".." / "cli")]

    assert layout.add_path_entry(entries, cli_dir) == entries
    assert layout.remove_path_entry(entries, cli_dir) == []


def test_layout_cli_installs_and_refuses_digest_mismatch(tmp_path: Path) -> None:
    cli_dir, _store, _other = _layout(tmp_path)
    store_path = tmp_path / "path-store.json"
    package = _package(tmp_path / "Programs" / "Projecta", "1.0.1", b"cli-v101")
    script = str(ROOT / "scripts" / "install_layout.py")

    installed = subprocess.run(
        [
            sys.executable,
            script,
            "install",
            "--package-root",
            str(package),
            "--cli-dir",
            str(cli_dir),
            "--path-store-file",
            str(store_path),
        ],
        capture_output=True,
        text=True,
        check=False,
    )
    assert installed.returncode == 0, installed.stderr
    assert (cli_dir / "projecta.exe").read_bytes() == b"cli-v101"

    refused = subprocess.run(
        [
            sys.executable,
            script,
            "install",
            "--package-root",
            str(package),
            "--cli-dir",
            str(cli_dir),
            "--path-store-file",
            str(store_path),
            "--manifest-sha256",
            "0" * 64,
        ],
        capture_output=True,
        text=True,
        check=False,
    )
    assert refused.returncode == 2
    assert "pinned target digest" in refused.stderr


RELEASE_CLI = ROOT / "apps" / "cli" / "target" / "release" / "projecta.exe"


@pytest.mark.skipif(
    os.name != "nt" or not RELEASE_CLI.is_file(),
    reason="the built release CLI binary is required for the cross-side pointer check",
)
def test_helper_written_pointer_is_accepted_by_installed_cli(tmp_path: Path) -> None:
    """The pointer install_layout.py writes drives real CLI supervisor choice.

    With the helper-written pointer intact, `runtime start` from the
    stable CLI attempts the packaged supervisor in the pointed package
    (a text marker here, so spawn fails with RUNTIME_LAUNCH_UNAVAILABLE).
    After the package manifest is tampered, the same binary rejects the
    pointer and falls back to the source supervisor marker in an
    ancestor directory (RUNTIME_START_FAILED when it exits). The two
    distinct failures prove the installed CLI accepted the helper's
    pointer fields - including projectaVersion - end to end.
    """
    programs = tmp_path / "Programs" / "Projecta"
    package = programs / "1.0.1"
    (package / "cli").mkdir(parents=True)
    (package / "cli" / "projecta.exe").write_bytes(RELEASE_CLI.read_bytes())
    (package / "ProjectaLocal.exe").write_bytes(b"not a real supervisor\n")
    manifest_path = package / "runtime-manifest.json"
    manifest_path.write_bytes(b'{"projectaVersion":"1.0.1"}\n')
    marker_scripts = tmp_path / "Programs" / "scripts"
    marker_scripts.mkdir(parents=True)
    (marker_scripts / "projecta_local.py").write_bytes(b"")
    (marker_scripts / "projecta_runtime.py").write_bytes(b"")
    data_root = tmp_path / "Projecta"
    data_root.mkdir()
    cli_dir = programs / "cli"
    store = layout.JsonPathStore(tmp_path / "path-store.json")
    store.write_entries([])

    pointer = layout.install_layout(package, cli_dir, store)
    assert pointer["projectaVersion"] == "1.0.1"
    on_disk = json.loads((cli_dir / layout.POINTER_NAME).read_text(encoding="utf-8"))
    assert on_disk["projectaVersion"] == "1.0.1"

    env = {
        key: value
        for key, value in os.environ.items()
        if key not in {
            "PROJECTA_DESKTOP_PACKAGE_ROOT",
            "PROJECTA_LAUNCHER_PACKAGE_ROOT",
            "PROJECTA_LAUNCHER_DATA_ROOT",
        }
    }
    env["PROJECTA_LAUNCHER_DATA_ROOT"] = str(data_root)
    stable_cli = cli_dir / "projecta.exe"

    def runtime_start() -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            [str(stable_cli), "runtime", "start", "--format", "json"],
            capture_output=True,
            text=True,
            env=env,
            cwd=str(ROOT),
            timeout=120,
            check=False,
        )

    accepted = runtime_start()
    assert accepted.returncode == 8, accepted.stdout + accepted.stderr
    assert "RUNTIME_LAUNCH_UNAVAILABLE" in accepted.stdout
    assert "No packaged or source supervisor was found" not in accepted.stdout

    with manifest_path.open("ab") as stream:
        stream.write(b"tamper")
    rejected = runtime_start()
    assert rejected.returncode == 3, rejected.stdout + rejected.stderr
    assert "RUNTIME_START_FAILED" in rejected.stdout
