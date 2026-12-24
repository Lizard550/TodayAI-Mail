# Features and roadmap

This file tracks what the mail panel does today and what comes next. A feature
only counts as done when a build or a live check backs it.

## Status

| Area | Feature | State |
| --- | --- | --- |
| Mail | `POST /api/mail/list`, all connected Gmail accounts, no limit | done |
| Mail | `POST /api/mail/inbox`, from and to required, limit clamped to 25 | done |
| Mail | `POST /api/mail/get`, full body of one email | done |
| Mail | metadata only inbox, newest first | done |
| Mail | list cache and detail cache with per route seconds | done |
| Mail | one dedicated prompt per resource type, JSON only reply | done |
| Mail | live check order in every prompt, no answer from memory | done |
| Mail | anchor based reply picking, no ownership requirement | done |
| Mail | completeness gate, isFinal or completed state plus 2s quiet window | done |
| Mail | one prompt per request, no retry prompt | done |
| Models | live list from the account catalog, disabled skipped | done |
| Models | selection switch with read back verify | done |
| Models | plan refusal carries the model name in the message | done |
| Session | email code login from the panel and the cli | done |
| Session | session saved with owner only permission | done |
| Session | logout removes the saved session | done |
| Ops | panel embedded in the binary, 7 language i18n | done |
| Ops | request log view, memory cap 500, jsonl on disk | done |
| Ops | every api call printed to the console with a color | done |
| Ops | `Cache-Control: no-store` on every asset | done |
| Ops | `GET /healthz` | done |
| Ops | cloudflared tunnel with auto download per os and arch | done |
| Ops | `run.sh` and `run.bat` with the same subcommands | done |
| Ops | release workflow, 6 targets, full bundle | done |
| Ops | Dockerfile and compose | done |
| Mail | date range filter on inbox | next |
| Mail | unread filter on inbox | next |
| Mail | full body request by id without a subject | next |
| Ops | config edited from the panel | next |
| Ops | multi Today account pool | next |

## Next in line

1. date and unread filters on the inbox route, both already carried in the query
2. config edits from the panel with a restart notice
3. a second Today account, round robin like the reference bridge
4. log export for a date range

## Not planned

- batch account signup or resale helpers
- decrypting or re packing the Today app
- sending mail from the panel, the connector reads only
