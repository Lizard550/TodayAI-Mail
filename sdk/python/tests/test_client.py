"""Client tests against a local mock of the TodayAI Mail server."""

import json
import sys
import threading
import unittest
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "src"))

from todayaimail import (  # noqa: E402
    AuthError,
    RateLimitedError,
    SessionExpiredError,
    TodayAIMail,
)

SEEN = []


class MockHandler(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def _reply(self, status, payload):
        body = json.dumps(payload).encode("utf-8")
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def _handle(self):
        length = int(self.headers.get("Content-Length") or 0)
        raw = self.rfile.read(length) if length else b""
        body = json.loads(raw) if raw else None
        SEEN.append(
            {
                "method": self.command,
                "path": self.path,
                "api_key": self.headers.get("X-API-Key"),
                "body": body,
            }
        )
        route = self.path.split("?")[0]
        if route == "/healthz":
            self._reply(200, {"ok": True, "connected": True,
                              "auth_required": True, "version": "0.1.0"})
        elif route == "/api/mail/inbox":
            if body.get("to") == "expired@gmail.com":
                self._reply(401, {"ok": False, "error": "session_expired",
                                  "detail": "the Today session for today-2 expired"})
            elif body.get("from") == "spam@example.com":
                self._reply(429, {"ok": False, "error": "rate_limited",
                                  "detail": "mail rate limit exceeded"})
            else:
                self._reply(200, {"ok": True, "messages": [{
                    "id": "m1", "from": body["from"], "to": body["to"],
                    "subject": "Verify", "date": "2026-12-25T10:00:00+08:00",
                    "snippet": "Use A7K9Q2 to continue", "unread": True,
                    "otp": "A7K9Q2",
                    "urls": ["https://example.com/verify?token=abc"],
                }]})
        elif route == "/api/mail/get":
            self._reply(200, {"ok": True, "message": {
                "id": "m1", "from": "security@example.com",
                "to": "you@gmail.com", "cc": "", "subject": "Verify",
                "date": "", "body_text": "Your code is 483920.",
                "attachments": [], "truncated": False,
                "otp": "483920", "urls": [],
            }})
        elif route == "/api/accounts":
            self._reply(200, {"ok": True, "accounts": [{
                "id": "today-1", "email": "owner@example.com",
                "gmail_accounts": ["you@gmail.com"], "connections": [],
                "limits": {"max_google_accounts": 5,
                           "current_google_accounts": 1},
                "last_checked": None, "session_expired": False,
                "session_expired_at": None,
            }], "gmail_accounts": ["you@gmail.com"]})
        elif route == "/api/session":
            if self.headers.get("X-API-Key") != "secret":
                self._reply(401, {"ok": False, "error": "auth_error",
                                  "detail": "a valid X-API-Key header is required"})
            else:
                self._reply(200, {"ok": True, "connected": True,
                                  "email": "owner@example.com",
                                  "accounts": 1, "tunnel": None})
        elif route == "/api/audit":
            self._reply(200, {"ok": True, "audit": []})
        else:
            self._reply(200, {"ok": True})

    do_GET = _handle
    do_POST = _handle
    do_DELETE = _handle


class ClientTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.server = ThreadingHTTPServer(("127.0.0.1", 0), MockHandler)
        cls.thread = threading.Thread(target=cls.server.serve_forever, daemon=True)
        cls.thread.start()
        cls.base = "http://127.0.0.1:{}".format(cls.server.server_address[1])

    @classmethod
    def tearDownClass(cls):
        cls.server.shutdown()

    def setUp(self):
        SEEN.clear()
        self.mail = TodayAIMail(self.base, api_key="secret", timeout=5)

    def test_health_sends_no_key_and_session_sends_key(self):
        self.assertTrue(self.mail.health()["connected"])
        self.assertIsNone(SEEN[-1]["api_key"])
        self.assertEqual(self.mail.session()["accounts"], 1)
        self.assertEqual(SEEN[-1]["api_key"], "secret")

    def test_inbox_body_and_otp_urls_parsing(self):
        reply = self.mail.inbox(
            from_="security@example.com", to="you@gmail.com",
            subject="verify", unread=True, limit=10, fresh=True,
        )
        self.assertEqual(SEEN[-1]["body"], {
            "from": "security@example.com", "to": "you@gmail.com",
            "subject": "verify", "unread": True, "limit": 10, "fresh": True,
        })
        message = reply["messages"][0]
        self.assertEqual(message["otp"], "A7K9Q2")
        self.assertEqual(message["urls"], ["https://example.com/verify?token=abc"])
        self.assertEqual(
            self.mail.latest_otp(from_="security@example.com", to="you@gmail.com"),
            "A7K9Q2",
        )

    def test_get_email_and_accounts(self):
        full = self.mail.get_email(id="m1")
        self.assertEqual(full["message"]["otp"], "483920")
        self.assertEqual(SEEN[-1]["body"], {"id": "m1"})
        accounts = self.mail.accounts()
        self.assertEqual(accounts["gmail_accounts"], ["you@gmail.com"])
        self.assertFalse(accounts["accounts"][0]["session_expired"])

    def test_typed_errors(self):
        with self.assertRaises(SessionExpiredError) as caught:
            self.mail.inbox(from_="security@example.com", to="expired@gmail.com")
        self.assertEqual(caught.exception.status, 401)
        self.assertEqual(caught.exception.error, "session_expired")
        with self.assertRaises(RateLimitedError):
            self.mail.inbox(from_="spam@example.com", to="you@gmail.com")
        wrong = TodayAIMail(self.base, api_key="wrong", timeout=5)
        with self.assertRaises(AuthError):
            wrong.session()

    def test_audit_limit_query(self):
        self.mail.audit(limit=20)
        self.assertEqual(SEEN[-1]["path"], "/api/audit?limit=20")
        self.assertEqual(SEEN[-1]["api_key"], "secret")


if __name__ == "__main__":
    unittest.main()
