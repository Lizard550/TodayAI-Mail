"""Errors raised by the TodayAI Mail Python client."""

from __future__ import annotations

from typing import Any, Optional


class TodayAIMailError(Exception):
    """Base error carrying the server status, error label and detail."""

    def __init__(
        self,
        detail: str,
        *,
        status: Optional[int] = None,
        error: Optional[str] = None,
        payload: Any = None,
    ) -> None:
        super().__init__(detail)
        self.detail = detail
        self.status = status
        self.error = error
        self.payload = payload

    def __str__(self) -> str:
        parts = []
        if self.status is not None:
            parts.append(str(self.status))
        if self.error:
            parts.append(self.error)
        parts.append(self.detail)
        return ": ".join(parts)


class BadRequestError(TodayAIMailError):
    """The server refused the request body or a field value."""


class AuthError(TodayAIMailError):
    """The api key header is missing or wrong."""


class SessionExpiredError(TodayAIMailError):
    """Today rejected the saved session of the owning account."""


class ForbiddenError(TodayAIMailError):
    """The readonly api key cannot reach this route."""


class NotFoundError(TodayAIMailError):
    """The named account, connection or message was not found."""


class RateLimitedError(TodayAIMailError):
    """A per minute limit was exceeded."""


class UpstreamError(TodayAIMailError):
    """The Today upstream failed, refused or timed out."""


class ConnectionFailedError(TodayAIMailError):
    """The TodayAI Mail server could not be reached at all."""


def error_from_response(status: int, payload: Any) -> TodayAIMailError:
    """Build the most specific error type for a server error reply."""
    if isinstance(payload, dict):
        error = payload.get("error")
        detail = payload.get("detail") or payload.get("message") or "request failed"
    else:
        error = None
        detail = str(payload) if payload else "request failed"
    kwargs = {"status": status, "error": error, "payload": payload}
    if error == "session_expired":
        return SessionExpiredError(str(detail), **kwargs)
    if status == 400:
        return BadRequestError(str(detail), **kwargs)
    if status == 401:
        return AuthError(str(detail), **kwargs)
    if status == 403:
        return ForbiddenError(str(detail), **kwargs)
    if status == 404:
        return NotFoundError(str(detail), **kwargs)
    if status == 429:
        return RateLimitedError(str(detail), **kwargs)
    if status >= 500:
        return UpstreamError(str(detail), **kwargs)
    return TodayAIMailError(str(detail), **kwargs)
