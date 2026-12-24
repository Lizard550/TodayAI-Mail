# API reference

Everything the panel answers, on one port. The web panel itself is served on the
same port, so one process holds the UI, the api and the request log.

Base url in the examples: `http://127.0.0.1:8787`

## Authentication

Set `server.api_key` in config.json to a password only you know. Every
`/api/*` route then requires that password in an `X-API-Key` header, and a
missing or wrong header answers `401` with the error shape below. The web
panel asks for the key once and keeps it in the browser local storage.

```bash
curl http://127.0.0.1:8787/api/session -H 'X-API-Key: your-password'
```

With an empty `api_key` the server only binds a loopback host
(`127.0.0.1` or `localhost`) and refuses to start on any other
`server.host`, and the Cloudflare tunnel refuses to start at all. That is
deliberate: a tunnel link is public, so without an api key anyone holding
the link could read the connected Gmail. `/healthz` stays public but never
returns the connected email.

## Errors

Every route answers with:

```json
{ "ok": false, "error": "today_error", "detail": "the reason in one sentence" }
```

| status | when |
| --- | --- |
| 400 | the body is not parseable or misses a required field |
| 401 | the `X-API-Key` header is missing or wrong |
| 429 | login code or verify attempts for one email exceeded the per minute limit (5 code sends, 10 verify tries) |
| 502 | the Today upstream failed, refused or timed out |

## Health

### GET /healthz

```json
{ "ok": true, "connected": true, "auth_required": true, "version": "0.1.0" }
```

## Session

### GET /api/session

Same shape as `/healthz`. `tunnel` is `null` or:

```json
{ "pid": 4821, "port": 8787, "url": "https://words-and-words.trycloudflare.com" }
```

### POST /api/login/otp

```json
{ "email": "name@gmail.com" }
```

Answers `{ "ok": true, "sent": true, "email": "name@gmail.com" }`. Today sends
the code by email.

### POST /api/login/verify

```json
{ "email": "name@gmail.com", "otp": "123456" }
```

Answers `{ "ok": true, "saved": true, "email": "name@gmail.com" }`. The session
is written to `database/login-state.json` with owner only permission and
survives a restart.

### POST /api/logout

Answers `{ "ok": true, "removed": true }`. The saved session is deleted.

## Mail

### POST /api/mail/list

Empty body, or `{}`: list every Gmail account connected to the Today account.

```json
{ "ok": true, "gmail_accounts": ["you@gmail.com", "other@gmail.com"] }
```

There is no limit on this route. The reply is cached for
`mail.list_cache_seconds`.

### POST /api/mail/inbox

Both `from` and `to` are required: `from` is who sent it, `to` is whose Gmail
is being read. `limit` is optional and clamped to 25.

```json
{ "from": "name@gmail.com", "to": "you@gmail.com", "limit": 10 }
```

```json
{
  "ok": true,
  "messages": [
    {
      "id": "",
      "from": "name@gmail.com",
      "to": "you@gmail.com",
      "subject": "",
      "date": "",
      "snippet": "",
      "unread": false
    }
  ]
}
```

Metadata only, newest first. If there are fewer emails than the limit, all of
them are returned. When nothing matches the reply is
`{ "ok": true, "messages": [] }`.

### POST /api/mail/get

```json
{ "from": "name@gmail.com", "subject": "verify your account" }
```

Answers `{ "ok": true, "message": { ... } }` with the full body of one email.
`id` is optional and only exists for automation: copy it from an inbox reply.
Locating an email needs at least one of `id`, `from` or `subject`. The full
email is cached for `mail.detail_cache_seconds`.

## Models

### GET /api/models

The live model list of the connected account, read from
`/v1/model-services/catalog` (official and custom options, disabled entries
skipped) with `/v1/llm/models` as a fallback when the catalog is empty:

```json
{ "ok": true, "models": ["deepseek-v4.1-flash", "qwen3.8-flash"], "selected": "qwen3.8-flash" }
```

### POST /api/model

```json
{ "model": "qwen3.8-flash" }
```

Switches the Today account selection with
`PUT /v1/model-services/selection`, then reads the selection back to confirm.
A model the plan does not offer is refused:

```json
{ "ok": false, "error": "today_error", "detail": "the account cannot use model x because the plan does not offer it" }
```

## Logs

### GET /api/logs?limit=200

```json
{
  "ok": true,
  "logs": [
    {
      "time": "24-12-2026 12:49:11",
      "method": "POST",
      "path": "/api/mail/inbox",
      "status": 200,
      "ms": 4890,
      "note": "the inbox request listed 8 emails"
    }
  ]
}
```

Newest last. The memory view keeps the last 500 calls and every call is also
appended to `database/requests.jsonl`.

### DELETE /api/logs

Clears the in memory view. Answers `{ "ok": true, "cleared": true }`.

## Settings

### GET /api/settings

The live config.json plus the crate version:

```json
{ "ok": true, "version": "1.0.0", "config": { "settings": {}, "server": {}, "mail": {} } }
```

## How a mail request runs

Each mail request sends exactly one fixed prompt to the connected Today
account. The prompt orders a live check, never an answer from memory, and
demands one JSON shape per resource type: a list of accounts for
`gmail_accounts`, an inbox listing for `messages`. The panel polls the Today
conversation, accepts the reply only when the message reports itself complete
and the text has been quiet for two seconds, then validates the JSON before it
returns. One prompt per request, no retry prompt.
