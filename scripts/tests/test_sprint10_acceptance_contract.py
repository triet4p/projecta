import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


class Sprint10AcceptanceContractTests(unittest.TestCase):
    def setUp(self) -> None:
        self.source = (ROOT / "scripts" / "run_native_system_tests.ps1").read_text(
            encoding="utf-8"
        )
        self.entrypoint = (ROOT / "scripts" / "run_sprint10_acceptance.ps1").read_text(
            encoding="utf-8"
        )

    def test_runner_owns_an_isolated_database_and_replays_persisted_web_state(self) -> None:
        self.assertIn("PROJECTA_NATIVE_SYSTEM_POSTGRES_ADMIN_URL", self.source)
        self.assertIn("PROJECTA_NATIVE_SYSTEM_DATABASE_NAME", self.source)
        self.assertIn("alembic", self.source)
        self.assertIn("alembic.ini", self.source)
        self.assertIn("sprint10.real.spec.ts", self.source)
        self.assertIn("sprint7.real.spec.ts", self.source)
        self.assertIn("sprint10.restart.real.spec.ts", self.source)
        self.assertIn("project-a|Project A;project-b|Project B", self.source)
        self.assertIn("Wait-HttpReady", self.source)
        self.assertIn("--app-dir", self.source)
        self.assertIn("native_system_app:app", self.source)
        self.assertNotIn("docker compose", self.source)
        self.assertIn("run_native_system_tests.ps1", self.entrypoint)

    def test_runner_scans_safe_logs_and_never_uses_provider_credentials(self) -> None:
        self.assertIn("Assert-SafeLogs", self.source)
        self.assertIn("secretReference", self.source)
        self.assertIn("https://w3id.org/projecta/", self.source)
        self.assertIn("OPENAI_API_KEY", self.source)
        self.assertIn("real-browser-credential", self.source)
        self.assertIn("PROJECTA_API_DISABLE_DOTENV", self.source)
        browser_source = (ROOT / "apps" / "web" / "tests" / "e2e" / "sprint7.real.spec.ts").read_text(
            encoding="utf-8"
        )
        self.assertIn('fill("http://127.0.0.1:1")', browser_source)
        self.assertNotIn("provider.example", browser_source)


if __name__ == "__main__":
    unittest.main()
