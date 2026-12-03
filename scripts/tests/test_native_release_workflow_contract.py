from pathlib import Path
import re
from unittest import TestCase


ROOT = Path(__file__).resolve().parents[2]


class NativeReleaseWorkflowContractTests(TestCase):
    def setUp(self) -> None:
        self.source = (ROOT / ".github/workflows/release.yml").read_text(encoding="utf-8")

    def test_publish_waits_for_the_proven_native_gate_set(self) -> None:
        publish = self.source.split("\n  publish:", 1)[1]
        match = re.search(r"(?m)^    needs:\n((?:      - [a-z0-9-]+\n)+)", publish)
        self.assertIsNotNone(match)
        if match is None:
            self.fail("publish must declare its native gate dependencies")
        dependencies = re.findall(r"(?m)^      - ([a-z0-9-]+)$", match.group(1))
        self.assertEqual(
            dependencies,
            [
                "release-contract",
                "api",
                "web",
                "desktop-tauri",
                "semantic-core",
                "repository-contracts",
                "system",
                "sprint10-validation",
                "sprint10-acceptance",
                "sprint10-recovery",
                "sprint10-frontend-format",
                "sprint10-connector-security",
            ],
        )

    def test_workflow_has_no_container_jobs_or_production_only_sprint_jobs(self) -> None:
        self.assertNotRegex(self.source, r"(?m)^ {4}(?:services|container):")
        self.assertNotRegex(
            self.source.lower(),
            r"\bdocker\s+(?:compose|build|run)\b|compose\.(?:dev|prod)?\.ya?ml|dockerfile|\.dockerignore",
        )
        for job in ("sprint11-deterministic", "sprint11-acceptance", "sprint11-recovery"):
            self.assertNotRegex(self.source, rf"(?m)^  {job}:")


if __name__ == "__main__":
    import unittest

    unittest.main()
