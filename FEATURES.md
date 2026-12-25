# Features and roadmap

This file tracks what the mail panel does today and what comes next. A feature
only counts as done when a build or a live check backs it.

## Status

| Area | Feature | State |
| --- | --- | --- |
| Mail | `POST /api/mail/list`, all connected Gmail accounts across every Today account from the cached map, no chat prompt, no connector call | done |
| Mail | `POST /api/mail/direct/accounts`, accounts plus limits and connection ids from the cached map, explicit full key refresh only; at most 5 Gmail accounts per Today account | done |
| Mail | `POST /api/mail/direct/connect` and `/connect/status`, add a Gmail account into the Today account named by account_id through connector OAuth, full key only, map refreshed for that account only | done |
| Mail | `POST /api/mail/direct/disconnect`, remove one Gmail account by connectionId, full key only | done |
| Mail | `POST /api/mail/inbox`, from and to required, limit clamped to 25 | done |
| Mail | `POST /api/mail/get`, full body of one email | done |
| Mail | metadata only inbox, newest first | done |
| Mail | subject, since and unread filters on inbox and message list | done |
| Mail | extracted `otp` and `urls` on list, inbox and get, validated locally against the returned text | done |
| Mail | date normalized to ISO 8601 when the source parses with confidence, original string otherwise | done |
| Mail | list cache and detail cache with per route seconds, `fresh: true` bypasses the cache | done |
| Mail | one dedicated prompt per resource type, JSON only reply | done |
| Mail | live check order in every prompt, no answer from memory | done |
| Mail | anchor based reply picking, no ownership requirement | done |
| Mail | completeness gate, reply accepted once complete and unchanged between polls | done |
| Mail | one prompt per request, one repair prompt when a get reply cannot be parsed | done |
| Models | live list from the account catalog, disabled skipped | done |
| Models | selection switch with read back verify | done |
| Models | plan refusal carries the model name in the message | done |
| Session | email code login from the panel and the cli | done |
| Session | session encrypted at rest under a key derived from `server.api_key`, plaintext files migrated automatically | done |
| Session | logout removes every saved Today account | done |
| Session | multi Today accounts, persistent map `database/accounts.json`, panel and routing read the map, connector read only on login, connect finish or manual refresh of one account | done |
| Session | per account encrypted session files, few loaded in memory, legacy single session migrates as first account | done |
| Session | `GET /api/accounts`, `POST /api/accounts/refresh`, `POST /api/accounts/remove`, readonly may only list | done |
| Mail | recipient Gmail routed through the map, per account request gate, unknown Gmail discovery checks accounts one by one with a pause | done |
| Security | `server.api_key` required in the `X-API-Key` header on every `/api/*` route; non loopback bind and tunnel refuse without it | done |
| Security | `server.readonly_api_key` reaches only the read routes, `403` elsewhere | done |
| Security | login rate limit, 5 code sends and 10 verify tries per email per minute | done |
| Security | mail rate limit per key identity, `server.mail_rate_limit_per_minute`, default 60 | done |
| Security | audit log `database/audit.jsonl` with rotation, read back through `GET /api/audit`, full key only | done |
| Ops | panel embedded in the binary, 7 language i18n | done |
| Ops | OpenAPI 3.0 spec at `GET /openapi.yaml`, Swagger UI at `GET /docs` | done |
| Ops | request log view, memory cap 500, jsonl on disk | done |
| Ops | every api call printed to the console with a color | done |
| Ops | `Cache-Control: no-store` on every asset | done |
| Ops | `GET /healthz` | done |
| Ops | cloudflared tunnel with auto download per os and arch | done |
| Ops | `run.sh` and `run.bat` with the same subcommands | done |
| Ops | release workflow, 6 targets, full bundle | done |
| Ops | Dockerfile and compose | done |
| Session | passive expired session detection per account, no polling, panel card label and log in again, clear 401 session_expired for its Gmail until fresh login | done |
| Security | encrypted backup and restore of map plus sessions under a backup password, PBKDF2 HMAC SHA256 600000 iterations, ChaCha20 Poly1305, full key only, wrong password changes nothing | done |
| Ops | full cli at panel parity: accounts, list, refresh, remove, inbox, get, connect, disconnect, backup, restore, audit, model, probe per account, json output, passwords prompted without echo | done |
| Ops | config edited from the panel | next |

## Next in line

1. config edits from the panel with a restart notice
2. log export for a date range

## Not planned

- batch account signup or resale helpers
- decrypting or re packing the Today app
- sending mail from the panel, the connector reads only
