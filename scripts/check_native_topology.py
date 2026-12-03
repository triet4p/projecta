"""Fail if active workflows or runtime code regain Docker/Compose dependencies."""

from __future__ import annotations

from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
ACTIVE_ROOTS = (
    ".github/workflows",
    "scripts",
    "apps/api/src",
    "apps/web/src",
    "services/semantic-core/src/main",
    "infra",
)
SOURCE_SUFFIXES = {
    ".conf",
    ".js",
    ".mjs",
    ".properties",
    ".ps1",
    ".py",
    ".sh",
    ".toml",
    ".ts",
    ".tsx",
    ".xml",
    ".yaml",
    ".yml",
}
IGNORED_PARTS = {
    ".pytest_cache",
    ".ruff_cache",
    ".venv",
    "__pycache__",
    "build",
    "dist",
    "node_modules",
    "target",
    "tests",
}
RETIRED_REFERENCE = re.compile(
    r"\bdocker(?:\.exe)?\s+(?:compose|build|run|pull|push|exec|ps|logs|inspect|rm|network|volume|image)\b"
    r"|\bcompose(?:\.(?:dev|prod))?\.ya?ml\b"
    r"|\bDockerfile\b|\.dockerignore\b|\binfra[\\/]docker\b",
    re.IGNORECASE,
)
REQUIRED_NATIVE_ASSETS = (
    "scripts/build_native_package.py",
    "scripts/build_windows_installer.py",
    "scripts/projecta_local.py",
    "scripts/projecta_start.ps1",
    "scripts/bootstrap_fuseki.py",
    "scripts/setup-local-env.ps1",
    "scripts/check_sprint8_health_contract.ps1",
    "scripts/check_secret_leaks.ps1",
    "scripts/connector_backup.py",
    "scripts/run_sprint10_recovery.ps1",
    "scripts/run_native_semantic_tests.ps1",
    "scripts/run_native_system_tests.ps1",
)
REMOVED_PATHS = (
    "compose.yaml",
    "compose.dev.yaml",
    "compose.prod.yaml",
    "apps/api/Dockerfile",
    "apps/api/.dockerignore",
    "apps/web/Dockerfile",
    "apps/web/.dockerignore",
    "apps/web/nginx.conf",
    "apps/web/scripts/check-nginx-config.mjs",
    "services/semantic-core/Dockerfile",
    "services/semantic-core/.dockerignore",
    "scripts/check_sprint11_repository_contract.py",
    "scripts/run_sprint11_validation.ps1",
    "scripts/run_sprint11_clean_compose.ps1",
    "scripts/run_system_tests.ps1",
)


def _active_source_files() -> list[Path]:
    files: list[Path] = []
    checker = Path(__file__).resolve()
    for relative_root in ACTIVE_ROOTS:
        root = ROOT / relative_root
        if not root.is_dir():
            continue
        for path in root.rglob("*"):
            if not path.is_file() or path.suffix.lower() not in SOURCE_SUFFIXES:
                continue
            if path.resolve() == checker:
                continue
            if IGNORED_PARTS.intersection(path.relative_to(ROOT).parts):
                continue
            files.append(path)
    return sorted(files, key=lambda path: path.as_posix())


def _failures() -> list[str]:
    failures: list[str] = []
    for relative_path in REQUIRED_NATIVE_ASSETS:
        if not (ROOT / relative_path).is_file():
            failures.append(f"required native tool is missing: {relative_path}")
    for relative_path in REMOVED_PATHS:
        if (ROOT / relative_path).exists():
            failures.append(f"retired Docker/Compose asset remains: {relative_path}")

    for root_name in ("apps", "services", "infra"):
        for path in (ROOT / root_name).rglob("*"):
            if path.is_file() and path.name in {"Dockerfile", ".dockerignore"}:
                if not IGNORED_PARTS.intersection(path.relative_to(ROOT).parts):
                    failures.append(f"container build asset remains: {path.relative_to(ROOT)}")

    docker_root = ROOT / "infra" / "docker"
    if docker_root.is_dir() and any(path.is_file() for path in docker_root.rglob("*")):
        failures.append("container infrastructure remains under infra/docker")

    for workflow in (ROOT / ".github" / "workflows").glob("*.y*ml"):
        source = workflow.read_text(encoding="utf-8")
        if re.search(r"(?m)^ {4}(?:services|container):\s*$", source):
            failures.append(f"workflow still declares a container service: {workflow.relative_to(ROOT)}")

    for path in _active_source_files():
        source = path.read_text(encoding="utf-8")
        if RETIRED_REFERENCE.search(source):
            failures.append(f"active Docker/Compose reference remains: {path.relative_to(ROOT)}")
    return failures


def main() -> int:
    failures = _failures()
    if failures:
        for failure in failures:
            print(f"FAIL {failure}")
        return 1
    print("PASS active workflows and runtime paths are Docker/Compose-free")
    print("PASS native build, health, setup, backup, and recovery tools remain")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
