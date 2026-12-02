import hashlib
import json
import sys
from pathlib import Path
from unittest.mock import patch

import pytest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))

import connector_backup
from connector_backup import BACKUP_VERSION, BackupIntegrityError, _database_args, create_backup, restore_backup


def test_backup_version_and_database_password_boundary() -> None:
    args, env = _database_args(
        "postgresql+psycopg://connector:password@example:5432/projecta",
        "password",
    )
    assert BACKUP_VERSION == "connector-backup.v2"
    assert "password" not in " ".join(args)
    assert env["PGPASSWORD"] == "password"


def test_backup_manifest_checksums_and_refuses_tampering_before_restore(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    evidence_root = tmp_path / "evidence"
    evidence_root.mkdir()
    (evidence_root / "record.json").write_text('{"id":"fixture"}', encoding="utf-8")
    backup = tmp_path / "backup"

    def create_test_dump(tool: str, args: list[str], env: dict[str, str]) -> None:
        assert tool == "pg_dump"
        dump = Path(args[args.index("--file") + 1])
        dump.write_bytes(b"synthetic PostgreSQL dump")

    monkeypatch.setattr(connector_backup, "_run_postgres_tool", create_test_dump)
    manifest_path = create_backup(
        backup,
        "postgresql+psycopg://connector@127.0.0.1:5432/projecta",
        "synthetic-password",
        evidence_root,
        confirm_quiesced=True,
    )
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    for name in ("connector-postgres.dump", "connector-evidence.tar"):
        content = (backup / name).read_bytes()
        expected = "sha256:" + hashlib.sha256(content).hexdigest()
        assert manifest["files"][name]["sha256"] == expected

    archive = backup / "connector-evidence.tar"
    archive.write_bytes(b"tampered evidence archive")
    destination = tmp_path / "isolated-destination"
    with patch.object(connector_backup, "_run_postgres_tool") as run_tool:
        with pytest.raises(BackupIntegrityError, match="checksum mismatch"):
            restore_backup(
                backup,
                destination,
                "postgresql+psycopg://connector@127.0.0.1:5432/projecta",
                "synthetic-password",
                confirm_isolated=True,
            )
        run_tool.assert_not_called()
    assert not destination.exists()


def test_backup_and_restore_require_confirmation_and_reject_overlapping_targets(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    evidence_root = tmp_path / "evidence"
    evidence_root.mkdir()
    with pytest.raises(ValueError, match="quiesced"):
        create_backup(
            tmp_path / "unconfirmed",
            "invalid",
            "unused",
            evidence_root,
            confirm_quiesced=False,
        )
    with pytest.raises(ValueError, match="confirm-isolated"):
        restore_backup(tmp_path / "missing", tmp_path / "restore", "invalid", "unused", False)

    def create_test_dump(tool: str, args: list[str], env: dict[str, str]) -> None:
        Path(args[args.index("--file") + 1]).write_bytes(b"synthetic PostgreSQL dump")

    monkeypatch.setattr(connector_backup, "_run_postgres_tool", create_test_dump)
    backup = tmp_path / "backup"
    create_backup(
        backup,
        "postgresql+psycopg://connector@127.0.0.1:5432/projecta",
        "synthetic-password",
        evidence_root,
        confirm_quiesced=True,
    )
    with pytest.raises(ValueError, match="isolated restore target is unsafe"):
        restore_backup(
            backup,
            backup / "nested",
            "postgresql+psycopg://connector@127.0.0.1:5432/projecta",
            "synthetic-password",
            confirm_isolated=True,
        )
    with pytest.raises(ValueError, match="isolated restore target is unsafe"):
        restore_backup(
            backup,
            tmp_path,
            "postgresql+psycopg://connector@127.0.0.1:5432/projecta",
            "synthetic-password",
            confirm_isolated=True,
        )


def test_postgres_backup_tools_do_not_fall_back_to_containers(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.delenv("PROJECTA_POSTGRES_BIN", raising=False)
    monkeypatch.setenv("PROJECTA_CONNECTOR_BACKUP_TOOL_IMAGE", "postgres:16.4-alpine")
    monkeypatch.setattr(connector_backup.shutil, "which", lambda _: None)
    with patch.object(connector_backup.subprocess, "run") as run_tool:
        with pytest.raises(FileNotFoundError, match="native PostgreSQL tool"):
            connector_backup._run_postgres_tool("pg_dump", ["--version"], {})
        run_tool.assert_not_called()
