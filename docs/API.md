# API reference

Everything the panel answers, on one port. The web panel itself is served on the
same port, so one process holds the UI, the api and the request log.

Base url in the examples: `http://127.0.0.1:8787`

## Command line equivalents

Every panel feature also runs from the terminal through the same core
functions, for example `./run.sh accounts`, `./run.sh inbox --to
you@gmail.com --limit 10`, `./run.sh connect today-1`, `./run.sh backup`
and `./run.sh audit`. Read commands accept `--json`. See the run modes
table in the README for the full list.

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
`GET /api/accounts`, `POST /api/mail/list`, `POST /api/mail/direct/accounts`,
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

Answers `{ "ok": true, "connected": true, "email": "name@gmail.com", "accounts": 2, "tunnel": null }`, where email is the first Today account and accounts counts them all.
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

Answers `{ "ok": true, "email": "name@gmail.com", "account_id": "today-1", "accounts": 1 }`.
The session is written encrypted at rest to `database/sessions/today-1.json`
under a key derived from `server.api_key` (or a generated local key file
when no api key is set), and survives a restart. A new email adds another
Today account, a known email refreshes its entry, and the account Gmail
list is read once from the connector api into `database/accounts.json`.
Limited to 10 verify attempts per email per minute, then `429`.

### POST /api/logout

Answers `{ "ok": true }`. Every saved Today account and session is deleted.
Use the accounts remove route below to drop just one.

### GET /api/accounts

Every Today account with its Gmail grouped, answered from the cached map
in `database/accounts.json` with no connector call, so the panel can open
and switch tabs for free. The readonly key may use this route.

```json
{
  "ok": true,
  "accounts": [
    {
      "id": "today-1",
      "email": "name@gmail.com",
      "gmail_accounts": ["you@gmail.com"],
      "connections": [
        { "email": "you@gmail.com", "connectionId": "...", "provider": "google", "status": "connected", "connectedAt": "2026-12-24T10:00:00Z" }
      ],
      "limits": { "max_google_accounts": 5, "current_google_accounts": 1 },
      "last_checked": "2026-12-25T07:00:00+08:00",
      "session_expired": false,
      "session_expired_at": null
    }
  ],
  "gmail_accounts": ["you@gmail.com"]
}
```

`last_checked` is null when an entry has never been read from Today, for
example right after the old single session migrated into the map.
`session_expired` turns true passively when Today itself rejects that
account session during a mail, refresh, connect or disconnect call, with
`session_expired_at` holding when it failed. There is no polling, and
network failures or rate limits never set it. While it is true, mail
requests for that account Gmail answer `401` with error
`session_expired` and a detail naming the account, instead of a raw
upstream error. A fresh login for that email, or a successful connector
check, clears it again.

### POST /api/accounts/refresh

Full key only. Body `{ "account_id": "today-1" }`. Re-reads that one
account from the connector api and writes it back into the map. This is
the manual refresh button; nothing refreshes on a timer or when the
panel opens.

### POST /api/accounts/remove

Full key only. Body `{ "account_id": "today-1" }`. Deletes that map entry
and its encrypted session file. Other accounts are untouched.

### POST /api/backup

Full key only; the readonly key gets `403`. Body
`{ "password": "a long backup password" }`, at least 8 characters. Seals
the account map and every saved Today session into one versioned backup
envelope under that password alone, derived with PBKDF2 HMAC SHA256 at
600000 iterations and encrypted with ChaCha20 Poly1305. The password is
never stored or logged, and no api key, readonly key or config secret is
inside. Save the `backup` field as a JSON file:

```json
{ "ok": true, "filename": "todayai-mail-backup.json", "created_at": "2026-12-25T09:00:00+08:00", "accounts": 2, "backup": { "format": "todayai-mail-backup", "v": 1, "kdf": "pbkdf2-hmac-sha256", "iterations": 600000, "salt": "...", "nonce": "...", "alg": "chacha20poly1305", "ciphertext": "..." } }
```

Session files on disk are encrypted under this machine api key, so this
backup is the way to move accounts to another machine. If the backup
password is forgotten, the backup cannot be opened.

### POST /api/restore

Full key only; the readonly key gets `403`. Body
`{ "password": "...", "backup": { ... } }`, where `backup` is the
envelope object from the backup file, or the raw file text. The envelope
is opened and validated first, so a wrong password or damaged file is
refused with `400` and changes nothing. On success the current account
map and sessions are replaced, sessions written back encrypted under this
machine api key, and the answer is
`{ "ok": true, "accounts": 2, "gmail_accounts": ["you@gmail.com"] }`.

## Mail

### POST /api/mail/list

An empty object body `{}` lists every Gmail account across every Today
account from the cached account map, with no chat prompt and no connector
call, in the same shape as the direct accounts route below including
`limits`, `connections` and the grouped `accounts`. Giving `from` or `to` lists messages instead,
like the inbox route.

Message replies are cached for `mail.list_cache_seconds`. Send
`"fresh": true` in the body to bypass that cache, ask Today again, and
refresh the cache. Use fresh when polling for a one time code, where a
cached reply can be stale. The same fresh field works on the inbox and get
routes. Mail routes are rate limited per key identity, see the 429 row
above.

### POST /api/mail/direct/accounts

Lists the Gmail accounts from the cached account map, with no chat
prompt and no connector call. The readonly key may use this route. An
empty object body lists every account; `{ "account_id": "today-1" }`
limits it to one, and `{ "account_id": "today-1", "refresh": true }`
with the full key re-reads that one account from Today first. The
readonly key can never trigger a refresh:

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

Today allows at most 5 Gmail accounts per Today account; `limits` sums
the cap and used slots across the selected accounts, each connection
carries `today_account_id` and `today_email`, `accounts` groups the Gmail
per Today account, and `cached` says whether the answer came straight
from the map. This is the same reply an empty body `POST /api/mail/list`
returns.

### POST /api/mail/direct/connect

Full key only; the readonly key gets `403`. Starts the connector OAuth
flow for connecting another Gmail account into the Today account named
by `account_id`, the panel sends the id of the card whose connect button
was pressed, a full card disables its button. Without `account_id` the
first account is used. Answers:

```json
{ "ok": true, "account_id": "today-1", "authorization_url": "https://...", "state": "...", "expires_in_seconds": 1800 }
```

Open `authorization_url` in a browser to approve the connection, then poll
the status route with `state`.

### POST /api/mail/direct/connect/status

Full key only. Body `{ "state": "..." }` from the connect reply. Answers:

```json
{ "ok": true, "status": "pending", "done": false, "email": "", "error_code": "", "error_message": "" }
```

`done` turns true once the status leaves the pending states; `email`
carries the connected account label once known. A clean finish refreshes
only the owning account entry in the map.

### POST /api/mail/direct/disconnect

Full key only. Body `{ "connectionId": "..." }`, copied from a direct
accounts reply. The owning Today account is found in the map, the
connection is removed, the map is updated locally with no extra
connector call, and the answer is `{ "ok": true, "account_id": "today-1" }`.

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

Listing the connected Gmail accounts uses neither a prompt nor the
connector api: the accounts route, the direct accounts route and an
empty body mail list call all answer from `database/accounts.json`, the
persistent map of Today accounts, their Gmail, slot limits and last
checked times. The connector api is read only when a Today account
finishes logging in, when a Gmail connect through the panel finishes
(only that account), or when an operator refreshes one account by hand.
Disconnecting updates the map locally. There is no polling and no check
when the panel opens or switches tabs, so twenty Today accounts cost no
more connector calls than one.

Reading messages still sends exactly one fixed prompt, routed through
the map to the Today account that owns the recipient Gmail. Requests to
the same account queue behind one gate instead of bursting, different
accounts run side by side, and only a few sessions stay loaded in memory
while the rest sleep in their encrypted files. A recipient Gmail missing
from the map triggers a slow one by one connector check with a pause
between accounts, stopping as soon as it is found. The prompt orders a live check, never an answer from
memory, and demands one JSON shape: an inbox listing for `messages`, one
full email for `message`. The panel polls the Today conversation and
accepts the reply as soon as the message reports itself complete and the
text stops changing between polls, then validates the JSON before it
returns, which keeps a chat read to a few seconds. One prompt per
request; a get reply that cannot be parsed is asked once more with a
repair prompt.
