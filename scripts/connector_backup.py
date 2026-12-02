"""Explicit connector PostgreSQL/evidence backup and isolated restore tool.

The command uses native PostgreSQL client tools and never places a database
password in argv. Restore validates every backup checksum and refuses targets
that overlap the backup or already contain state.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tarfile
from datetime import UTC, datetime
from pathlib import Path
from urllib.parse import unquote, urlparse

BACKUP_VERSION = "connector-backup.v2"


class BackupIntegrityError(ValueError):
    """A backup file does not match its recorded checksum."""


def _database_args(database_url: str, password: str) -> tuple[list[str], dict[str, str]]:
    parsed = urlparse(database_url)
    if parsed.scheme not in {"postgresql", "postgresql+psycopg"} or not parsed.hostname:
        raise ValueError("database configuration is invalid")
    env = os.environ.copy()
    env["PGPASSWORD"] = password
    args = [
        "--host", parsed.hostname,
        "--port", str(parsed.port or 5432),
        "--username", unquote(parsed.username or ""),
        "--dbname", (parsed.path or "/").lstrip("/"),
    ]
    return args, env


def _postgres_tool_path(tool: str) -> str | None:
    binary_directory = os.environ.get("PROJECTA_POSTGRES_BIN", "")
    if binary_directory:
        executable = tool + (".exe" if os.name == "nt" else "")
        path = Path(binary_directory) / executable
        return str(path) if path.is_file() else None
    return shutil.which(tool)


def _run_postgres_tool(tool: str, args: list[str], env: dict[str, str]) -> None:
    """Run an installed native PostgreSQL client without a container fallback."""
    executable = _postgres_tool_path(tool)
    if executable is None:
        raise FileNotFoundError(f"native PostgreSQL tool is unavailable: {tool}")
    subprocess.run([executable, *args], check=True, env=env)


def _digest(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return "sha256:" + digest.hexdigest()


def create_backup(
    output: Path,
    database_url: str,
    database_password: str,
    evidence_root: Path,
    *,
    confirm_quiesced: bool,
) -> Path:
    if not confirm_quiesced:
        raise ValueError("backup requires a quiesced connector write boundary")
    if output.exists():
        raise ValueError("backup directory already exists")
    if not evidence_root.is_dir():
        raise ValueError("evidence root is unavailable")
    output.mkdir(parents=True)
    dump = output / "connector-postgres.dump"
    archive = output / "connector-evidence.tar"
    args, env = _database_args(database_url, database_password)
    _run_postgres_tool(
        "pg_dump", [*args, "--format=custom", "--file", str(dump)], env
    )
    with tarfile.open(archive, "w") as handle:
        handle.add(evidence_root, arcname="evidence", recursive=True, filter=_safe_tar_info)
    manifest = {
        "backupVersion": BACKUP_VERSION,
        "createdAt": datetime.now(UTC).isoformat(),
        "databaseDump": dump.name,
        "evidenceArchive": archive.name,
        "files": {
            dump.name: {"sha256": _digest(dump)},
            archive.name: {"sha256": _digest(archive)},
        },
    }
    manifest_path = output / "manifest.json"
    manifest_path.write_text(
        json.dumps(manifest, indent=2, sort_keys=True) + "\n", encoding="utf-8"
    )
    return manifest_path


def _validated_backup_files(backup: Path, manifest: dict[str, object]) -> tuple[Path, Path]:
    dump_name = manifest.get("databaseDump")
    archive_name = manifest.get("evidenceArchive")
    if dump_name != "connector-postgres.dump" or archive_name != "connector-evidence.tar":
        raise ValueError("backup file manifest is invalid")
    files = manifest.get("files")
    expected_names = {dump_name, archive_name}
    if not isinstance(files, dict) or set(files) != expected_names:
        raise ValueError("backup checksum manifest is invalid")

    paths: dict[str, Path] = {}
    for name in (dump_name, archive_name):
        metadata = files.get(name)
        if not isinstance(metadata, dict):
            raise ValueError("backup checksum manifest is invalid")
        expected = metadata.get("sha256")
        if (
            not isinstance(expected, str)
            or len(expected) != 71
            or not expected.startswith("sha256:")
            or any(character not in "0123456789abcdef" for character in expected[7:])
        ):
            raise ValueError("backup checksum manifest is invalid")
        path = backup / name
        if path.is_symlink() or not path.is_file():
            raise ValueError("backup file is unavailable")
        if _digest(path) != expected:
            raise BackupIntegrityError("backup checksum mismatch")
        paths[name] = path
    return paths[dump_name], paths[archive_name]


def restore_backup(
    backup: Path,
    isolated_root: Path,
    database_url: str,
    database_password: str,
    confirm_isolated: bool,
) -> None:
    if not confirm_isolated:
        raise ValueError("restore requires --confirm-isolated")
    backup = backup.resolve()
    isolated_root = isolated_root.resolve()
    if (
        isolated_root == backup
        or backup in isolated_root.parents
        or isolated_root in backup.parents
    ):
        raise ValueError("isolated restore target is unsafe")
    if isolated_root.exists() and any(isolated_root.iterdir()):
        raise ValueError("isolated restore target must be empty")

    loaded_manifest = json.loads((backup / "manifest.json").read_text(encoding="utf-8"))
    if not isinstance(loaded_manifest, dict):
        raise ValueError("backup manifest is invalid")
    manifest: dict[str, object] = loaded_manifest
    if manifest.get("backupVersion") != BACKUP_VERSION:
        raise ValueError("backup version is unsupported")
    dump, archive = _validated_backup_files(backup, manifest)
    args, env = _database_args(database_url, database_password)

    isolated_root.mkdir(parents=True, exist_ok=True)
    with tarfile.open(archive, "r") as handle:
        handle.extractall(isolated_root, filter="data")
    _run_postgres_tool(
        "pg_restore", [*args, "--clean", "--if-exists", str(dump)], env
    )


def _safe_tar_info(info: tarfile.TarInfo) -> tarfile.TarInfo:
    info.uid = info.gid = 0
    info.uname = info.gname = ""
    return info


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Connector backup and isolated restore")
    sub = parser.add_subparsers(dest="command", required=True)
    backup = sub.add_parser("backup")
    backup.add_argument("--output", type=Path, required=True)
    backup.add_argument("--evidence-root", type=Path, required=True)
    backup.add_argument("--confirm-quiesced", action="store_true")
    restore = sub.add_parser("restore")
    restore.add_argument("--backup", type=Path, required=True)
    restore.add_argument("--isolated-root", type=Path, required=True)
    restore.add_argument("--confirm-isolated", action="store_true")
    args = parser.parse_args(argv)
    try:
        if args.command == "backup":
            print(
                create_backup(
                    args.output,
                    _env("PROJECTA_CONNECTOR_BACKUP_DATABASE_URL"),
                    _env("PROJECTA_CONNECTOR_BACKUP_DATABASE_PASSWORD"),
                    args.evidence_root,
                    confirm_quiesced=args.confirm_quiesced,
                )
            )
        else:
            restore_backup(
                args.backup,
                args.isolated_root,
                _env("PROJECTA_CONNECTOR_BACKUP_DATABASE_URL"),
                _env("PROJECTA_CONNECTOR_BACKUP_DATABASE_PASSWORD"),
                args.confirm_isolated,
            )
    except (OSError, ValueError, subprocess.SubprocessError, tarfile.TarError) as error:
        reason = (
            "BACKUP_CHECKSUM_MISMATCH"
            if isinstance(error, BackupIntegrityError)
            else type(error).__name__
        )
        print(f"connector backup failed: {reason}", file=sys.stderr)
        return 1
    return 0


def _env(name: str) -> str:
    value = os.environ.get(name, "")
    if not value:
        raise ValueError(f"{name} is not configured")
    return value


if __name__ == "__main__":
    raise SystemExit(main())
