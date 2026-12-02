from pathlib import Path
import re
from unittest import TestCase


ROOT = Path(__file__).resolve().parents[2]


class Sprint11ReleaseWorkflowContractTests(TestCase):
    def setUp(self) -> None:
        self.source = (ROOT / ".github/workflows/release.yml").read_text(encoding="utf-8")

    def test_publish_requires_sprint11_gates(self) -> None:
        publish = self.source.split("\n  publish:", 1)[1]
        for job in ("sprint11-deterministic", "sprint11-acceptance", "sprint11-recovery"):
            self.assertIn(job, self.source)
            self.assertIn(job, publish)

    def test_sprint11_gates_are_deterministic_and_no_live_provider_job(self) -> None:
        for job in ("sprint11-deterministic", "sprint11-acceptance", "sprint11-recovery"):
            section = self.source.split(f"\n  {job}:", 1)[1]
            next_job = re.search(r"\n  [a-z0-9-]+:", section)
            if next_job is not None:
                section = section[: next_job.start()]
            self.assertNotIn("continue-on-error", section)
            self.assertNotIn("if: always()", section)
        self.assertIn("run_sprint11_validation.ps1 -SkipComposeConfig", self.source)
        self.assertIn("run_sprint11_clean_compose.ps1 -ConfigOnly", self.source)
        self.assertNotIn("run_sprint11_github_public_issues_acceptance.ps1", self.source)
        self.assertIn("quota waiver", self.source)
    def test_sprint11_recovery_job_uses_local_secret_and_rollback_contracts(self) -> None:
        recovery = self.source.split("\n  sprint11-recovery:", 1)[1].split("\n  publish:", 1)[0]
        for marker in (
            "test_application_secret_store_encrypts_and_resolves_opaque_references",
            "test_experience_context_and_settings_boundary_is_server_owned",
            "test_rotation_and_profile_removal_delete_old_secret",
            "test_backup_restore_preserves_pre_restore_state",
            "test_restore_failure_rolls_back_and_retains_attempted_state",
            "test_restore_partial_failure_preserves_full_original_state",
            "test_backup_restore_rejects_unmanifested_files",
        ):
            self.assertIn(marker, recovery)
        for marker in (
            "test_sprint11_phase_f_contract.py",
            "test_sprint11_openbao.py",
            "run_sprint11_cold_recovery.ps1",
            "approle",
            "tls.crt",
        ):
            self.assertNotIn(marker, recovery.lower())


if __name__ == "__main__":
    import unittest

    unittest.main()
