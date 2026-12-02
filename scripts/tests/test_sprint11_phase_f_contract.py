"""Static and executable contracts for Sprint 11 Phase F."""

from __future__ import annotations

from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]


def test_phase_f_scripts_and_compose_boundaries_exist() -> None:
    required = (
        "scripts/check_sprint11_repository_contract.py",
        "scripts/run_sprint11_validation.ps1",
        "scripts/run_sprint11_clean_compose.ps1",
        "scripts/generate_sprint11_acceptance_tls.ps1",
        "scripts/run_sprint11_teams_sandbox.ps1",
        "scripts/run_sprint11_github_public_issues_acceptance.ps1",
        "scripts/run_sprint11_github_public_issues_edit_journey.ps1",
        "scripts/provision_github_public_issues_setup.py",
        "scripts/check_sprint11_github_live_evidence.py",
    )
    for relative in required:
        assert (ROOT / relative).is_file()
    production = (ROOT / "compose.prod.yaml").read_text(encoding="utf-8")
    assert "networks: [private]" in production
    assert "networks: [edge]" in production
    assert "memory: 2G" in production and "memory: 512M" in production
    assert "KEYCLOAK_BOOTSTRAP_ADMIN_PASSWORD:?" in production
    assert "aliases: [auth.example.com, projecta.example.com]" in production
    assert "PROJECTA_API_OIDC_CA_FILE" in production
    assert "./infra/edge/tls/auth.crt:/etc/projecta/oidc/ca.crt:ro" in production
    assert "condition: service_started" in production[production.index("  edge:"):production.index("  connector-migrate:")]
    web = production[production.index("  web:"):production.index("\nsecrets:")]
    assert "depends_on: !reset []" in web


def test_clean_compose_runner_bootstraps_and_redacts_operator_material() -> None:
    runner = (ROOT / "scripts/run_sprint11_clean_compose.ps1").read_text(encoding="utf-8")
    for marker in (
        "Initialize OpenBao",
        "Manual unseal share 2",
        "Deterministic identity, secret, Teams, and GitHub journeys",
        "GitHub journeys",
        "Create web upstream before edge",
        "Start API and edge after foundations",
        "AppRole re-authentication",
        "operator-sensitive output redacted",
        "Revoke bootstrap root token",
    ):
        assert marker in runner
    assert "<operator-sensitive output redacted>" in runner
    assert '"infra/openbao/tls/tls.crt"' in runner
    assert '"infra/openbao/tls/tls.key"' in runner


def test_acceptance_tls_material_is_short_lived_and_git_ignored() -> None:
    generator = (ROOT / "scripts/generate_sprint11_acceptance_tls.ps1").read_text(encoding="utf-8")
    ignore = (ROOT / ".gitignore").read_text(encoding="utf-8")
    assert '"-days", "7"' in generator
    for marker in ("infra/openbao/tls/", "infra/keycloak/tls/", "infra/edge/tls/"):
        assert marker in ignore


def test_phase_f_repository_gate_rejects_paid_and_unbounded_surfaces() -> None:
    gate = (ROOT / "scripts/check_sprint11_repository_contract.py").read_text(encoding="utf-8")
    assert "key vault" in gate.lower()
    assert "max_replies_per_root" in gate
    assert "public connector DTOs stay provider-neutral" in gate


def test_zero_subscription_boundary_is_explicit() -> None:
    docs = "\n".join(
        (ROOT / relative).read_text(encoding="utf-8")
        for relative in (
            "docs/runbooks/identity-secret-operator-sprint-11.md",
            "docs/runbooks/teams-administrator-sprint-11.md",
            "compose.prod.yaml",
        )
    )
    assert "Azure Key Vault" not in docs
    assert "resource-specific consent" in docs
    assert "non-HA" in docs
