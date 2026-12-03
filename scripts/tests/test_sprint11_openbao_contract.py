"""Repository contracts for the S11 OpenBao production-shaped boundary."""

from pathlib import Path


def root() -> Path:
    return Path(__file__).resolve().parents[2]


def test_versioned_adapter_contract_is_present() -> None:
    ports = (root() / "apps/api/src/projecta_api/configuration/ports.py").read_text()
    adapter = (root() / "apps/api/src/projecta_api/secrets/openbao.py").read_text()
    assert "class SecretScope" in ports and "class VersionedSecretStore" in ports
    for marker in ("create_scoped", "resolve_scoped", "rotate_scoped", "revoke_scoped", "SCOPE_REQUIRED", "cache_ttl_seconds"):
        assert marker in adapter

def test_production_composition_requires_openbao_for_connector_runtime() -> None:
    main = (root() / "apps/api/src/projecta_api/main.py").read_text()
    secrets = (root() / "apps/api/src/projecta_api/connectors/secrets.py").read_text()
    assert "not isinstance(secret_store, OpenBaoSecretStore)" in main
    assert "SECRET_MANAGER_UNAVAILABLE" in main
    assert "installation.revision" in secrets
    assert "providerTenant" in secrets
    assert "SECRET_SEALED" in secrets and "SECRET_REVOKED" in secrets
