"""Finite HTTP failures shared by request policy and production identity."""


class IdentityError(RuntimeError):
    """Finite public identity failure."""

    def __init__(self, code: str, status_code: int = 401) -> None:
        self.code = code
        self.status_code = status_code
        super().__init__(code)
