"""Runtime configuration for the application boundary."""

import os
from collections.abc import Mapping
from pathlib import Path
from typing import Literal, cast
from urllib.parse import quote

from pydantic import AnyHttpUrl, Field, SecretStr, field_validator, model_validator
from pydantic_settings import BaseSettings, SettingsConfigDict


def _projecta_env_file() -> str | None:
    """Load the repository .env for local runs unless the process is isolated."""
    if os.environ.get("PROJECTA_API_DISABLE_DOTENV", "").casefold() == "true":
        return None
    for parent in Path(__file__).resolve().parents:
        candidate = parent / ".env"
        if candidate.is_file():
            return str(candidate)
    return None

_RETIRED_PRODUCTION_SETTINGS = frozenset(
    {
        "oidc_issuer_url",
        "oidc_client_id",
        "oidc_redirect_uri",
        "oidc_audience",
        "oidc_ca_file",
        "identity_database_url",
        "session_max_age_seconds",
        "session_cookie_name",
        "csrf_cookie_name",
        "session_cookie_secure",
        "openbao_url",
        "openbao_role_id_file",
        "openbao_secret_id_file",
        "openbao_ca_file",
    }
)
_RETIRED_PRODUCTION_PREFIXES = (
    "projecta_api_oidc_",
    "projecta_api_openbao_",
    "projecta_api_session_",
    "projecta_api_csrf_",
    "openbao_",
)


def _is_configured(value: object) -> bool:
    return value is not None and not (isinstance(value, str) and not value.strip())


def _is_retired_production_setting(name: str) -> bool:
    normalized = name.casefold()
    unprefixed = normalized.removeprefix("projecta_api_")
    return (
        normalized in _RETIRED_PRODUCTION_SETTINGS
        or unprefixed in _RETIRED_PRODUCTION_SETTINGS
        or normalized.startswith(_RETIRED_PRODUCTION_PREFIXES)
    )


class Settings(BaseSettings):
    """Configuration for the per-user local application runtime."""

    model_config = SettingsConfigDict(
        env_prefix="PROJECTA_API_",
        env_file=_projecta_env_file(),
        env_ignore_empty=True,
        extra="ignore",
        populate_by_name=True,
    )

    @model_validator(mode="before")
    @classmethod
    def reject_retired_production_settings(cls, values: object) -> object:
        configured_names = {
            name for name, value in os.environ.items() if _is_configured(value)
        }
        raw: object = values
        if isinstance(raw, Mapping):
            entries = cast(Mapping[object, object], raw)
            configured_names.update(
                key
                for key, value in entries.items()
                if isinstance(key, str) and _is_configured(value)
            )
        if any(_is_retired_production_setting(name) for name in configured_names):
            raise ValueError(
                "retired production identity and secret-manager settings are not supported "
                "by the local-only API"
            )
        return values

    semantic_core_url: AnyHttpUrl = AnyHttpUrl("http://127.0.0.1:8080")
    # Empty means the application can still expose liveness, but every
    # project-scoped request must fail closed until deployment configures it.
    trusted_context_secret: str = ""
    # Experience starts without a provider profile; headless mode fails closed at operation time.
    llm_type: Literal["openai-response", "openai"] | None = Field(
        default=None, validation_alias="PROJECTA_LLM_TYPE"
    )
    llm_base_url: AnyHttpUrl | None = Field(default=None, validation_alias="PROJECTA_LLM_BASE_URL")
    llm_api_key: SecretStr = Field(default=SecretStr(""), validation_alias="PROJECTA_LLM_API_KEY")
    llm_model: str = Field(default="", validation_alias="PROJECTA_LLM_MODEL")
    local_suggestion_model: str = Field(
        default="", max_length=128, validation_alias="PROJECTA_LOCAL_SUGGESTION_MODEL"
    )
    runtime_mode: Literal["headless", "experience"] = "headless"

    @field_validator("runtime_mode", mode="before")
    @classmethod
    def reject_production_mode(cls, value: object) -> object:
        if value == "production":
            raise ValueError("production runtime mode is not supported by the local-only API")
        return value
    portable_export_lock_held: bool = Field(
        default=False, validation_alias="PROJECTA_API_PORTABLE_EXPORT_LOCK_HELD"
    )
    portable_import_lock_held: bool = Field(
        default=False, validation_alias="PROJECTA_API_PORTABLE_IMPORT_LOCK_HELD"
    )
    portable_import_root: Path | None = Field(
        default=None, validation_alias="PROJECTA_API_PORTABLE_IMPORT_ROOT"
    )
    portable_import_registry_path: Path | None = Field(
        default=None, validation_alias="PROJECTA_API_PORTABLE_IMPORT_REGISTRY_PATH"
    )
    portable_import_restart_file: Path | None = Field(
        default=None, validation_alias="PROJECTA_API_PORTABLE_IMPORT_RESTART_FILE"
    )
    portable_import_staging_copy: bool = Field(
        default=False, validation_alias="PROJECTA_API_PORTABLE_IMPORT_STAGING_COPY"
    )
    portable_import_runtime_id: str = Field(
        default="", validation_alias="PROJECTA_API_RUNTIME_ID"
    )
    operational_database_path: str = Field(
        default=":memory:", validation_alias="PROJECTA_API_OPERATIONAL_DATABASE_PATH"
    )
    connector_database_host: str = Field(default="", validation_alias="PROJECTA_CONNECTOR_DATABASE_HOST")
    connector_database_port: int = Field(default=5432, validation_alias="PROJECTA_CONNECTOR_DATABASE_PORT")
    connector_database_name: str = Field(default="", validation_alias="PROJECTA_CONNECTOR_DATABASE_NAME")
    connector_database_user: str = Field(default="", validation_alias="PROJECTA_CONNECTOR_DATABASE_USER")
    connector_database_password: SecretStr = Field(
        default=SecretStr(""), validation_alias="PROJECTA_CONNECTOR_DATABASE_PASSWORD"
    )
    connector_database_url: str | None = Field(
        default=None, validation_alias="PROJECTA_CONNECTOR_DATABASE_URL"
    )
    evidence_root: Path = Field(
        default=Path("/var/lib/projecta/evidence"), validation_alias="PROJECTA_EVIDENCE_ROOT"
    )
    web_assets_directory: Path | None = Field(
        default=None, validation_alias="PROJECTA_API_WEB_ASSETS_DIRECTORY"
    )
    secret_store_master_key: SecretStr | None = None
    experience_actor_id: str | None = None
    # Comma-separated server-owned allowlist. Empty means catalog operations fail closed.
    experience_project_catalog: str = ""
    connector_local_admin_enabled: bool = Field(
        default=False, validation_alias="PROJECTA_CONNECTOR_LOCAL_ADMIN_ENABLED"
    )

    def connector_sync_database_url(self) -> str:
        """Return the connector DB URL without embedding credentials in a URL."""
        if self.connector_database_url:
            return self.connector_database_url
        if not all(
            (
                self.connector_database_host,
                self.connector_database_name,
                self.connector_database_user,
                self.connector_database_password.get_secret_value(),
            )
        ):
            raise ValueError("connector PostgreSQL configuration is incomplete")
        user = quote(self.connector_database_user, safe="")
        password = quote(self.connector_database_password.get_secret_value(), safe="")
        database = quote(self.connector_database_name, safe="")
        return (
            f"postgresql+psycopg://{user}:{password}"
            f"@{self.connector_database_host}:{self.connector_database_port}/{database}"
        )
