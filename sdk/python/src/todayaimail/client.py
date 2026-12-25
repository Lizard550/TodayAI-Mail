"""A thin synchronous client for a running TodayAI Mail server.

The Rust server stays the backend. It owns the Today AI sessions, the
account map and every mail read. This client only speaks its HTTP API
with the api key header attached and returns the JSON replies as plain
dictionaries, exactly as the server sends them.
"""

from __future__ import annotations

import json
import socket
import urllib.error
import urllib.parse
import urllib.request
from typing import Any, Dict, Optional, Union

from .errors import ConnectionFailedError, TodayAIMailError, error_from_response

__version__ = "0.1.0"

JsonDict = Dict[str, Any]


def _clean(payload: JsonDict) -> JsonDict:
    """Drop fields the caller left unset so server defaults apply."""
    return {key: value for key, value in payload.items() if value is not None}


class TodayAIMail:
    """Client for one TodayAI Mail server.

    ``base_url`` is where the Rust server listens, for example
    ``http://127.0.0.1:8787`` or a tunnel link. ``api_key`` is the
    ``server.api_key`` value from its config, or the readonly key for a
    bot that only reads mail. ``timeout`` is in seconds and can be
    overridden per call. Mail reads wait on a Today AI chat turn, so
    keep the timeout generous.
    """

    def __init__(
        self,
        base_url: str = "http://127.0.0.1:8787",
        api_key: Optional[str] = None,
        timeout: float = 120.0,
    ) -> None:
        parsed = urllib.parse.urlparse(base_url)
        if parsed.scheme not in ("http", "https") or not parsed.netloc:
            raise ValueError("base_url must be an http or https url")
        self.base_url = base_url.rstrip("/")
        self.api_key = api_key
        self.timeout = timeout

    def __repr__(self) -> str:
        return "TodayAIMail(base_url={!r})".format(self.base_url)

    # Transport -----------------------------------------------------

    def _request(
        self,
        method: str,
        path: str,
        body: Optional[JsonDict] = None,
        query: Optional[JsonDict] = None,
        timeout: Optional[float] = None,
    ) -> JsonDict:
        url = self.base_url + path
        if query:
            url += "?" + urllib.parse.urlencode(_clean(query))
        data = None
        headers = {
            "Accept": "application/json",
            "User-Agent": "todayaimail-python/" + __version__,
        }
        if body is not None:
            data = json.dumps(body).encode("utf-8")
            headers["Content-Type"] = "application/json"
        if self.api_key and path.startswith("/api/"):
            headers["X-API-Key"] = self.api_key
        request = urllib.request.Request(url, data=data, headers=headers, method=method)
        try:
            with urllib.request.urlopen(
                request, timeout=self.timeout if timeout is None else timeout
            ) as response:
                raw = response.read()
                status = response.status
        except urllib.error.HTTPError as exc:
            raw = exc.read()
            status = exc.code
        except (urllib.error.URLError, socket.timeout, TimeoutError) as exc:
            raise ConnectionFailedError(
                "could not reach the TodayAI Mail server at {}: {}".format(
                    self.base_url, exc
                )
            ) from exc
        payload: Any = None
        if raw:
            try:
                payload = json.loads(raw.decode("utf-8"))
            except (UnicodeDecodeError, json.JSONDecodeError) as exc:
                raise TodayAIMailError(
                    "the server answered with a body that is not JSON",
                    status=status,
                    payload=raw[:200],
                ) from exc
        if status >= 400 or (isinstance(payload, dict) and payload.get("ok") is False):
            raise error_from_response(status, payload)
        if not isinstance(payload, dict):
            raise TodayAIMailError(
                "the server answered with an unexpected JSON shape",
                status=status,
                payload=payload,
            )
        return payload

    # Health and session ---------------------------------------------

    def health(self, *, timeout: Optional[float] = None) -> JsonDict:
        """Process health, whether a session is connected, auth state."""
        return self._request("GET", "/healthz", timeout=timeout)

    def session(self, *, timeout: Optional[float] = None) -> JsonDict:
        """Connected Today account count and tunnel state."""
        return self._request("GET", "/api/session", timeout=timeout)

    def settings(self, *, timeout: Optional[float] = None) -> JsonDict:
        """Live config with api keys redacted, plus connection state."""
        return self._request("GET", "/api/settings", timeout=timeout)

    def login_otp(self, email: str, *, timeout: Optional[float] = None) -> JsonDict:
        """Ask Today to email a login code. Full key only."""
        return self._request(
            "POST", "/api/login/otp", {"email": email}, timeout=timeout
        )

    def login_verify(
        self, email: str, code: str, *, timeout: Optional[float] = None
    ) -> JsonDict:
        """Verify a login code and add or refresh that Today account."""
        return self._request(
            "POST",
            "/api/login/verify",
            {"email": email, "code": code},
            timeout=timeout,
        )

    def logout(self, *, timeout: Optional[float] = None) -> JsonDict:
        """Remove every saved Today account and session. Full key only."""
        return self._request("POST", "/api/logout", {}, timeout=timeout)

    # Accounts --------------------------------------------------------

    def accounts(self, *, timeout: Optional[float] = None) -> JsonDict:
        """Every Today account with its Gmail, from the cached map."""
        return self._request("GET", "/api/accounts", timeout=timeout)

    def gmail_accounts(
        self,
        account_id: Optional[str] = None,
        *,
        refresh: bool = False,
        timeout: Optional[float] = None,
    ) -> JsonDict:
        """Connected Gmail accounts, slot limits and connection ids.

        Answered from the cached map. ``refresh=True`` re-reads one
        account from Today first and needs the full key together with
        an ``account_id``.
        """
        body = _clean({"account_id": account_id})
        if refresh:
            body["refresh"] = True
        return self._request(
            "POST", "/api/mail/direct/accounts", body, timeout=timeout
        )

    def refresh_account(
        self, account_id: str, *, timeout: Optional[float] = None
    ) -> JsonDict:
        """Re-read one Today account from Today into the map."""
        return self._request(
            "POST",
            "/api/accounts/refresh",
            {"account_id": account_id},
            timeout=timeout,
        )

    def remove_account(
        self, account_id: str, *, timeout: Optional[float] = None
    ) -> JsonDict:
        """Remove one Today account and its saved session."""
        return self._request(
            "POST",
            "/api/accounts/remove",
            {"account_id": account_id},
            timeout=timeout,
        )

    def connect_gmail(
        self,
        account_id: Optional[str] = None,
        *,
        timeout: Optional[float] = None,
    ) -> JsonDict:
        """Start connecting a Gmail into one Today account.

        Open the returned ``authorization_url`` in a browser, then poll
        :meth:`connect_status` with the returned ``state``.
        """
        return self._request(
            "POST",
            "/api/mail/direct/connect",
            _clean({"account_id": account_id}),
            timeout=timeout,
        )

    def connect_status(
        self, state: str, *, timeout: Optional[float] = None
    ) -> JsonDict:
        """Poll a Gmail connect flow started by :meth:`connect_gmail`."""
        return self._request(
            "POST",
            "/api/mail/direct/connect/status",
            {"state": state},
            timeout=timeout,
        )

    def disconnect_gmail(
        self, connection_id: str, *, timeout: Optional[float] = None
    ) -> JsonDict:
        """Disconnect one Gmail by its connectionId from the map."""
        return self._request(
            "POST",
            "/api/mail/direct/disconnect",
            {"connectionId": connection_id},
            timeout=timeout,
        )

    # Mail -------------------------------------------------------------

    def list_mail(
        self,
        from_: Optional[str] = None,
        to: Optional[str] = None,
        *,
        subject: Optional[str] = None,
        since: Optional[str] = None,
        unread: Optional[bool] = None,
        limit: Optional[int] = None,
        fresh: bool = False,
        timeout: Optional[float] = None,
        **kwargs: Any,
    ) -> JsonDict:
        """List Gmail accounts, or messages when sender or recipient given.

        With no sender and no recipient this answers every connected
        Gmail from the cached map. With either one it lists messages
        like :meth:`inbox`.
        """
        body = self._mail_query(from_, to, subject, since, unread, limit, fresh, kwargs)
        return self._request("POST", "/api/mail/list", body, timeout=timeout)

    def inbox(
        self,
        from_: Optional[str] = None,
        to: Optional[str] = None,
        *,
        subject: Optional[str] = None,
        since: Optional[str] = None,
        unread: Optional[bool] = None,
        limit: Optional[int] = None,
        fresh: bool = False,
        timeout: Optional[float] = None,
        **kwargs: Any,
    ) -> JsonDict:
        """List messages from one sender in one Gmail inbox, newest first.

        ``from_`` is who sent the mail and ``to`` is whose Gmail is
        read. Every message carries ``otp`` and ``urls`` extracted and
        validated by the server. Send ``fresh=True`` when polling for a
        one time code so a cached reply cannot hide it.
        """
        body = self._mail_query(from_, to, subject, since, unread, limit, fresh, kwargs)
        return self._request("POST", "/api/mail/inbox", body, timeout=timeout)

    @staticmethod
    def _mail_query(from_, to, subject, since, unread, limit, fresh, kwargs):
        if from_ is None:
            from_ = kwargs.pop("from", None)
        if kwargs:
            raise TypeError(
                "unexpected argument: {}".format(", ".join(sorted(kwargs)))
            )
        body = _clean(
            {
                "from": from_,
                "to": to,
                "subject": subject,
                "since": since,
                "unread": unread,
                "limit": limit,
            }
        )
        if fresh:
            body["fresh"] = True
        return body

    def latest_otp(
        self,
        from_: str,
        to: str,
        *,
        subject: Optional[str] = None,
        since: Optional[str] = None,
        unread: Optional[bool] = None,
        limit: int = 10,
        fresh: bool = True,
        timeout: Optional[float] = None,
    ) -> Optional[str]:
        """The newest verification code from one sender, or None."""
        reply = self.inbox(
            from_,
            to,
            subject=subject,
            since=since,
            unread=unread,
            limit=limit,
            fresh=fresh,
            timeout=timeout,
        )
        for message in reply.get("messages", []):
            if message.get("otp"):
                return message["otp"]
        return None

    def get_email(
        self,
        id: Optional[str] = None,
        from_: Optional[str] = None,
        to: Optional[str] = None,
        *,
        subject: Optional[str] = None,
        date: Optional[str] = None,
        fresh: bool = False,
        timeout: Optional[float] = None,
        **kwargs: Any,
    ) -> JsonDict:
        """Read one full email by id, or by sender, recipient and subject.

        The returned ``message`` carries the full body plus ``otp`` and
        ``urls`` validated against that body.
        """
        if from_ is None:
            from_ = kwargs.pop("from", None)
        if kwargs:
            raise TypeError(
                "unexpected argument: {}".format(", ".join(sorted(kwargs)))
            )
        body = _clean(
            {
                "id": id,
                "from": from_,
                "to": to,
                "subject": subject,
                "date": date,
            }
        )
        if fresh:
            body["fresh"] = True
        return self._request("POST", "/api/mail/get", body, timeout=timeout)

    # Backup, audit, model, logs ---------------------------------------

    def backup(self, password: str, *, timeout: Optional[float] = None) -> JsonDict:
        """Seal accounts and sessions under a backup password.

        Save the returned ``backup`` field as a JSON file. The password
        is never stored by the server, and a forgotten password means
        the backup cannot be opened. Full key only.
        """
        return self._request(
            "POST", "/api/backup", {"password": password}, timeout=timeout
        )

    def restore(
        self,
        password: str,
        backup: Union[JsonDict, str],
        *,
        timeout: Optional[float] = None,
    ) -> JsonDict:
        """Restore accounts and sessions from a backup envelope.

        ``backup`` is the envelope object from the backup file, or the
        raw file text. Current accounts are replaced only after the
        envelope opens cleanly, so a wrong password changes nothing.
        Full key only.
        """
        return self._request(
            "POST",
            "/api/restore",
            {"password": password, "backup": backup},
            timeout=timeout,
        )

    def audit(
        self, limit: int = 200, *, timeout: Optional[float] = None
    ) -> JsonDict:
        """Recent api access audit entries, newest first. Full key only."""
        return self._request(
            "GET", "/api/audit", query={"limit": limit}, timeout=timeout
        )

    def logs(self, limit: int = 200, *, timeout: Optional[float] = None) -> JsonDict:
        """Recent request log entries, newest first."""
        return self._request(
            "GET", "/api/logs", query={"limit": limit}, timeout=timeout
        )

    def clear_logs(self, *, timeout: Optional[float] = None) -> JsonDict:
        """Clear the in memory request log view."""
        return self._request("DELETE", "/api/logs", timeout=timeout)

    def models(self, *, timeout: Optional[float] = None) -> JsonDict:
        """Models available to the connected account and the selected one."""
        return self._request("GET", "/api/models", timeout=timeout)

    def set_model(self, model: str, *, timeout: Optional[float] = None) -> JsonDict:
        """Switch the model used for mail prompts. Full key only."""
        return self._request(
            "POST", "/api/model", {"model": model}, timeout=timeout
        )
