"""Repository contracts for the S11 production-shaped identity foundation."""

from pathlib import Path

import pytest

pytestmark = pytest.mark.local_contract


def root() -> Path:
    return Path(__file__).resolve().parents[2]


def test_identity_migration_and_runtime_contract_exist() -> None:
    migration = (root() / "apps/api/alembic/versions/0005_identity_sessions_memberships.py").read_text()
    oidc = (root() / "apps/api/src/projecta_api/identity/oidc.py").read_text()
    assert "projecta_sessions" in migration
    assert "projecta_project_memberships" in migration
    assert "projecta_oidc_login_attempts" in migration
    for marker in ("OIDC_ISSUER_INVALID", "OIDC_AUDIENCE_INVALID", "OIDC_SIGNATURE_INVALID", "OIDC_NONCE_INVALID", "code_challenge_method"):
        assert marker in oidc


def test_production_header_stripping_and_browser_cookie_boundary() -> None:
    context = (root() / "apps/api/src/projecta_api/context.py").read_text()
    client = (root() / "apps/web/src/api/client.ts").read_text()
    shell = (root() / "apps/web/src/shell/AuthShell.tsx").read_text()
    assert "x-projecta-context-secret" in context
    assert "runtime_mode == \"production\"" in context
    assert "credentials: \"same-origin\"" in client
    assert "Sign in" in shell and "Sign out" in shell
