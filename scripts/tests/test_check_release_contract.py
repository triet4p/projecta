import shutil
import tempfile
from pathlib import Path
from unittest import TestCase

from scripts.check_release_contract import (
    ReleaseContractError,
    declared_versions,
    desktop_lock_pins,
    release_notes,
    validate_desktop_locks,
    validate_release,
    version_from_tag,
)

ROOT = Path(__file__).resolve().parents[2]


class ReleaseContractTest(TestCase):
    def test_accepts_exact_semver_tag(self) -> None:
        self.assertEqual(version_from_tag("v0.4.0"), "0.4.0")

    def test_rejects_noncanonical_tags(self) -> None:
        for tag in ("0.4.0", "v0.4", "v01.4.0", "v0.4.0-rc1", "release-v0.4.0"):
            with self.subTest(tag=tag), self.assertRaises(ReleaseContractError):
                version_from_tag(tag)

    def test_extracts_only_requested_release_notes(self) -> None:
        changelog = """## [Unreleased]\n\n## [0.4.0] - 2026-08-10\n\n### Added\n\n- Current.\n\n## [0.3.0] - 2026-08-01\n\n### Added\n\n- Previous.\n"""
        notes = release_notes(changelog, "0.4.0")
        self.assertIn("Current", notes)
        self.assertNotIn("Previous", notes)

    def test_unreleased_candidate_keeps_every_component_version_closed(self) -> None:
        version = (ROOT / "VERSION").read_text(encoding="utf-8").strip()
        self.assertEqual(set(declared_versions(ROOT).values()), {version})

        # A candidate whose versions are closed but whose changelog has no
        # dated release section yet must still be rejected. Build that state
        # in a scratch root so the test holds before and after release day,
        # when the real changelog legitimately gains its dated section.
        manifest_files = (
            "VERSION",
            "apps/api/pyproject.toml",
            "apps/api/uv.lock",
            "apps/api/src/projecta_api/main.py",
            "apps/web/package.json",
            "apps/web/package-lock.json",
            "services/semantic-core/pom.xml",
            "apps/desktop/src-tauri/Cargo.toml",
            "apps/desktop/package.json",
            "apps/desktop/package-lock.json",
            "apps/desktop/src-tauri/tauri.conf.json",
        )
        with tempfile.TemporaryDirectory() as scratch:
            scratch_root = Path(scratch)
            for relative in manifest_files:
                target = scratch_root / relative
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(ROOT / relative, target)
            (scratch_root / "CHANGELOG.md").write_text(
                "## [Unreleased]\n\n### Added\n\n- Pending release.\n", encoding="utf-8"
            )
            with self.assertRaises(ReleaseContractError):
                validate_release(scratch_root, f"v{version}")

    def test_desktop_versions_join_the_closed_release_contract(self) -> None:
        versions = declared_versions(ROOT)
        self.assertEqual(
            {
                versions["desktop Cargo.toml"],
                versions["desktop package.json"],
                versions["desktop package-lock root"],
                versions["tauri.conf.json"],
            },
            {versions["VERSION"]},
        )
        self.assertEqual(set(versions.values()), {versions["VERSION"]})

    def test_desktop_lock_pins_match_the_reviewed_tauri_inputs(self) -> None:
        pins = validate_desktop_locks(ROOT)
        self.assertEqual(pins["cargo manifest tauri"], "=2.12.3")
        self.assertEqual(pins["cargo lock tauri"], "2.12.3")
        self.assertEqual(pins["npm lock node_modules/@tauri-apps/api"], "2.12.3")
        self.assertEqual(desktop_lock_pins(ROOT), pins)
