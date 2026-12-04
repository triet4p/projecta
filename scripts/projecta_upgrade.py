from __future__ import annotations

import hashlib
import json
import os
import re
import subprocess
from collections.abc import Mapping, Sequence
from contextlib import AbstractContextManager
from pathlib import Path, PurePosixPath
from typing import TYPE_CHECKING, Protocol

if TYPE_CHECKING:
    from projecta_local import BackupManager, ProjectaPaths, RuntimeFailure


class _BackupManager(Protocol):
    def _require_plain_state_path(self, path: Path) -> None: ...

    def _require_quiescent(self) -> None: ...

    def _verify_entries(
        self, items_root: Path, entries: Sequence[Mapping[str, object]]
    ) -> None: ...


class RuntimeSupport(Protocol):
    APP_VERSION: str
    DATA_CONTRACT_VERSION: int
    RUNTIME_VERSIONS: Mapping[str, str]
    UPGRADE_MIGRATIONS: Sequence[Mapping[str, object]]
    SNAPSHOT_PATHS: Sequence[PurePosixPath]
    BACKUP_ID_PATTERN: re.Pattern[str]
    RuntimeFailure: type[RuntimeFailure]
    ProjectaPaths: type[ProjectaPaths]
    BackupManager: type[BackupManager]

    def _clear_inherited_secrets(self, environment: Mapping[str, str]) -> dict[str, str]: ...

    def _copy_package_to_version(
        self, source: Path, programs_root: Path, version: str, data_root: Path
    ) -> Path: ...

    def _create_shortcuts(self, paths: ProjectaPaths, *, package_root: Path | None = None) -> None: ...

    def _expected_manifest_roots(self, entries: Sequence[Mapping[str, object]]) -> set[str]: ...

    def _file_sha256(self, path: Path) -> str: ...

    def _is_reparse_point(self, path: Path) -> bool: ...

    def _is_safe_relative_path(self, value: str) -> bool: ...

    def _local_programs_root(self) -> Path: ...

    def _release_public_key(self, encoded_key: str | None = None) -> bytes: ...

    def _require_supported_windows_x64(self) -> None: ...

    def _require_tauri_desktop_executable(self, path: Path) -> None: ...

    def _validate_vc_runtime_prerequisite(
        self, package_root: Path, manifest: Mapping[str, object], *, error_code: str
    ) -> None: ...

    def _validate_webview2_runtime_prerequisite(
        self, package_root: Path, manifest: Mapping[str, object], *, error_code: str
    ) -> None: ...

    def _verify_ed25519_signature(self, manifest_bytes: bytes, signature_path: Path, public_key: bytes) -> None: ...

    def _verify_package_inventory(
        self, package_root: Path, manifest: Mapping[str, object], *, error_code: str
    ) -> None: ...

    def _version_tuple(self, value: object) -> tuple[int, int, int]: ...

    def atomic_json(self, path: Path, value: Mapping[str, object]) -> None: ...

    def instance_lock(self, path: Path) -> AbstractContextManager[None]: ...

    def load_json(self, path: Path, error_code: str) -> dict[str, object]: ...

    def read_workspace_config(self, path: Path) -> object: ...

    def runtime_is_active(self, paths: ProjectaPaths) -> bool: ...

    def unprotect_runtime_secrets(self, path: Path) -> object: ...

    def _utc_now(self) -> str: ...


V100_SOURCE_PUBLIC_KEY_B64 = "zKnrdMrcc3/g6f68XIktoW50t/8XTBm1xCBlELe2eag="
V100_SOURCE_PUBLIC_KEY_FINGERPRINT = "610eecc9ac2a2f90cd4dccb496e43c31178610dadcde39a6e0ebaa9902fa9925"
INSTALLER_CONFIRMATION_FILE = ".projecta-trust-reset-confirmation.txt"

_SOURCE_PACKAGE_FILES = {
    "ProjectaLocal.exe",
    "Projecta.exe",
    "runtime/python/python.exe",
    "runtime/python/python312._pth",
    "runtime/python/uv.lock",
    "runtime/python/wheel-requirements.txt",
    "runtime/python/wheel-manifest.json",
    "runtime/java/bin/java.exe",
    "runtime/postgresql/bin/initdb.exe",
    "runtime/postgresql/bin/postgres.exe",
    "runtime/postgresql/bin/pg_ctl.exe",
    "runtime/postgresql/bin/createdb.exe",
    "runtime/postgresql/bin/pg_isready.exe",
    "runtime/postgresql/bin/psql.exe",
    "projecta/api/src/projecta_api/main.py",
    "projecta/semantic-core/classes/org/projecta/semanticcore/SemanticCoreApplication.class",
    "projecta/semantic-core/classes/org/projecta/semanticcore/LocalFusekiServer.class",
    "projecta/semantic-core/runtime-manifest.json",
    "projecta/fuseki-config.template.ttl",
    "projecta/ontology/core.ttl",
    "projecta/ontology/runtime-manifest.json",
    "projecta/web/index.html",
    "projecta/web/runtime-manifest.json",
    "THIRD-PARTY-NOTICES.md",
    "PROJECTA-LICENSE.txt",
    "runtime/native-dependency-manifest.json",
    "projecta/semantic-core/java-third-party-notices.json",
    "runtime/postgresql/server_license.txt",
    "runtime/postgresql/commandlinetools_3rd_party_licenses.txt",
    "ProjectaStart.ps1",
    "runtime/vc-runtime-policy.json",
    "runtime/vc_runtime_prerequisite.ps1",
    "runtime/webview2-runtime-policy.json",
    "runtime/webview2_runtime_prerequisite.ps1",
}


def verify_update_package(
    package: Path,
    runtime: RuntimeSupport,
    *,
    trusted_public_key: bytes | None = None,
) -> dict[str, object]:
    if not package.is_dir() or runtime._is_reparse_point(package):
        raise runtime.RuntimeFailure("UPDATE_PACKAGE_INVALID", "The update package directory is invalid.")
    manifest_path = package / "runtime-manifest.json"
    if runtime._is_reparse_point(manifest_path):
        raise runtime.RuntimeFailure("UPDATE_PACKAGE_INVALID", "The update package manifest is unsafe.")
    try:
        manifest_bytes = manifest_path.read_bytes()
        manifest = json.loads(manifest_bytes)
    except (OSError, json.JSONDecodeError) as error:
        raise runtime.RuntimeFailure(
            "UPDATE_PACKAGE_INVALID", "The update package manifest is missing or invalid."
        ) from error
    if (
        not isinstance(manifest, dict)
        or manifest.get("formatVersion") != 1
        or manifest.get("releaseEligible") is not True
        or manifest.get("distributionChannel") != "signed-release"
        or "unsignedPreReleaseException" in manifest
        or manifest.get("signatureAlgorithm") != "Ed25519"
        or type(manifest.get("dataContractVersion")) is not int
        or manifest["dataContractVersion"] < 1
    ):
        raise runtime.RuntimeFailure("UPDATE_PACKAGE_INVALID", "The update package manifest is not supported.")
    project_version = manifest.get("projectaVersion")
    runtime._version_tuple(project_version)
    if project_version == runtime.APP_VERSION and manifest.get("upgradeMigrations") != runtime.UPGRADE_MIGRATIONS:
        raise runtime.RuntimeFailure("UPDATE_PACKAGE_INVALID", "The update package migration policy is unsupported.")
    signature = package / "runtime-manifest.sig"
    if not signature.is_file():
        raise runtime.RuntimeFailure(
            "UPDATE_SIGNATURE_REQUIRED",
            "The update package has no owner release signature; refusing to apply an unsigned update.",
        )
    public_key = trusted_public_key if trusted_public_key is not None else runtime._release_public_key()
    runtime._verify_ed25519_signature(manifest_bytes, signature, public_key)
    if manifest.get("publicKeyFingerprint") != hashlib.sha256(public_key).hexdigest():
        raise runtime.RuntimeFailure("UPDATE_SIGNATURE_INVALID", "The update package fingerprint does not match its trusted key.")
    runtime._verify_package_inventory(package, manifest, error_code="UPDATE_PACKAGE_CONTENT_INVALID")
    runtime._validate_vc_runtime_prerequisite(package, manifest, error_code="UPDATE_PACKAGE_INVALID")
    runtime._validate_webview2_runtime_prerequisite(package, manifest, error_code="UPDATE_PACKAGE_INVALID")
    notices = manifest.get("noticeFiles")
    listed = {entry["path"] for entry in manifest["files"]}  # type: ignore[index]
    if (
        not isinstance(notices, list)
        or not notices
        or any(
            not isinstance(notice, str)
            or not runtime._is_safe_relative_path(notice)
            or notice not in listed
            for notice in notices
        )
        or len(set(notices)) != len(notices)
    ):
        raise runtime.RuntimeFailure("UPDATE_PACKAGE_INVALID", "The update package notice index is missing or invalid.")
    if not _SOURCE_PACKAGE_FILES.issubset(listed):
        raise runtime.RuntimeFailure(
            "UPDATE_PACKAGE_INVALID", "The update package omits required runtime or application files."
        )
    runtime._require_tauri_desktop_executable(package / "Projecta.exe")
    return manifest


def apply_update(paths: ProjectaPaths, package: Path, runtime: RuntimeSupport) -> None:
    """Apply a signed update only when its existing runtime/data guards match."""
    runtime._require_supported_windows_x64()
    if runtime.runtime_is_active(paths):
        raise runtime.RuntimeFailure("RUNTIME_MUST_BE_STOPPED", "Stop Projecta Local before applying an update.")
    manifest = verify_update_package(package, runtime)
    current = runtime.load_runtime_manifest(paths)
    if runtime._version_tuple(manifest.get("projectaVersion")) <= runtime._version_tuple(
        current.get("projectaVersion")
    ):
        raise runtime.RuntimeFailure("UPDATE_VERSION_NOT_NEWER", "The update package is not newer than the installed version.")
    if (
        manifest.get("runtimeVersions") != current.get("runtimeVersions")
        or manifest.get("dataContractVersion") != current.get("dataContractVersion")
    ):
        raise runtime.RuntimeFailure(
            "UPDATE_RECOVERY_REQUIRED",
            "The update package changes the runtime or data contract; a reviewed migration is required.",
        )
    installation = runtime.load_json(paths.installation_config, "LOCAL_INSTALLATION_INVALID")
    if (
        installation.get("projectaVersion") != current.get("projectaVersion")
        or installation.get("runtimeVersions") != current.get("runtimeVersions")
        or installation.get("dataContractVersion", runtime.DATA_CONTRACT_VERSION)
        != current.get("dataContractVersion")
    ):
        raise runtime.RuntimeFailure("UPDATE_RECOVERY_REQUIRED", "The installed data does not match its recorded contract.")
    destination = runtime._copy_package_to_version(
        package,
        runtime._local_programs_root(),
        str(manifest["projectaVersion"]),
        paths.data_root,
    )
    record: dict[str, object] = {
        "formatVersion": 1,
        "projectaVersion": manifest["projectaVersion"],
        "runtimeVersions": manifest["runtimeVersions"],
        "dataContractVersion": manifest["dataContractVersion"],
        "installedAt": installation.get("installedAt") or runtime._utc_now(),
    }
    if "migration" in installation:
        record["migration"] = installation["migration"]
    runtime.atomic_json(paths.installation_config, record)
    runtime._create_shortcuts(paths, package_root=destination)
    print(f"Signed update {manifest['projectaVersion']} verified and installed; local data was retained.")


def _tuple_matches(actual: Mapping[str, object], expected: Mapping[str, object]) -> bool:
    return (
        actual.get("projectaVersion") == expected.get("projectaVersion")
        and type(actual.get("dataContractVersion")) is int
        and actual.get("dataContractVersion") == expected.get("dataContractVersion")
        and actual.get("runtimeVersions") == expected.get("runtimeVersions")
    )

def _v100_source_public_key(runtime: RuntimeSupport) -> bytes:
    public_key = runtime._release_public_key(V100_SOURCE_PUBLIC_KEY_B64)
    if hashlib.sha256(public_key).hexdigest() != V100_SOURCE_PUBLIC_KEY_FINGERPRINT:
        raise runtime.RuntimeFailure("UPDATE_TRUST_ANCHOR_INVALID", "The pinned v1.0.0 verification key is invalid.")
    return public_key


def _consume_installer_confirmation(
    paths: ProjectaPaths, target_manifest: Mapping[str, object], runtime: RuntimeSupport
) -> None:
    policies = target_manifest.get("upgradeMigrations")
    if not isinstance(policies, list) or len(policies) != 1 or not isinstance(policies[0], dict):
        raise runtime.RuntimeFailure("UPDATE_PACKAGE_INVALID", "The installer trust transition policy is invalid.")
    source = policies[0].get("source")
    if not isinstance(source, dict):
        raise runtime.RuntimeFailure("UPDATE_PACKAGE_INVALID", "The installer trust transition source is invalid.")
    source_manifest_hash = source.get("runtimeManifestSha256")
    if not isinstance(source_manifest_hash, str) or not re.fullmatch(r"[0-9a-f]{64}", source_manifest_hash):
        raise runtime.RuntimeFailure("UPDATE_PACKAGE_INVALID", "The installer trust transition source is invalid.")
    target_fingerprint = hashlib.sha256(runtime._release_public_key()).hexdigest()
    if target_manifest.get("publicKeyFingerprint") != target_fingerprint:
        raise runtime.RuntimeFailure("UPDATE_SIGNATURE_INVALID", "The candidate fingerprint does not match its trusted key.")
    confirmation_path = paths.package_root.parent / INSTALLER_CONFIRMATION_FILE
    if runtime._is_reparse_point(confirmation_path) or not confirmation_path.is_file():
        raise runtime.RuntimeFailure("UPDATE_INSTALLER_CONFIRMATION_REQUIRED", "Run the signed candidate installer and confirm the trust transition.")
    try:
        if confirmation_path.stat().st_size > 1024:
            confirmation_path.unlink()
            raise runtime.RuntimeFailure("UPDATE_INSTALLER_CONFIRMATION_REQUIRED", "The installer trust confirmation is invalid.")
        confirmation = confirmation_path.read_text(encoding="ascii")
        confirmation_path.unlink()
    except (OSError, UnicodeDecodeError) as error:
        raise runtime.RuntimeFailure("UPDATE_INSTALLER_CONFIRMATION_REQUIRED", "The installer trust confirmation is unavailable.") from error
    expected = [
        "formatVersion=1",
        f"sourceProjectaVersion={source.get('projectaVersion')}",
        f"targetProjectaVersion={target_manifest.get('projectaVersion')}",
        f"sourcePublicKeyFingerprint={V100_SOURCE_PUBLIC_KEY_FINGERPRINT}",
        f"targetPublicKeyFingerprint={target_fingerprint}",
        f"sourceManifestSha256={source_manifest_hash}",
        f"targetManifestSha256={runtime._file_sha256(paths.runtime_manifest)}",
    ]
    if confirmation.splitlines() != expected:
        raise runtime.RuntimeFailure("UPDATE_INSTALLER_CONFIRMATION_REQUIRED", "The installer trust confirmation does not match this signed candidate.")




def _state_entries(
    data_root: Path, runtime: RuntimeSupport
) -> list[dict[str, object]]:
    entries: list[dict[str, object]] = []
    directories: set[str] = set()

    def walk(path: Path, relative: PurePosixPath) -> None:
        name = relative.as_posix()
        if runtime._is_reparse_point(path):
            raise runtime.RuntimeFailure("BACKUP_REPARSE_POINT", "The local state contains a link or junction.")
        if path.is_dir():
            if name not in directories:
                entries.append({"path": name, "kind": "directory"})
                directories.add(name)
            for child in sorted(path.iterdir(), key=lambda item: item.name.casefold()):
                walk(child, relative / child.name)
        elif path.is_file():
            entries.append(
                {"path": name, "kind": "file", "size": path.stat().st_size, "sha256": runtime._file_sha256(path)}
            )
        else:
            raise runtime.RuntimeFailure("BACKUP_STATE_INVALID", "A required local state item is missing or unsupported.")

    for relative in runtime.SNAPSHOT_PATHS:
        for parent in reversed(relative.parents):
            parent_name = parent.as_posix()
            if parent_name != "." and parent_name not in directories:
                parent_path = data_root / Path(*parent.parts)
                if runtime._is_reparse_point(parent_path) or not parent_path.is_dir():
                    raise runtime.RuntimeFailure("BACKUP_STATE_INVALID", "A required local state directory is missing or unsafe.")
                entries.append({"path": parent_name, "kind": "directory"})
                directories.add(parent_name)
        walk(data_root / Path(*relative.parts), relative)
    entries.sort(key=lambda entry: str(entry["path"]).casefold())
    return entries


def _verify_upgrade_snapshot(
    source_paths: ProjectaPaths,
    backup_id: str,
    source_tuple: Mapping[str, object],
    runtime: RuntimeSupport,
) -> tuple[dict[str, Mapping[str, object]], str]:
    if not runtime.BACKUP_ID_PATTERN.fullmatch(backup_id):
        raise runtime.RuntimeFailure("UPDATE_BACKUP_REQUIRED", "The previous runtime did not return a valid snapshot identifier.")
    backup_root = source_paths.backups / backup_id
    manager = runtime.BackupManager(source_paths)
    manager._require_plain_state_path(backup_root)
    manifest_path = backup_root / "manifest.json"
    manager._require_plain_state_path(manifest_path)
    try:
        manifest_bytes = manifest_path.read_bytes()
    except OSError as error:
        raise runtime.RuntimeFailure("UPDATE_BACKUP_REQUIRED", "The pre-upgrade snapshot manifest is unavailable.") from error
    manifest = runtime.load_json(manifest_path, "BACKUP_MANIFEST_INVALID")
    if (
        manifest.get("formatVersion") != 1
        or manifest.get("backupId") != backup_id
        or manifest.get("projectaVersion") != source_tuple.get("projectaVersion")
        or manifest.get("runtimeVersions") != source_tuple.get("runtimeVersions")
        or (
            "dataContractVersion" in manifest
            and (
                type(manifest.get("dataContractVersion")) is not int
                or manifest.get("dataContractVersion") != source_tuple.get("dataContractVersion")
            )
        )
    ):
        raise runtime.RuntimeFailure("UPDATE_BACKUP_REQUIRED", "The pre-upgrade snapshot does not match the exact source tuple.")
    raw_entries = manifest.get("entries")
    if not isinstance(raw_entries, list) or any(not isinstance(entry, dict) for entry in raw_entries):
        raise runtime.RuntimeFailure("BACKUP_MANIFEST_INVALID", "The pre-upgrade snapshot manifest is invalid.")
    entries = raw_entries
    required_roots = {relative.parts[0] for relative in runtime.SNAPSHOT_PATHS}
    if runtime._expected_manifest_roots(entries) != required_roots:
        raise runtime.RuntimeFailure("BACKUP_MANIFEST_INVALID", "The pre-upgrade snapshot omits required state.")
    items_root = backup_root / "items"
    manager._require_plain_state_path(items_root)
    manager._verify_entries(items_root, entries)
    return {str(entry["path"]): entry for entry in entries}, hashlib.sha256(manifest_bytes).hexdigest()


def _create_source_snapshot(
    source_paths: ProjectaPaths,
    paths: ProjectaPaths,
    runtime: RuntimeSupport,
) -> str:
    executable = source_paths.package_root / "ProjectaLocal.exe"
    if runtime._is_reparse_point(executable) or not executable.is_file():
        raise runtime.RuntimeFailure("UPDATE_PACKAGE_INVALID", "The verified v1.0.0 supervisor is unavailable.")
    environment = runtime._clear_inherited_secrets(os.environ)
    environment["LOCALAPPDATA"] = str(paths.data_root.parent)
    environment.pop("PROJECTA_LAUNCHER_PACKAGE_ROOT", None)
    environment.pop("PROJECTA_LAUNCHER_DATA_ROOT", None)
    try:
        result = subprocess.run(
            [str(executable), "backup", "create"],
            cwd=source_paths.package_root,
            env=environment,
            stdin=subprocess.DEVNULL,
            capture_output=True,
            text=True,
            timeout=1800,
            check=False,
        )
    except (OSError, subprocess.TimeoutExpired) as error:
        raise runtime.RuntimeFailure(
            "UPDATE_BACKUP_REQUIRED", "The verified previous runtime could not create its pre-upgrade snapshot."
        ) from error
    if result.returncode != 0:
        raise runtime.RuntimeFailure(
            "UPDATE_BACKUP_REQUIRED", "The verified previous runtime could not create its pre-upgrade snapshot."
        )
    identifiers = [
        match.group(1)
        for line in result.stdout.splitlines()
        if (match := re.fullmatch(r"Snapshot created: ([0-9]{8}T[0-9]{6}Z-[0-9a-f]{8})", line))
    ]
    if len(identifiers) != 1:
        raise runtime.RuntimeFailure(
            "UPDATE_BACKUP_REQUIRED", "The verified previous runtime did not report one complete snapshot."
        )
    return identifiers[0]


def backup_restore_is_supported(
    backup_manifest: Mapping[str, object],
    current_manifest: Mapping[str, object],
    paths: ProjectaPaths,
    runtime: RuntimeSupport,
) -> bool:
    if _tuple_matches(backup_manifest, current_manifest):
        return True
    try:
        policies = runtime.UPGRADE_MIGRATIONS
        if len(policies) != 1:
            return False
        policy = policies[0]
        source = policy.get("source")
        target = policy.get("target")
        if not isinstance(source, Mapping) or not isinstance(target, Mapping):
            return False
        installation = runtime.load_json(paths.installation_config, "LOCAL_INSTALLATION_INVALID")
        migration = installation.get("migration")
        if not isinstance(migration, Mapping):
            return False
        target_public_key = runtime._release_public_key()
        target_fingerprint = hashlib.sha256(target_public_key).hexdigest()
        source_public_key = _v100_source_public_key(runtime)
        source_manifest_hash = source.get("runtimeManifestSha256")
        snapshot_id = backup_manifest.get("backupId")
        snapshot_hash = migration.get("snapshotManifestSha256")
        if (
            not _tuple_matches(installation, target)
            or not _tuple_matches(current_manifest, target)
            or current_manifest.get("releaseEligible") is not True
            or current_manifest.get("distributionChannel") != "signed-release"
            or current_manifest.get("publicKeyFingerprint") != target_fingerprint
            or migration.get("formatVersion") != 1
            or migration.get("migrationId") != policy.get("migrationId")
            or migration.get("source") != source
            or migration.get("target") != target
            or migration.get("sourceManifestSha256") != source_manifest_hash
            or migration.get("sourcePublicKeyFingerprint") != V100_SOURCE_PUBLIC_KEY_FINGERPRINT
            or migration.get("targetPublicKeyFingerprint") != target_fingerprint
            or migration.get("targetManifestSha256") != runtime._file_sha256(paths.runtime_manifest)
            or not isinstance(snapshot_id, str)
            or not runtime.BACKUP_ID_PATTERN.fullmatch(snapshot_id)
            or migration.get("snapshotId") != snapshot_id
            or not isinstance(snapshot_hash, str)
            or not re.fullmatch(r"[0-9a-f]{64}", snapshot_hash)
            or backup_manifest.get("projectaVersion") != source.get("projectaVersion")
            or backup_manifest.get("runtimeVersions") != source.get("runtimeVersions")
            or (
                "dataContractVersion" in backup_manifest
                and (
                    type(backup_manifest.get("dataContractVersion")) is not int
                    or backup_manifest.get("dataContractVersion") != source.get("dataContractVersion")
                )
            )
            or not isinstance(source_manifest_hash, str)
            or not re.fullmatch(r"[0-9a-f]{64}", source_manifest_hash)
        ):
            return False
        backup_manifest_path = paths.backups / snapshot_id / "manifest.json"
        source_root = runtime._local_programs_root() / str(source["projectaVersion"])
        source_manifest_path = source_root / "runtime-manifest.json"
        if (
            runtime._is_reparse_point(backup_manifest_path)
            or runtime._file_sha256(backup_manifest_path) != snapshot_hash
            or runtime._is_reparse_point(source_root)
            or not source_root.is_dir()
            or runtime._is_reparse_point(source_manifest_path)
            or not source_manifest_path.is_file()
            or runtime._file_sha256(source_manifest_path) != source_manifest_hash
        ):
            return False
        source_manifest = verify_update_package(
            source_root, runtime, trusted_public_key=source_public_key
        )
        return _tuple_matches(source_manifest, source) and (
            runtime._file_sha256(source_manifest_path) == source_manifest_hash
        )
    except (OSError, runtime.RuntimeFailure):
        return False


def migrate_installation(
    paths: ProjectaPaths,
    target_manifest: Mapping[str, object],
    runtime: RuntimeSupport,
) -> str | None:
    """Commit only the signed, snapshot-backed v1.0.0 to 1.0.1 runtime migration."""
    runtime._require_supported_windows_x64()
    target_tuple = {
        "projectaVersion": target_manifest.get("projectaVersion"),
        "dataContractVersion": target_manifest.get("dataContractVersion"),
        "runtimeVersions": target_manifest.get("runtimeVersions"),
    }
    expected_target = {
        "projectaVersion": "1.0.1",
        "dataContractVersion": 1,
        "runtimeVersions": {
            "python": "3.12.10",
            "java": "25.0.5.1+2",
            "fuseki": "6.2.0",
            "postgresql": "16.15",
        },
    }
    if (
        target_manifest.get("releaseEligible") is not True
        or target_manifest.get("distributionChannel") != "signed-release"
        or target_tuple != expected_target
        or target_manifest.get("upgradeMigrations") != runtime.UPGRADE_MIGRATIONS
    ):
        raise runtime.RuntimeFailure("UPDATE_PACKAGE_INVALID", "The target package migration tuple is not approved.")
    target_fingerprint = hashlib.sha256(runtime._release_public_key()).hexdigest()
    if target_manifest.get("publicKeyFingerprint") != target_fingerprint:
        raise runtime.RuntimeFailure("UPDATE_SIGNATURE_INVALID", "The candidate fingerprint does not match its trusted key.")

    installation_path = paths.installation_config
    manager = runtime.BackupManager(paths)
    manager._require_plain_state_path(installation_path)
    if not installation_path.exists():
        if paths.local_config.exists() or paths.protected_secrets.exists() or paths.data.exists() or paths.backups.exists():
            raise runtime.RuntimeFailure("UPDATE_RECOVERY_REQUIRED", "Existing local state has no trusted installation record.")
        return None
    installation_bytes = installation_path.read_bytes()
    installation = runtime.load_json(installation_path, "LOCAL_INSTALLATION_INVALID")
    _consume_installer_confirmation(paths, target_manifest, runtime)
    if _tuple_matches(installation, expected_target):
        return None

    policies = target_manifest.get("upgradeMigrations")
    if not isinstance(policies, list) or len(policies) != 1 or not isinstance(policies[0], dict):
        raise runtime.RuntimeFailure("PACKAGE_MANIFEST_INVALID", "The package migration policy is invalid.")
    policy = policies[0]
    source_tuple = policy.get("source")
    if (
        policy.get("migrationVersion") != 1
        or policy.get("migrationId") != "java-runtime-25"
        or not isinstance(source_tuple, dict)
        or not _tuple_matches(installation, source_tuple)
        or not _tuple_matches(target_tuple, policy.get("target", {}))
    ):
        raise runtime.RuntimeFailure("UPDATE_RECOVERY_REQUIRED", "The installed data tuple has no approved migration.")
    source_manifest_hash = source_tuple.get("runtimeManifestSha256")
    if not isinstance(source_manifest_hash, str) or not re.fullmatch(r"[0-9a-f]{64}", source_manifest_hash):
        raise runtime.RuntimeFailure("PACKAGE_MANIFEST_INVALID", "The source runtime manifest identity is invalid.")

    source_root = runtime._local_programs_root() / str(source_tuple["projectaVersion"])
    source_paths = runtime.ProjectaPaths(source_root, paths.data_root)
    source_manifest_path = source_paths.runtime_manifest
    if (
        runtime._is_reparse_point(source_root)
        or not source_root.is_dir()
        or runtime._is_reparse_point(source_manifest_path)
        or not source_manifest_path.is_file()
    ):
        raise runtime.RuntimeFailure("UPDATE_RECOVERY_REQUIRED", "The approved v1.0.0 package is unavailable.")
    actual_source_hash = runtime._file_sha256(source_manifest_path)
    if actual_source_hash != source_manifest_hash:
        raise runtime.RuntimeFailure("UPDATE_RECOVERY_REQUIRED", "The installed v1.0.0 package is not the approved release artifact.")
    source_public_key = _v100_source_public_key(runtime)
    source_manifest = verify_update_package(
        source_root, runtime, trusted_public_key=source_public_key
    )
    if not _tuple_matches(source_manifest, source_tuple):
        raise runtime.RuntimeFailure("UPDATE_RECOVERY_REQUIRED", "The installed v1.0.0 package tuple is unsupported.")
    if runtime._file_sha256(source_manifest_path) != source_manifest_hash:
        raise runtime.RuntimeFailure("UPDATE_RECOVERY_REQUIRED", "The installed source package changed during verification.")
    runtime.read_workspace_config(paths.local_config)
    runtime.unprotect_runtime_secrets(paths.protected_secrets)
    manager._require_quiescent()

    backup_id = _create_source_snapshot(source_paths, paths, runtime)
    snapshot_entries, snapshot_manifest_hash = _verify_upgrade_snapshot(
        source_paths, backup_id, source_tuple, runtime
    )
    target_manifest_hash = runtime._file_sha256(paths.runtime_manifest)
    try:
        with runtime.instance_lock(paths.lock_file):
            manager._require_quiescent()
            if installation_path.read_bytes() != installation_bytes:
                raise runtime.RuntimeFailure("UPDATE_RECOVERY_REQUIRED", "The installation record changed during migration.")
            if runtime._file_sha256(source_manifest_path) != source_manifest_hash:
                raise runtime.RuntimeFailure("UPDATE_RECOVERY_REQUIRED", "The approved source package changed during migration.")
            if runtime._file_sha256(paths.runtime_manifest) != target_manifest_hash:
                raise runtime.RuntimeFailure("UPDATE_PACKAGE_INVALID", "The target package manifest changed during migration.")
            runtime.unprotect_runtime_secrets(paths.protected_secrets)
            live_entries = {str(entry["path"]): entry for entry in _state_entries(paths.data_root, runtime)}
            if live_entries != snapshot_entries:
                raise runtime.RuntimeFailure("UPDATE_BACKUP_STALE", "Local state changed after the source snapshot; no migration was committed.")
            record: dict[str, object] = {
                "formatVersion": 1,
                "projectaVersion": target_tuple["projectaVersion"],
                "runtimeVersions": target_tuple["runtimeVersions"],
                "dataContractVersion": target_tuple["dataContractVersion"],
                "installedAt": installation.get("installedAt") or runtime._utc_now(),
                "migration": {
                    "formatVersion": 1,
                    "migrationId": policy["migrationId"],
                    "sourcePublicKeyFingerprint": V100_SOURCE_PUBLIC_KEY_FINGERPRINT,
                    "targetPublicKeyFingerprint": target_fingerprint,
                    "source": source_tuple,
                    "target": policy["target"],
                    "sourceManifestSha256": source_manifest_hash,
                    "snapshotId": backup_id,
                    "snapshotManifestSha256": snapshot_manifest_hash,
                    "targetManifestSha256": target_manifest_hash,
                    "committedAt": runtime._utc_now(),
                },
            }
            runtime.atomic_json(installation_path, record)
    except Exception as error:
        try:
            committed_record = runtime.load_json(installation_path, "LOCAL_INSTALLATION_INVALID")
        except Exception:
            committed_record = {}
        if _tuple_matches(committed_record, expected_target):
            raise runtime.RuntimeFailure(
                "UPDATE_COMMITTED_RECOVERY_REQUIRED",
                "The candidate data tuple committed; keep the candidate package and do not start v1.0.0.",
            ) from error
        if isinstance(error, runtime.RuntimeFailure):
            raise
        raise runtime.RuntimeFailure(
            "UPDATE_MIGRATION_FAILED", "The versioned migration did not commit; the previous tuple remains active."
        ) from error
    return backup_id
