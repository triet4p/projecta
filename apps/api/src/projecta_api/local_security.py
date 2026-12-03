"""Local route capability seam for server-established request context."""

from __future__ import annotations

from fastapi import Request

from projecta_api.context import TrustedRequestContext



def require_capability(
    request: Request, context: TrustedRequestContext, capability: str
) -> None:
    """Preserve local capability callers; project scope comes from trusted context."""
