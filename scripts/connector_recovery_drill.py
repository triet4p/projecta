"""Verify an isolated connector backup restore without touching shared state."""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
import tarfile
from pathlib import Path

from connector_backup import BACKUP_VERSION, BackupIntegrityError, restore_backup


def verify_evidence(isolated_root: Path) -> int:
    evidence = isolated_root / "evidence"
    references: set[str] = set()
    for metadata in evidence.rglob("metadata.json"):
        payload = json.loads(metadata.read_text(encoding="utf-8"))
        reference = str(payload["evidence_reference"])
        if reference in references:
            raise ValueError("duplicate evidence reference after restore")
        references.add(reference)
    return len(references)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Connector isolated recovery drill")
    parser.add_argument("--backup", type=Path, required=True)
    parser.add_argument("--isolated-root", type=Path, required=True)
    parser.add_argument("--confirm-isolated", action="store_true")
    args = parser.parse_args(argv)
    try:
        manifest = json.loads((args.backup / "manifest.json").read_text(encoding="utf-8"))
        if not isinstance(manifest, dict) or manifest.get("backupVersion") != BACKUP_VERSION:
            raise ValueError("backup version is unsupported")
        from connector_backup import _env

        restore_backup(
            args.backup,
            args.isolated_root,
            _env("PROJECTA_CONNECTOR_BACKUP_DATABASE_URL"),
            _env("PROJECTA_CONNECTOR_BACKUP_DATABASE_PASSWORD"),
            args.confirm_isolated,
        )
        print(f"restored evidence objects: {verify_evidence(args.isolated_root)}")
    except BackupIntegrityError:
        print("connector recovery failed: BACKUP_CHECKSUM_MISMATCH", file=sys.stderr)
        return 1
    except (OSError, ValueError, subprocess.SubprocessError, tarfile.TarError):
        print("connector recovery failed: RECOVERY_REFUSED", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
