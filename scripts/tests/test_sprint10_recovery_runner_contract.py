import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]


class Sprint10RecoveryRunnerContractTests(unittest.TestCase):
    def setUp(self) -> None:
        self.source = (ROOT / "scripts" / "run_sprint10_recovery.ps1").read_text(encoding="utf-8")

    def test_runner_covers_native_backup_checksum_restore_replay_and_cleanup(self) -> None:
        for marker in (
            "initdb",
            "Start $Name PostgreSQL",
            "Stop source PostgreSQL before restore",
            "connector_backup.py",
            "connector_recovery_drill.py",
            "connector_recovery_fixture.py",
            "BACKUP_CHECKSUM_MISMATCH",
            "Verify destination state survived refused restore",
            "Remove-Item -LiteralPath $scratchRoot -Recurse -Force",
        ):
            self.assertIn(marker, self.source)

    def test_restore_requires_isolated_confirmation_and_native_checksums(self) -> None:
        self.assertIn("--confirm-quiesced", self.source)
        self.assertIn("--confirm-isolated", self.source)
        self.assertIn("connector-backup.v2", self.source)
        self.assertIn("checksums = $backupChecksums", self.source)

    def test_source_destination_and_evidence_stores_are_isolated_and_local(self) -> None:
        self.assertIn("127.0.0.1", self.source)
        self.assertIn("$sourceEvidence", self.source)
        self.assertIn("$destinationEvidence", self.source)
        self.assertIn(".tmp/connector-recovery-", self.source)
        self.assertIn("PROJECTA_API_DISABLE_DOTENV", self.source)
        self.assertNotIn("docker", self.source.lower())
