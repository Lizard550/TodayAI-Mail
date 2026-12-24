# API reference

Everything the panel answers, on one port. The web panel itself is served on the
same port, so one process holds the UI, the api and the request log.

Base url in the examples: `http://127.0.0.1:8787`

## OpenAPI

The machine readable spec lives in `openapi.yaml` at the repo root and is
served by the running server, so AI agents and other tools can import it
directly:

- `GET /openapi.yaml` the OpenAPI 3.0 document
- `GET /docs` interactive Swagger UI page rendering that spec

Both are public like `/healthz`: they only describe the endpoints and carry
no account data or secrets, and the spec is already public in this repo.
Every `/api/*` route still requires the `X-API-Key` header. On the docs
page, use the Authorize button to enter the key; it is sent only to this
server and is not stored in the browser.

## Authentication

Set `server.api_key` in config.json to a password only you know. Every
`/api/*` route then requires that password in an `X-API-Key` header, and a
missing or wrong header answers `401` with the error shape below. The web
panel asks for the key once and keeps it in the browser local storage.

```bash
curl http://127.0.0.1:8787/api/session -H 'X-API-Key: your-password'
```

An optional second password, `server.readonly_api_key`, can be sent in the
same header instead. It only reaches the read routes: `GET /api/session`,
`POST /api/mail/list`, `POST /api/mail/direct/accounts`,
`POST /api/mail/inbox`, `POST /api/mail/get`,
`GET /api/models` and `GET /api/settings`. Every other route answers `403`
with error `forbidden`, so the readonly key is the one to hand to a bot
that only reads mail. It only takes effect when `api_key` is also set, and
the web panel always uses the full key.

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
| 403 | the readonly api key was used on a route it cannot reach |
| 429 | a per minute limit was exceeded: login code or verify attempts for one email (5 code sends, 10 verify tries), or mail requests beyond `server.mail_rate_limit_per_minute` for one key identity (full and readonly counted separately, default 60, zero disables the mail limit) |
| 502 | the Today upstream failed, refused or timed out |

## Health

### GET /healthz

```json
{ "ok": true, "connected": true, "auth_required": true, "version": "0.1.0" }
```

## Session

### GET /api/session

Answers `{ "ok": true, "connected": true, "email": "name@gmail.com", "tunnel": null }`.
`tunnel` is `null` or:

```json
{ "pid": 4821, "port": 8787, "url": "https://words-and-words.trycloudflare.com" }
```

### POST /api/login/otp

```json
{ "email": "name@gmail.com" }
```

Answers `{ "ok": true }`. Today sends the code by email. Limited to 5 code
sends per email per minute, then `429`.

### POST /api/login/verify

```json
{ "email": "name@gmail.com", "code": "123456" }
```

Answers `{ "ok": true, "email": "name@gmail.com" }`. The session is written
to `database/login-state.json` with owner only permission, encrypted at
rest under a key derived from `server.api_key` (or a generated local key
file when no api key is set), and survives a restart. Limited to 10 verify attempts per email per minute, then `429`.

### POST /api/logout

Answers `{ "ok": true }`. The saved session is deleted.

## Mail

### POST /api/mail/list

An empty object body `{}` lists every Gmail account connected to the Today
account through the direct connector api, with no chat prompt and no reply
cache, in the same shape as the direct accounts route below including
`limits` and `connections`. Giving `from` or `to` lists messages instead,
like the inbox route.

Message replies are cached for `mail.list_cache_seconds`. Send
`"fresh": true` in the body to bypass that cache, ask Today again, and
refresh the cache. Use fresh when polling for a one time code, where a
cached reply can be stale. The same fresh field works on the inbox and get
routes. Mail routes are rate limited per key identity, see the 429 row
above.

### POST /api/mail/direct/accounts

Lists the Gmail accounts connected to the Today account through the Today
connector api directly, with no chat prompt and no reply cache. The
readonly key may use this route. An empty object body is enough:

```json
{
  "ok": true,
  "gmail_accounts": ["you@gmail.com", "other@gmail.com"],
  "limits": { "max_google_accounts": 5, "current_google_accounts": 2 },
  "connections": [
    {
      "email": "you@gmail.com",
      "connectionId": "the id to disconnect with",
      "provider": "google",
      "status": "connected",
      "connectedAt": "2026-12-24T10:00:00Z"
    }
  ]
}
```

Today allows at most 5 Gmail accounts per Today account; `limits` reports
the cap and how many slots are used. This is the same reply an empty body
`POST /api/mail/list` returns.

### POST /api/mail/direct/connect

Full key only; the readonly key gets `403`. Starts the connector OAuth
flow for connecting another Gmail account. Empty object body, answers:

```json
{ "ok": true, "authorization_url": "https://...", "state": "...", "expires_in_seconds": 1800 }
```

Open `authorization_url` in a browser to approve the connection, then poll
the status route with `state`.

### POST /api/mail/direct/connect/status

Full key only. Body `{ "state": "..." }` from the connect reply. Answers:

```json
{ "ok": true, "status": "pending", "done": false, "email": "", "error_code": "", "error_message": "" }
```

`done` turns true once the status leaves the pending states; `email`
carries the connected account label once known.

### POST /api/mail/direct/disconnect

Full key only. Body `{ "connectionId": "..." }`, copied from a direct
accounts reply. Removes that Gmail connection and answers
`{ "ok": true }`.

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
      "snippet": "Use A7K9-2QX4 to continue",
      "unread": false,
      "otp": "A7K9-2QX4",
      "urls": []
    }
  ]
}
```

Metadata only, newest first. Optional `subject`, `since`, and `unread`
filters narrow the list. Every message also carries `otp` and `urls`
extracted by Today AI and validated locally: `otp` is the verification,
login, or one time code exactly as written in the subject or snippet (4 to
12 alphanumeric characters, hyphens allowed), or `null` when there is none;
`urls` lists the URLs found in the snippet in order of appearance, or an
empty array. If there are fewer emails than the limit, all of them are
returned. When nothing matches the reply is
`{ "ok": true, "messages": [] }`. The same `otp` and `urls` fields are
returned by `POST /api/mail/list` when it lists messages. The `date`
field is normalized to ISO 8601 when the source date parses with
confidence (timezone aware input keeps its offset, a naive date and time
becomes ISO local time with no offset); anything unrecognized is
returned exactly as written, so date is not guaranteed to be ISO.

### POST /api/mail/get

```json
{ "from": "name@gmail.com", "subject": "verify your account" }
```

Answers `{ "ok": true, "message": { ... } }` with the full body of one email:

```json
{
  "ok": true,
  "message": {
    "id": "",
    "from": "name@gmail.com",
    "to": "you@gmail.com",
    "cc": "",
    "subject": "Verify your account",
    "date": "",
    "body_text": "Your code is 483920. Open https://example.com/verify?token=abc",
    "attachments": [],
    "truncated": false,
    "otp": "483920",
    "urls": ["https://example.com/verify?token=abc"]
  }
}
```

`otp` is extracted from the subject or body and is `null` when the email has
no verification, login, or one time code. `urls` lists every URL in the body
in order of appearance and is an empty array when there is none. Both fields
are validated locally against the returned text, so a code or URL invented by
the model is dropped instead of returned.
`id` is optional and only exists for automation: copy it from an inbox reply.
Locating an email needs at least one of `id`, `from` or `subject`. The full
email is cached for `mail.detail_cache_seconds`; send `"fresh": true` to
bypass that cache when the email carries a one time code.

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

Newest first. The memory view keeps the last 500 calls and every call is also
appended to `database/requests.jsonl`.

### DELETE /api/logs

Clears the in memory view. Answers `{ "ok": true }`.

## Audit

### GET /api/audit?limit=200

Every `/api/*` call is recorded in `database/audit.jsonl`, one JSON object
per line, rotating to `audit.jsonl.1` at 1 MiB. Entries carry time, client
ip, the first `X-Forwarded-For` value when a proxy sent one, method, path,
which key identity was used (`full`, `readonly` or `rejected`, never the
key value) and the response status. Bodies, email content and login codes
are never recorded. Full key only; the readonly key gets `403`.

```json
{
  "ok": true,
  "audit": [
    {
      "time": "2026-12-24T15:40:00+07:00",
      "ip": "127.0.0.1",
      "forwarded_for": null,
      "method": "GET",
      "path": "/api/session",
      "key": "readonly",
      "status": 200
    }
  ]
}
```

Newest first, `limit` clamped between 1 and 500.

## Settings

### GET /api/settings

The live config.json plus the crate version and connection state.
`server.api_key` and `server.readonly_api_key` are always redacted to
empty strings; `api_key_set` and `readonly_api_key_set` say whether each
key is configured:

```json
{ "ok": true, "version": "1.0.0", "connected": true, "email": "name@gmail.com", "api_key_set": true, "readonly_api_key_set": false, "config": { "settings": {}, "server": {}, "today": {}, "mail": {} }, "tunnel": null }
```

## How a mail request runs

Listing the connected Gmail accounts does not use a prompt at all: the
direct accounts route, and an empty body mail list call, read them from the
Today connector api in about a second, with the account limits and
connection ids included. Connecting or disconnecting a Gmail account also
runs through that connector api, from the panel or the direct routes.

Reading messages still sends exactly one fixed prompt to the connected
Today account. The prompt orders a live check, never an answer from
memory, and demands one JSON shape: an inbox listing for `messages`, one
full email for `message`. The panel polls the Today conversation and
accepts the reply as soon as the message reports itself complete and the
text stops changing between polls, then validates the JSON before it
returns, which keeps a chat read to a few seconds. One prompt per
request; a get reply that cannot be parsed is asked once more with a
repair prompt.
