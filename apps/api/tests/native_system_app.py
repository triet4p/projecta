"""Loopback application composition used by the native system acceptance runner."""

import os

from projecta_api.config import Settings
from projecta_api.loopback_boundary import LoopbackBoundaryMiddleware
from projecta_api.main import create_app

settings = Settings(_env_file=None)
application = create_app(settings=settings)
app = LoopbackBoundaryMiddleware(application, int(os.environ["PROJECTA_API_PORT"]))
