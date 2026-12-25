"""Python client for a running TodayAI Mail server."""

from .client import TodayAIMail, __version__
from .errors import (
    AuthError,
    BadRequestError,
    ConnectionFailedError,
    ForbiddenError,
    NotFoundError,
    RateLimitedError,
    SessionExpiredError,
    TodayAIMailError,
    UpstreamError,
)

__all__ = [
    "TodayAIMail",
    "__version__",
    "TodayAIMailError",
    "BadRequestError",
    "AuthError",
    "SessionExpiredError",
    "ForbiddenError",
    "NotFoundError",
    "RateLimitedError",
    "UpstreamError",
    "ConnectionFailedError",
]
