# Security

The panel holds a live Today session cookie, so this file states what it
protects, what it does not, and how to deploy it without leaking the account.

## Threat model

The panel assumes:

- the operator is trusted and runs it on a host only they control
- the network between the panel and the Today upstream is not trusted, so it is TLS
- the local disk is trusted once the file permissions are right

The panel does not assume:

- that the upstream never changes its shapes
- that a tunnel link can be published anywhere without leaking the account

## Secrets in play

| secret | where it lives | who can read it |
| --- | --- | --- |
| Today session cookie | `database/login-state.json` | the panel process, the operator |
| bearer token | memory only, per session | the panel process |
| proxy url | `proxy.txt` | the panel process, the operator |

`login-state.json` is written with owner only permission on unix. Treat it like
a password file.

```bash
chmod 600 database/login-state.json proxy.txt config.json
chmod 700 .
```

`.gitignore` already excludes `database/`, `proxy.txt`, `bin/` and `*.log`.

## What the panel does

- the session cookie is never written to the log, only the account email appears
- the request log stores method, path, status and timing, not the body and not the prompt
- `requests.jsonl` is created by the process itself, with the process umask
- the default bind is `127.0.0.1`; with an empty `server.api_key` the server refuses a non loopback bind and the tunnel refuses to start, and with an api key set every `/api/*` route requires the `X-API-Key` header
- transport to the upstream is TLS, no openssl dependency
- the container runs a single static binary with no shell tooling in the layer

## What the panel does not do

- the api key is a single shared password in config.json, sent as the `X-API-Key` header; there is no per user account or key rotation
- no encryption at rest for `login-state.json`
- no audit trail, the log records api calls only
- no csrf token; with an api key set the custom `X-API-Key` header cannot be attached by a cross origin form, and with an empty key the server is loopback only
- rate limiting covers the login routes only (5 code sends and 10 verify tries per email per minute), not the mail routes

## Deploying it

Pick one:

```bash
# local only, reachable from this host
./run.sh run
```

A tunnel publishes the whole panel to a public trycloudflare link. Anyone with
the link can read the connected Gmail. Open the link only for yourself and stop
the tunnel when it is not needed:

```bash
./run.sh tunnel    # prints the link
./run.sh stop tunnel
```

Docker: keep the published port on loopback and the data folder at `600`.

```yaml
ports:
  - "127.0.0.1:8787:8787"
```

## Reporting

If the session leaks, rotate in this order:

1. sign out the account in the Today app, which kills the session cookie
2. run `./run.sh stop`, delete `database/login-state.json`
3. log in again with a fresh code
4. clear `database/requests.jsonl` if it holds anything private
