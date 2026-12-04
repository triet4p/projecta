from __future__ import annotations

import base64
import hashlib
import json
import sqlite3
import subprocess
import sys
from collections.abc import Mapping
from dataclasses import dataclass
from pathlib import Path
from cryptography.hazmat.primitives import serialization
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey

import pytest

SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))

import projecta_local as launcher
import projecta_upgrade as upgrade


SOURCE_RUNTIME_VERSIONS = {
    "python": "3.12.10",
    "java": "21.0.12.1+1",
    "fuseki": "6.2.0",
    "postgresql": "16.15",
}

_PACKAGE_FILES = (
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


@dataclass(frozen=True)
class MigrationCase:
    paths: launcher.ProjectaPaths
    source_root: Path
    source_manifest: dict[str, object]
    target_manifest: dict[str, object]
    original_state: dict[str, bytes]


def _write_installer_confirmation(case: MigrationCase) -> None:
    policy = case.target_manifest["upgradeMigrations"][0]
    source = policy["source"]
    target = case.target_manifest
    content = "\n".join(
        (
            "formatVersion=1",
            f"sourceProjectaVersion={source['projectaVersion']}",
            f"targetProjectaVersion={target['projectaVersion']}",
            f"sourcePublicKeyFingerprint={upgrade.V100_SOURCE_PUBLIC_KEY_FINGERPRINT}",
            f"targetPublicKeyFingerprint={target['publicKeyFingerprint']}",
            f"sourceManifestSha256={source['runtimeManifestSha256']}",
            f"targetManifestSha256={hashlib.sha256(case.paths.runtime_manifest.read_bytes()).hexdigest()}",
        )
    ) + "\n"
    (case.paths.package_root.parent / upgrade.INSTALLER_CONFIRMATION_FILE).write_text(
        content, encoding="ascii"
    )

def _write_signed_package(
    root: Path,
    *,
    version: str,
    runtime_versions: dict[str, str],
    private_key: Ed25519PrivateKey,
    migrations: list[dict[str, object]] | None = None,
) -> dict[str, object]:
    for index, relative in enumerate(_PACKAGE_FILES):
        path = root / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        if relative == "Projecta.exe":
            path.write_bytes(b"MZ" + b"\x00" * 58 + b"\x40\x00\x00\x00" + b"PE\0\0" + b"\x64\x86")
        elif relative == "runtime/vc-runtime-policy.json":
            path.write_text(json.dumps(launcher.VC_RUNTIME_PREREQUISITE), encoding="utf-8")
        elif relative == "runtime/webview2-runtime-policy.json":
            path.write_text(json.dumps(launcher.WEBVIEW2_RUNTIME_PREREQUISITE), encoding="utf-8")
        else:
            path.write_bytes(f"signed test input {index}\n".encode())
    files = [
        {
            "path": relative,
            "size": (root / relative).stat().st_size,
            "sha256": hashlib.sha256((root / relative).read_bytes()).hexdigest(),
        }
        for relative in _PACKAGE_FILES
    ]
    public_key = private_key.public_key().public_bytes(
        encoding=serialization.Encoding.Raw,
        format=serialization.PublicFormat.Raw,
    )
    fingerprint = hashlib.sha256(public_key).hexdigest()
    manifest: dict[str, object] = {
        "formatVersion": 1,
        "projectaVersion": version,
        "dataContractVersion": 1,
        "releaseEligible": True,
        "distributionChannel": "signed-release",
        "signatureAlgorithm": "Ed25519",
        "runtimeVersions": runtime_versions,
        "vcRuntimePrerequisite": dict(launcher.VC_RUNTIME_PREREQUISITE),
        "webview2RuntimePrerequisite": dict(launcher.WEBVIEW2_RUNTIME_PREREQUISITE),
        "noticeFiles": ["THIRD-PARTY-NOTICES.md"],
        "publicKeyFingerprint": fingerprint,
        "files": files,
    }
    if migrations is not None:
        manifest["upgradeMigrations"] = migrations
    manifest_bytes = (json.dumps(manifest, indent=2) + "\n").encode("utf-8")
    (root / "runtime-manifest.json").write_bytes(manifest_bytes)
    (root / "runtime-manifest.sig").write_bytes(base64.b64encode(private_key.sign(manifest_bytes)) + b"\n")
    return manifest


def _capture_state(paths: launcher.ProjectaPaths) -> dict[str, bytes]:
    files = [path for path in paths.data.rglob("*") if path.is_file()]
    files.extend((paths.local_config, paths.installation_config, paths.protected_secrets))
    return {path.relative_to(paths.data_root).as_posix(): path.read_bytes() for path in files}


def _seed_state(paths: launcher.ProjectaPaths, *, version: str, runtime_versions: dict[str, str]) -> None:
    paths.ensure_user_directories()
    (paths.data / "postgres" / "PG_VERSION").write_text("16\n", encoding="ascii")
    (paths.data / "postgres" / "base" / "project.bin").parent.mkdir(parents=True, exist_ok=True)
    (paths.data / "postgres" / "base" / "project.bin").write_bytes(b"postgres sentinel")
    (paths.data / "fuseki" / "databases" / "projecta" / "tdb-data").mkdir(parents=True, exist_ok=True)
    (paths.data / "fuseki" / "databases" / "projecta" / "tdb-data" / "store.trig").write_bytes(b"tdb2 sentinel")
    (paths.data / "evidence" / "objects" / "sha256").mkdir(parents=True, exist_ok=True)
    (paths.data / "evidence" / "objects" / "sha256" / "ab").write_bytes(b"evidence sentinel")
    (paths.data / "imports").mkdir(parents=True, exist_ok=True)
    (paths.data / "imports" / "receipts.json").write_text('{"receipt":"kept"}\n', encoding="utf-8")
    (paths.data / "setup-registry").mkdir(parents=True, exist_ok=True)
    (paths.data / "setup-registry" / "teams.json").write_text('{"setup":"kept"}\n', encoding="utf-8")
    catalog = paths.data / "sqlite" / "catalog.db"
    connection = sqlite3.connect(catalog)
    try:
        connection.execute("CREATE TABLE projects (project_id TEXT PRIMARY KEY)")
        connection.execute("INSERT INTO projects (project_id) VALUES (?)", ("fixture-project",))
        connection.commit()
    finally:
        connection.close()
    paths.local_config.write_text("{}\n", encoding="utf-8")
    paths.protected_secrets.write_bytes(b"same-user DPAPI test blob")
    paths.installation_config.write_text(
        json.dumps(
            {
                "formatVersion": 1,
                "projectaVersion": version,
                "runtimeVersions": runtime_versions,
                "dataContractVersion": 1,
                "installedAt": "2026-10-15T00:00:00Z",
            },
            indent=2,
        )
        + "\n",
        encoding="utf-8",
    )


def _prepare_migration_case(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> MigrationCase:

    local_app_data = tmp_path / "local-app-data"
    monkeypatch.setenv("LOCALAPPDATA", str(local_app_data))
    programs_root = local_app_data / "Programs" / "Projecta"
    source_root = programs_root / "1.0.0"
    source_root.mkdir(parents=True)
    candidate_root = tmp_path / "candidate"
    candidate_root.mkdir()
    source_private_key = Ed25519PrivateKey.generate()
    source_public_key = source_private_key.public_key().public_bytes(
        encoding=serialization.Encoding.Raw,
        format=serialization.PublicFormat.Raw,
    )
    candidate_private_key = Ed25519PrivateKey.generate()
    candidate_public_key = candidate_private_key.public_key().public_bytes(
        encoding=serialization.Encoding.Raw,
        format=serialization.PublicFormat.Raw,
    )
    monkeypatch.setattr(
        upgrade, "V100_SOURCE_PUBLIC_KEY_B64", base64.b64encode(source_public_key).decode("ascii")
    )
    monkeypatch.setattr(
        upgrade, "V100_SOURCE_PUBLIC_KEY_FINGERPRINT", hashlib.sha256(source_public_key).hexdigest()
    )
    monkeypatch.setattr(
        launcher, "RELEASE_UPDATE_PUBLIC_KEY_B64", base64.b64encode(candidate_public_key).decode("ascii")
    )

    source_manifest = _write_signed_package(
        source_root,
        version="1.0.0",
        runtime_versions=SOURCE_RUNTIME_VERSIONS,
        private_key=source_private_key,
    )
    migration_policy = json.loads(json.dumps(launcher.UPGRADE_MIGRATIONS))
    migration_policy[0]["source"]["runtimeManifestSha256"] = hashlib.sha256(
        (source_root / "runtime-manifest.json").read_bytes()
    ).hexdigest()
    monkeypatch.setattr(launcher, "UPGRADE_MIGRATIONS", migration_policy)
    target_manifest = _write_signed_package(
        candidate_root,
        version="1.0.1",
        runtime_versions=dict(launcher.RUNTIME_VERSIONS),
        private_key=candidate_private_key,
        migrations=migration_policy,
    )
    paths = launcher.ProjectaPaths(candidate_root, local_app_data / "Projecta")
    _seed_state(paths, version="1.0.0", runtime_versions=SOURCE_RUNTIME_VERSIONS)

    def load_manifest(
        selected_paths: launcher.ProjectaPaths,
        *,
        expected_project_version: str = launcher.APP_VERSION,
    ) -> dict[str, object]:
        if selected_paths.package_root == source_root:
            return source_manifest
        assert selected_paths.package_root == candidate_root
        assert expected_project_version == launcher.APP_VERSION
        return target_manifest

    monkeypatch.setattr(launcher, "load_runtime_manifest", load_manifest)
    monkeypatch.setattr(launcher, "_require_supported_windows_x64", lambda: None)
    monkeypatch.setattr(launcher, "read_workspace_config", lambda path: object())
    monkeypatch.setattr(launcher, "unprotect_runtime_secrets", lambda path: object())
    monkeypatch.setattr(launcher, "PORTS", {"unused": 0})
    monkeypatch.setattr(launcher, "_exclusive_loopback_port", lambda port: True)
    case = MigrationCase(paths, source_root, source_manifest, target_manifest, _capture_state(paths))
    _write_installer_confirmation(case)
    return case


def _mock_old_runtime_backup(case: MigrationCase, monkeypatch: pytest.MonkeyPatch) -> list[str]:
    source_paths = launcher.ProjectaPaths(case.source_root, case.paths.data_root)
    calls: list[str] = []

    def run(command: list[str], **options: object) -> subprocess.CompletedProcess[str]:
        assert command == [str(case.source_root / "ProjectaLocal.exe"), "backup", "create"]
        assert options["cwd"] == case.source_root
        environment = options["env"]
        assert isinstance(environment, dict)
        assert environment["LOCALAPPDATA"] == str(case.paths.data_root.parent)
        assert "PROJECTA_LLM_API_KEY" not in environment
        assert "PROJECTA_LAUNCHER_PACKAGE_ROOT" not in environment
        calls.append("backup")
        backup_id = launcher.BackupManager(source_paths).create()
        backup_manifest = case.paths.backups / backup_id / "manifest.json"
        legacy = json.loads(backup_manifest.read_text(encoding="utf-8"))
        legacy.pop("dataContractVersion", None)
        backup_manifest.write_text(json.dumps(legacy, indent=2) + "\n", encoding="utf-8")
        return subprocess.CompletedProcess(command, 0, f"Snapshot created: {backup_id}\n", "")

    monkeypatch.setenv("PROJECTA_LLM_API_KEY", "must-not-be-inherited")
    monkeypatch.setattr(upgrade.subprocess, "run", run)
    return calls


def test_exact_release_migration_snapshots_and_preserves_local_state(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    case = _prepare_migration_case(tmp_path, monkeypatch)
    calls = _mock_old_runtime_backup(case, monkeypatch)

    backup_id = upgrade.migrate_installation(case.paths, case.target_manifest, launcher)

    assert backup_id is not None
    assert calls == ["backup"]
    installation = json.loads(case.paths.installation_config.read_text(encoding="utf-8"))
    assert installation["projectaVersion"] == "1.0.1"
    assert installation["runtimeVersions"] == launcher.RUNTIME_VERSIONS
    assert installation["dataContractVersion"] == 1
    assert installation["migration"]["formatVersion"] == 1
    assert installation["migration"]["migrationId"] == "java-runtime-25"
    assert installation["migration"]["source"]["projectaVersion"] == "1.0.0"
    assert installation["migration"]["target"]["projectaVersion"] == "1.0.1"
    assert installation["migration"]["snapshotId"] == backup_id

    current = _capture_state(case.paths)
    for path, content in case.original_state.items():
        if path != "config/installation.json":
            assert current[path] == content
    connection = sqlite3.connect(case.paths.data / "sqlite" / "catalog.db")
    try:
        assert connection.execute("SELECT project_id FROM projects").fetchone() == ("fixture-project",)
    finally:
        connection.close()

    source_backup = json.loads((case.paths.backups / backup_id / "manifest.json").read_text(encoding="utf-8"))
    assert source_backup["projectaVersion"] == "1.0.0"
    assert source_backup["runtimeVersions"] == SOURCE_RUNTIME_VERSIONS
    assert "dataContractVersion" not in source_backup

    previous = launcher.BackupManager(case.paths).restore(backup_id)
    assert previous.is_dir()
    previous_installation = json.loads((previous / "config" / "installation.json").read_text(encoding="utf-8"))
    assert previous_installation["projectaVersion"] == "1.0.1"
    assert _capture_state(case.paths) == case.original_state
    source_manager = object.__new__(launcher.RuntimeManager)
    source_manager.paths = case.paths
    source_manager.manifest = case.source_manifest
    source_manager.workspace = object()
    source_manager.secrets = object()
    source_manager._validate_installation()
    candidate_manager = object.__new__(launcher.RuntimeManager)
    candidate_manager.paths = case.paths
    candidate_manager.manifest = case.target_manifest
    candidate_manager.workspace = object()
    candidate_manager.secrets = object()
    with pytest.raises(launcher.RuntimeFailure) as old_candidate:
        candidate_manager._validate_installation()
    assert old_candidate.value.code == "UPDATE_RECOVERY_REQUIRED"


def test_source_signature_uses_the_pinned_v100_identity(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    case = _prepare_migration_case(tmp_path, monkeypatch)
    with pytest.raises(launcher.RuntimeFailure) as candidate_key_failure:
        upgrade.verify_update_package(case.source_root, launcher)
    assert candidate_key_failure.value.code == "UPDATE_SIGNATURE_INVALID"
    source_manifest = upgrade.verify_update_package(
        case.source_root,
        launcher,
        trusted_public_key=base64.b64decode(upgrade.V100_SOURCE_PUBLIC_KEY_B64),
    )
    assert source_manifest["publicKeyFingerprint"] == upgrade.V100_SOURCE_PUBLIC_KEY_FINGERPRINT
    candidate_manifest = upgrade.verify_update_package(case.paths.package_root, launcher)
    assert candidate_manifest["publicKeyFingerprint"] != source_manifest["publicKeyFingerprint"]


def test_signed_migration_requires_the_installer_confirmation(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    case = _prepare_migration_case(tmp_path, monkeypatch)
    (case.paths.package_root.parent / upgrade.INSTALLER_CONFIRMATION_FILE).unlink()
    before = _capture_state(case.paths)
    monkeypatch.setattr(upgrade.subprocess, "run", lambda *args, **kwargs: pytest.fail("missing consent invoked backup"))

    with pytest.raises(launcher.RuntimeFailure) as failure:
        upgrade.migrate_installation(case.paths, case.target_manifest, launcher)

    assert failure.value.code == "UPDATE_INSTALLER_CONFIRMATION_REQUIRED"
    assert _capture_state(case.paths) == before
    assert not list(case.paths.backups.glob("*/manifest.json"))


def test_v100_migration_refuses_a_source_signed_by_another_key(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    case = _prepare_migration_case(tmp_path, monkeypatch)
    wrong_key = Ed25519PrivateKey.generate()
    manifest_bytes = (case.source_root / "runtime-manifest.json").read_bytes()
    (case.source_root / "runtime-manifest.sig").write_bytes(
        base64.b64encode(wrong_key.sign(manifest_bytes)) + b"\n"
    )
    before = _capture_state(case.paths)
    monkeypatch.setattr(upgrade.subprocess, "run", lambda *args, **kwargs: pytest.fail("invalid source invoked backup"))

    with pytest.raises(launcher.RuntimeFailure) as failure:
        upgrade.migrate_installation(case.paths, case.target_manifest, launcher)

    assert failure.value.code == "UPDATE_SIGNATURE_INVALID"
    assert _capture_state(case.paths) == before
    assert not list(case.paths.backups.glob("*/manifest.json"))

def test_unknown_source_tuple_refuses_without_creating_a_snapshot(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    case = _prepare_migration_case(tmp_path, monkeypatch)
    installation = json.loads(case.paths.installation_config.read_text(encoding="utf-8"))
    installation["runtimeVersions"]["python"] = "3.12.11"
    case.paths.installation_config.write_text(json.dumps(installation, indent=2) + "\n", encoding="utf-8")
    before = _capture_state(case.paths)
    monkeypatch.setattr(upgrade.subprocess, "run", lambda *args, **kwargs: pytest.fail("unapproved tuple invoked backup"))

    with pytest.raises(launcher.RuntimeFailure) as failure:
        upgrade.migrate_installation(case.paths, case.target_manifest, launcher)

    assert failure.value.code == "UPDATE_RECOVERY_REQUIRED"
    assert _capture_state(case.paths) == before
    assert not list(case.paths.backups.glob("*/manifest.json"))


def test_interrupted_migration_before_commit_keeps_v1_data_and_record(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    case = _prepare_migration_case(tmp_path, monkeypatch)
    _mock_old_runtime_backup(case, monkeypatch)
    record_before = case.paths.installation_config.read_bytes()
    original_atomic_json = launcher.atomic_json

    def fail_before_commit(path: Path, value: Mapping[str, object]) -> None:
        if path == case.paths.installation_config:
            raise OSError("simulated interruption before record replacement")
        original_atomic_json(path, value)

    monkeypatch.setattr(launcher, "atomic_json", fail_before_commit)
    with pytest.raises(launcher.RuntimeFailure) as failure:
        upgrade.migrate_installation(case.paths, case.target_manifest, launcher)

    assert failure.value.code == "UPDATE_MIGRATION_FAILED"
    assert case.paths.installation_config.read_bytes() == record_before
    current = _capture_state(case.paths)
    for path, content in case.original_state.items():
        assert current[path] == content
    assert len(list(case.paths.backups.glob("*/manifest.json"))) == 1
    monkeypatch.setattr(launcher, "atomic_json", original_atomic_json)


def test_interrupted_migration_after_commit_keeps_candidate_and_rejects_v1_runtime(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    case = _prepare_migration_case(tmp_path, monkeypatch)
    _mock_old_runtime_backup(case, monkeypatch)
    original_atomic_json = launcher.atomic_json

    def commit_then_interrupt(path: Path, value: Mapping[str, object]) -> None:
        original_atomic_json(path, value)
        if path == case.paths.installation_config:
            raise OSError("simulated interruption after atomic record replacement")

    monkeypatch.setattr(launcher, "atomic_json", commit_then_interrupt)
    with pytest.raises(launcher.RuntimeFailure) as failure:
        upgrade.migrate_installation(case.paths, case.target_manifest, launcher)

    assert failure.value.code == "UPDATE_COMMITTED_RECOVERY_REQUIRED"
    candidate_manager = object.__new__(launcher.RuntimeManager)
    candidate_manager.paths = case.paths
    candidate_manager.manifest = case.target_manifest
    candidate_manager.workspace = object()
    candidate_manager.secrets = object()
    candidate_manager._validate_installation()

    source_manager = object.__new__(launcher.RuntimeManager)
    source_manager.paths = case.paths
    source_manager.manifest = case.source_manifest
    source_manager.workspace = object()
    source_manager.secrets = object()
    with pytest.raises(launcher.RuntimeFailure) as old_runtime:
        source_manager._validate_installation()
    assert old_runtime.value.code == "UPDATE_RECOVERY_REQUIRED"


def test_fresh_install_migration_command_does_not_create_workspace_state(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    candidate = tmp_path / "candidate"
    candidate.mkdir()
    private_key = Ed25519PrivateKey.generate()
    public_key = private_key.public_key().public_bytes(
        encoding=serialization.Encoding.Raw,
        format=serialization.PublicFormat.Raw,
    )
    monkeypatch.setattr(launcher, "RELEASE_UPDATE_PUBLIC_KEY_B64", base64.b64encode(public_key).decode("ascii"))
    manifest = {
        "projectaVersion": "1.0.1",
        "dataContractVersion": 1,
        "runtimeVersions": dict(launcher.RUNTIME_VERSIONS),
        "releaseEligible": True,
        "distributionChannel": "signed-release",
        "publicKeyFingerprint": hashlib.sha256(public_key).hexdigest(),
        "upgradeMigrations": launcher.UPGRADE_MIGRATIONS,
    }
    paths = launcher.ProjectaPaths(candidate, tmp_path / "new-user-data")
    monkeypatch.setattr(launcher, "_require_supported_windows_x64", lambda: None)
    monkeypatch.setattr(upgrade.subprocess, "run", lambda *args, **kwargs: pytest.fail("fresh install ran old backup"))

    assert upgrade.migrate_installation(paths, manifest, launcher) is None
    assert not paths.local_config.exists()
    assert not paths.installation_config.exists()
    assert not paths.protected_secrets.exists()


def test_candidate_backup_restores_same_tuple_across_all_local_roots(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    paths = launcher.ProjectaPaths(tmp_path / "candidate", tmp_path / "user-data")
    paths.package_root.mkdir()
    _seed_state(paths, version="1.0.1", runtime_versions=dict(launcher.RUNTIME_VERSIONS))
    target_manifest = {
        "projectaVersion": "1.0.1",
        "dataContractVersion": 1,
        "runtimeVersions": dict(launcher.RUNTIME_VERSIONS),
    }
    monkeypatch.setattr(launcher, "load_runtime_manifest", lambda _: target_manifest)
    monkeypatch.setattr(launcher, "unprotect_runtime_secrets", lambda path: object())
    monkeypatch.setattr(launcher, "PORTS", {"unused": 0})

    manager = launcher.BackupManager(paths)
    before = _capture_state(paths)
    backup_id = manager.create()
    manifest = json.loads((paths.backups / backup_id / "manifest.json").read_text(encoding="utf-8"))
    assert manifest["projectaVersion"] == "1.0.1"
    assert manifest["runtimeVersions"] == launcher.RUNTIME_VERSIONS
    assert manifest["dataContractVersion"] == 1

    (paths.data / "postgres" / "base" / "project.bin").write_bytes(b"changed")
    (paths.data / "fuseki" / "databases" / "projecta" / "tdb-data" / "store.trig").write_bytes(b"changed")
    (paths.data / "sqlite" / "catalog.db").write_bytes(b"changed")
    (paths.data / "evidence" / "objects" / "sha256" / "ab").write_bytes(b"changed")
    paths.protected_secrets.write_bytes(b"changed secret blob")

    manager.restore(backup_id)

    assert _capture_state(paths) == before
    connection = sqlite3.connect(paths.data / "sqlite" / "catalog.db")
    try:
        assert connection.execute("SELECT project_id FROM projects").fetchone() == ("fixture-project",)
    finally:
        connection.close()


def test_restore_refuses_backup_with_different_data_contract_without_writes(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    paths = launcher.ProjectaPaths(tmp_path / "candidate", tmp_path / "user-data")
    paths.package_root.mkdir()
    _seed_state(paths, version="1.0.1", runtime_versions=dict(launcher.RUNTIME_VERSIONS))
    target_manifest = {
        "projectaVersion": "1.0.1",
        "dataContractVersion": 1,
        "runtimeVersions": dict(launcher.RUNTIME_VERSIONS),
    }
    monkeypatch.setattr(launcher, "load_runtime_manifest", lambda _: target_manifest)
    monkeypatch.setattr(launcher, "PORTS", {"unused": 0})
    manager = launcher.BackupManager(paths)
    backup_id = manager.create()
    manifest_path = paths.backups / backup_id / "manifest.json"
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    manifest["dataContractVersion"] = 2
    manifest_path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    before = _capture_state(paths)

    with pytest.raises(launcher.RuntimeFailure) as failure:
        manager.restore(backup_id)

    assert failure.value.code == "BACKUP_VERSION_MISMATCH"
    assert _capture_state(paths) == before
