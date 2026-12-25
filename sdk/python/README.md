# todayaimail for Python

Read your Gmail inbox and grab verification codes from Python, through a TodayAI Mail server you run yourself.

The Rust server stays the backend. It signs in to Today AI, holds the encrypted sessions, knows which Gmail belongs to which Today account, and reads mail through the owning account. This package is the small client your own bot imports. It speaks the server API, attaches your api key, and hands back plain dictionaries exactly as the server sends them. No extra dependency is installed with it, the standard library does all the work.

## Install

```bash
pip install todayaimail
```

You also need the server running. Grab it from the [TodayAI Mail repository](https://github.com/Yuurisan-N1/TodayAI-Mail), log in with your Today AI account, connect your Gmail in the panel, and set a password in `server.api_key` inside its config. The panel shows a live demo link in that repository too, so you can click around before installing anything.

## Read a verification code

```python
from todayaimail import TodayAIMail

mail = TodayAIMail("http://127.0.0.1:8787", api_key="your password")

code = mail.latest_otp(
    from_="security@example.com",
    to="you@gmail.com",
)
print(code)
```

That is the whole flow. `latest_otp` asks for a fresh inbox read, so a cached reply cannot hide a code that just arrived, and returns the newest code or `None` when the mail carries none. Codes may be digits or a mix of letters and digits, the server extracts them and checks them against the mail text before answering, so a code the model invents never reaches you.

## Browse the inbox

```python
reply = mail.inbox(
    from_="security@example.com",
    to="you@gmail.com",
    subject="verify",
    unread=True,
    limit=10,
    fresh=True,
)

for message in reply["messages"]:
    print(message["subject"], message["otp"], message["urls"])
```

Every message carries `otp` and `urls` beside the usual subject, date, snippet and unread flag. Read one mail in full by the id from a listing, or by sender and subject:

```python
full = mail.get_email(from_="security@example.com", subject="verify your account")
print(full["message"]["body_text"])
print(full["message"]["otp"], full["message"]["urls"])
```

## Accounts

```python
print(mail.health())
print(mail.accounts())
print(mail.gmail_accounts()["gmail_accounts"])
```

Accounts come from the server map, so listing them costs no call to Today. One Today account holds up to five Gmail accounts, and the server routes each read to the account that owns the recipient. Refresh one account by hand, connect another Gmail into a chosen account, or disconnect one by its connection id:

```python
mail.refresh_account("today-1")

started = mail.connect_gmail("today-1")
print(started["authorization_url"])
print(mail.connect_status(started["state"]))

mail.disconnect_gmail("the connectionId from gmail_accounts")
mail.remove_account("today-2")
```

Open the authorization url in a browser to approve the Gmail, then poll the status until `done` turns true. A full account is refused with a clear error before anything starts.

## Backup, audit and model

```python
saved = mail.backup("a long backup password")
with open(saved["filename"], "w") as handle:
    import json
    json.dump(saved["backup"], handle)

print(mail.audit(limit=20))
print(mail.models())
mail.set_model("qwen3.8-flash")
```

Restore takes the same password and the envelope object from that file, or the raw file text. A wrong password changes nothing on the server.

```python
import json

with open("todayai-mail-backup.json") as handle:
    envelope = json.load(handle)
mail.restore("a long backup password", envelope)
```

## Errors you can act on

Every failure raises a typed error carrying the server status, its error label and its detail sentence:

```python
from todayaimail import RateLimitedError, SessionExpiredError

try:
    code = mail.latest_otp(from_="security@example.com", to="you@gmail.com")
except SessionExpiredError as error:
    print("log that Today account in again:", error.detail)
except RateLimitedError:
    print("slow down, the per minute mail limit was hit")
```

`AuthError` means the api key header was missing or wrong. `ForbiddenError` means a readonly key reached a route it cannot use, which is exactly the key to hand a bot that only reads mail. `SessionExpiredError` names the Today account whose session Today rejected, and logging that account in again clears it. The timeout is yours to set, in the constructor or on any single call:

```python
mail = TodayAIMail("http://127.0.0.1:8787", api_key="your password", timeout=180)
```

## What this package is not

It holds no Today session, reads no Gmail by itself, and stores nothing. Stop the Rust server and this client has nothing to talk to. That split is deliberate: the backend with your sessions stays on your machine, and this thin client is safe to import anywhere your bot runs.

The full route reference lives in the repository docs, and the running server serves the same spec at its docs page. This package is published under the same license as the server.
