//! Command line front door for the same features the web panel has.
//!
//! Every command here calls the same core functions the HTTP routes
//! call, through `AppState`, so mail routing, the cached account map,
//! session encryption, backup sealing and passive expired session
//! marking behave identically from the terminal and from the panel.
//! Reading the account map never calls Today, exactly like rendering
//! the panel. The connector api is touched only at the agreed
//! moments: a login finishing, a Gmail connect finishing, an explicit
//! refresh, or hunting a Gmail that is not in the map yet.

use std::io::{IsTerminal, Write};
use std::path::PathBuf;

use clap::{Parser, Subcommand};
use serde_json::{json, Value};

use crate::accounts::{Registry, TodayAccount};
use crate::backup::BackupEnvelope;
use crate::config::Config;
use crate::gmail::prompt::{GetQuery, ListQuery};
use crate::gmail::service::AppState;
use crate::net::cloudflared;
use crate::server;
use crate::support::error::{AppError, AppResult};
use crate::support::log::{lg, ly};
use crate::today::auth;
use crate::today::client::{Account, Client};
use crate::today::session::load_pending_email;

#[derive(Parser)]
#[command(name = "todaygmail", version, about = "Gmail reader over Today")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Start the local panel and API
    Run,
    /// Send a Today login code to an email address
    Login {
        #[arg(long)]
        email: Option<String>,
    },
    /// Verify the login code and save the Today session as an account
    LoginVerify {
        #[arg(long)]
        code: String,
    },
    /// List Today accounts, Gmail slots and session state from the map
    Accounts {
        #[arg(long)]
        json: bool,
    },
    /// List every connected Gmail account from the map
    List {
        #[arg(long)]
        json: bool,
    },
    /// Re-read one Today account from the connector api into the map
    Refresh {
        /// Today account id or email; omit to refresh every account
        account: Option<String>,
    },
    /// Remove one Today account and its saved session
    Remove {
        /// Today account id or email
        account: String,
        #[arg(long)]
        yes: bool,
    },
    /// Read an inbox, newest first, with otp and urls extracted
    Inbox {
        #[arg(long)]
        from: Option<String>,
        /// Recipient Gmail; defaults to the first Gmail in the map
        #[arg(long)]
        to: Option<String>,
        #[arg(long)]
        subject: Option<String>,
        /// Only mail received on or after this date, for example 2026-12-24
        #[arg(long)]
        since: Option<String>,
        #[arg(long, conflicts_with = "read")]
        unread: bool,
        #[arg(long)]
        read: bool,
        #[arg(long)]
        limit: Option<usize>,
        /// Bypass the reply cache and ask Today again
        #[arg(long)]
        fresh: bool,
        #[arg(long)]
        json: bool,
    },
    /// Read the full body of one email by id or locator fields
    Get {
        /// Message id from a previous inbox listing
        id: Option<String>,
        #[arg(long)]
        from: Option<String>,
        #[arg(long)]
        to: Option<String>,
        #[arg(long)]
        subject: Option<String>,
        #[arg(long)]
        date: Option<String>,
        #[arg(long)]
        fresh: bool,
        #[arg(long)]
        json: bool,
    },
    /// Connect a Gmail account into one Today account through OAuth
    Connect {
        /// Today account id or email the Gmail should land in
        account: String,
        /// Seconds to wait for the OAuth flow to finish
        #[arg(long, default_value_t = 600)]
        timeout: u64,
    },
    /// Disconnect one Gmail account by address or connection id
    Disconnect {
        /// Gmail address or connector connection id
        target: String,
        #[arg(long)]
        yes: bool,
    },
    /// Write an encrypted backup of the account map and every session
    Backup {
        /// Output file; defaults to todayai-mail-backup.json
        #[arg(long)]
        out: Option<PathBuf>,
        #[arg(long)]
        force: bool,
    },
    /// Restore an encrypted backup, replacing the current accounts
    Restore {
        /// Backup file written by the backup command or the panel
        file: PathBuf,
        #[arg(long)]
        yes: bool,
    },
    /// Show the newest audit log entries
    Audit {
        #[arg(long, default_value_t = 20)]
        limit: usize,
        #[arg(long)]
        json: bool,
    },
    /// Show the selected model and the available ones, or select one
    Model {
        /// Model name to select; omit to only show
        name: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Check saved Today sessions, one account or every account
    Probe {
        /// Today account id or email; omit to check every account
        account: Option<String>,
        /// Also send one test chat message per account
        #[arg(long)]
        chat: bool,
    },
    Tunnel {
        #[command(subcommand)]
        action: TunnelAction,
    },
}

#[derive(Subcommand)]
pub enum TunnelAction {
    Start {
        #[arg(long)]
        port: Option<u16>,
    },
    Stop,
    Status,
}

fn build_state() -> AppResult<AppState> {
    let cfg = Config::load()?;
    let client = Client::new(cfg.clone())?;
    Ok(AppState::build(cfg, client))
}

/// The account map alone, for read only commands. Migrates a legacy
/// single session the same way server start does, never calls Today.
fn load_registry() -> AppResult<Registry> {
    let cfg = Config::load()?;
    Ok(crate::accounts::migrate_legacy_session(&cfg.server.api_key))
}

/// Resolve an operator typed selector, an account id like today-2 or
/// the Today email, to the stable account id.
fn resolve_account(registry: &Registry, selector: &str) -> AppResult<String> {
    let wanted = selector.trim();
    if let Some(found) = registry.get(wanted) {
        return Ok(found.id.clone());
    }
    if let Some(found) = registry
        .accounts
        .iter()
        .find(|item| item.email.eq_ignore_ascii_case(wanted))
    {
        return Ok(found.id.clone());
    }
    Err(AppError::not_found(format!(
        "no Today account matches {}, run the accounts command to see the ids",
        wanted
    )))
}

fn confirm(question: &str, yes: bool) -> AppResult<bool> {
    if yes {
        return Ok(true);
    }
    if !std::io::stdin().is_terminal() {
        return Err(AppError::config(format!(
            "{} rerun with --yes to confirm without a terminal",
            question
        )));
    }
    print!("{} [y/N] ", question);
    let _ = std::io::stdout().flush();
    let mut line = String::new();
    std::io::stdin()
        .read_line(&mut line)
        .map_err(|err| AppError::io(err.to_string()))?;
    Ok(matches!(line.trim().to_lowercase().as_str(), "y" | "yes"))
}

/// Backup password from the environment for scripts, otherwise a
/// terminal prompt that never echoes. The value is never logged.
fn read_password(prompt: &str) -> AppResult<String> {
    if let Ok(value) = std::env::var("TODAYAI_BACKUP_PASSWORD") {
        if !value.is_empty() {
            return Ok(value);
        }
    }
    if !std::io::stdin().is_terminal() {
        return Err(AppError::config(String::from(
            "no terminal for the password prompt; set TODAYAI_BACKUP_PASSWORD instead",
        )));
    }
    rpassword::prompt_password(prompt)
        .map_err(|err| AppError::io(format!("the password could not be read: {}", err)))
}

fn print_json(value: &Value) {
    println!(
        "{}",
        serde_json::to_string_pretty(value).unwrap_or_else(|_| value.to_string())
    );
}

fn slots_text(account: &TodayAccount) -> String {
    let used = account
        .current_google_accounts
        .unwrap_or(account.gmail.len() as i64);
    match account.max_google_accounts {
        Some(max) => format!("{}/{} Gmail slots used", used, max),
        None => format!("{} Gmail connected, slot limit not checked yet", used),
    }
}

fn format_accounts(registry: &Registry) -> String {
    if registry.accounts.is_empty() {
        return String::from(
            "No Today account is connected yet. Run the login command to add one.",
        );
    }
    let mut lines = Vec::new();
    for account in &registry.accounts {
        let state = if account.session_expired {
            format!(
                "session expired since {}, log in again",
                account.session_expired_at.as_deref().unwrap_or("unknown")
            )
        } else {
            String::from("session ok")
        };
        lines.push(format!(
            "{}  {}  {}  {}",
            account.id,
            account.email,
            slots_text(account),
            state
        ));
        lines.push(format!(
            "  last checked: {}",
            account.last_checked.as_deref().unwrap_or("never")
        ));
        if account.gmail.is_empty() {
            lines.push(String::from("  no Gmail in the map yet, run refresh"));
        }
        for gmail in &account.gmail {
            lines.push(format!("  {}  ({})", gmail.email, gmail.connection_id));
        }
    }
    lines.join("\n")
}

fn format_inbox(value: &Value) -> String {
    let messages = value
        .get("messages")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if messages.is_empty() {
        return String::from("No email matched.");
    }
    let mut lines = Vec::new();
    for message in &messages {
        let field = |name: &str| message.get(name).and_then(Value::as_str).unwrap_or("");
        let unread = if message.get("unread").and_then(Value::as_bool) == Some(true) {
            " unread"
        } else {
            ""
        };
        lines.push(format!(
            "[{}] {}{}",
            field("id"),
            field("subject"),
            unread
        ));
        lines.push(format!(
            "  from {} to {} on {}",
            field("from"),
            field("to"),
            field("date")
        ));
        if !field("snippet").is_empty() {
            lines.push(format!("  {}", field("snippet")));
        }
        if let Some(otp) = message.get("otp").and_then(Value::as_str) {
            lines.push(format!("  otp: {}", otp));
        }
        if let Some(urls) = message.get("urls").and_then(Value::as_array) {
            for url in urls.iter().filter_map(Value::as_str) {
                lines.push(format!("  url: {}", url));
            }
        }
    }
    lines.join("\n")
}

fn format_get(value: &Value) -> String {
    let message = value.get("message").cloned().unwrap_or(Value::Null);
    let field = |name: &str| {
        message
            .get(name)
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string()
    };
    let mut lines = vec![
        format!("Subject: {}", field("subject")),
        format!("From: {}", field("from")),
        format!("To: {}", field("to")),
        format!("Date: {}", field("date")),
    ];
    if let Some(otp) = message.get("otp").and_then(Value::as_str) {
        lines.push(format!("Otp: {}", otp));
    }
    if let Some(urls) = message.get("urls").and_then(Value::as_array) {
        for url in urls.iter().filter_map(Value::as_str) {
            lines.push(format!("Url: {}", url));
        }
    }
    lines.push(String::new());
    lines.push(field("body_text"));
    lines.join("\n")
}

/// A backup file is the envelope itself, but the panel download and
/// older exports may wrap it under a backup field. Accept both.
fn unwrap_envelope(value: Value) -> AppResult<BackupEnvelope> {
    let inner = value.get("backup").cloned().unwrap_or(value);
    serde_json::from_value(inner).map_err(|err| {
        AppError::config(format!("this file is not a TodayAI Mail backup: {}", err))
    })
}

pub async fn execute(command: Commands) -> AppResult<()> {
    match command {
        Commands::Run => {
            let state = build_state()?;
            if let Some(email) = state.connected_email() {
                lg(&format!("The saved Today session is ready for {}", email));
            } else {
                ly("No Today account is connected yet open the panel to connect one");
            }
            server::serve(state).await
        }
        Commands::Login { email } => {
            let cfg = Config::load()?;
            let email = match email {
                Some(value) => value,
                None => {
                    print!("Email: ");
                    let _ = std::io::stdout().flush();
                    let mut line = String::new();
                    std::io::stdin()
                        .read_line(&mut line)
                        .map_err(|err| AppError::io(err.to_string()))?;
                    line.trim().to_string()
                }
            };
            auth::send_otp(&cfg, &email).await?;
            lg("The Today login code was sent to the configured email");
            Ok(())
        }
        Commands::LoginVerify { code } => {
            let cfg = Config::load()?;
            let email = load_pending_email()
                .ok_or_else(|| AppError::config(String::from("no pending login email was found")))?;
            let cookie = auth::verify_otp(&cfg, &email, &code).await?;
            let normal = auth::normalise_cookie(&cookie);
            let device = crate::today::client::device_id(&normal);
            let mut temp = Account::new(normal.clone(), device, String::new());
            let client = Client::new(cfg.clone())?;
            let uid = client.resolve_uid(&temp).await?;
            temp.uid = uid.clone();
            let stored = auth::build_session(&email, &normal, &uid);
            let state = AppState::build(cfg, client);
            let id = state.install_session(stored)?;
            lg(&format!(
                "The Today session was verified and saved as account {}",
                id
            ));
            // A finished login is one of the agreed connector moments,
            // so the map learns this account Gmail list right away
            // instead of staying empty until a manual refresh.
            match state.refresh_account(&id).await {
                Ok(entry) => {
                    let count = entry
                        .get("gmail_accounts")
                        .and_then(Value::as_array)
                        .map(|items| items.len())
                        .unwrap_or(0);
                    lg(&format!(
                        "The account map now lists {} Gmail account(s) for {}",
                        count, id
                    ));
                }
                Err(err) => {
                    ly(&format!(
                        "The login is saved, but the Gmail list could not be read yet: {}. Run the refresh command later.",
                        err
                    ));
                }
            }
            Ok(())
        }
        Commands::Accounts { json } => {
            let registry = load_registry()?;
            if json {
                print_json(&registry.to_json());
            } else {
                println!("{}", format_accounts(&registry));
            }
            Ok(())
        }
        Commands::List { json } => {
            let registry = load_registry()?;
            if json {
                print_json(&json!({
                    "ok": true,
                    "gmail_accounts": registry.all_gmail(),
                    "accounts": registry.accounts.iter().map(|item| item.to_json()).collect::<Vec<_>>(),
                }));
            } else if registry.all_gmail().is_empty() {
                println!("No Gmail account is in the map yet. Connect one or run refresh.");
            } else {
                for account in &registry.accounts {
                    for gmail in &account.gmail {
                        println!("{}  via {} ({})", gmail.email, account.email, account.id);
                    }
                }
            }
            Ok(())
        }
        Commands::Refresh { account } => {
            let state = build_state()?;
            let ids: Vec<String> = match &account {
                Some(selector) => {
                    vec![resolve_account(&state.registry.read().unwrap(), selector)?]
                }
                None => state
                    .registry
                    .read()
                    .unwrap()
                    .accounts
                    .iter()
                    .map(|item| item.id.clone())
                    .collect(),
            };
            if ids.is_empty() {
                return Err(AppError::auth(String::from("no Today account is connected")));
            }
            for (position, id) in ids.iter().enumerate() {
                if position > 0 {
                    // One account at a time with a pause, never a burst
                    // against the connector api.
                    tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                }
                let entry = state.refresh_account(id).await?;
                let count = entry
                    .get("gmail_accounts")
                    .and_then(Value::as_array)
                    .map(|items| items.len())
                    .unwrap_or(0);
                lg(&format!("{} refreshed, {} Gmail account(s) in the map", id, count));
            }
            Ok(())
        }
        Commands::Remove { account, yes } => {
            let state = build_state()?;
            let id = resolve_account(&state.registry.read().unwrap(), &account)?;
            let email = state
                .registry
                .read()
                .unwrap()
                .get(&id)
                .map(|item| item.email.clone())
                .unwrap_or_default();
            if !confirm(
                &format!("Remove Today account {} ({}) and its saved session?", id, email),
                yes,
            )? {
                ly("Nothing was removed.");
                return Ok(());
            }
            state.remove_account(&id)?;
            lg(&format!("Today account {} ({}) was removed", id, email));
            Ok(())
        }
        Commands::Inbox {
            from,
            to,
            subject,
            since,
            unread,
            read,
            limit,
            fresh,
            json,
        } => {
            let state = build_state()?;
            let to = match to {
                Some(value) => Some(value),
                None => state
                    .registry
                    .read()
                    .unwrap()
                    .all_gmail()
                    .into_iter()
                    .next(),
            };
            if from.is_none() && to.is_none() {
                return Err(AppError::config(String::from(
                    "no Gmail account is in the map yet; connect one first or pass --to",
                )));
            }
            let query = ListQuery {
                from,
                to,
                subject,
                since,
                unread: if unread {
                    Some(true)
                } else if read {
                    Some(false)
                } else {
                    None
                },
                limit,
                fresh: if fresh { Some(true) } else { None },
            };
            let body = serde_json::to_value(&query)
                .map_err(|err| AppError::json(err.to_string()))?;
            let value = state.list_json(body).await?;
            if json {
                print_json(&value);
            } else {
                println!("{}", format_inbox(&value));
            }
            Ok(())
        }
        Commands::Get {
            id,
            from,
            to,
            subject,
            date,
            fresh,
            json,
        } => {
            let query = GetQuery {
                id,
                from,
                to,
                subject,
                date,
                account_id: None,
                fresh: if fresh { Some(true) } else { None },
            };
            if !query.has_locator() {
                return Err(AppError::config(String::from(
                    "give a message id or at least --from or --subject",
                )));
            }
            let state = build_state()?;
            let body = serde_json::to_value(&query)
                .map_err(|err| AppError::json(err.to_string()))?;
            let value = state.get_json(body).await?;
            if json {
                print_json(&value);
            } else {
                println!("{}", format_get(&value));
            }
            Ok(())
        }
        Commands::Connect { account, timeout } => {
            let state = build_state()?;
            let id = resolve_account(&state.registry.read().unwrap(), &account)?;
            {
                let registry = state.registry.read().unwrap();
                if let Some(entry) = registry.get(&id) {
                    if entry.session_expired {
                        return Err(AppError::session_expired(format!(
                            "the Today session for {} has expired, log in again first",
                            entry.email
                        )));
                    }
                    if let (Some(max), Some(current)) =
                        (entry.max_google_accounts, entry.current_google_accounts)
                    {
                        if current >= max {
                            return Err(AppError::config(format!(
                                "Today account {} ({}) is full at {}/{} Gmail slots; connect into another account or disconnect one first",
                                id, entry.email, current, max
                            )));
                        }
                    }
                }
            }
            let started = state.direct_connect_start(Some(&id)).await?;
            let url = started
                .get("authorization_url")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let oauth_state = started
                .get("state")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            if url.is_empty() || oauth_state.is_empty() {
                return Err(AppError::upstream(String::from(
                    "the Today connector oauth start carried no authorization url",
                )));
            }
            println!("Open this link in any browser and finish the Google sign in:");
            println!("{}", url);
            println!(
                "Waiting up to {} seconds for the connect to finish into account {}...",
                timeout, id
            );
            let deadline =
                std::time::Instant::now() + std::time::Duration::from_secs(timeout.max(1));
            loop {
                tokio::time::sleep(std::time::Duration::from_secs(3)).await;
                let status = state.direct_connect_status(&oauth_state).await?;
                if status.get("done").and_then(Value::as_bool) == Some(true) {
                    let error_code = status
                        .get("error_code")
                        .and_then(Value::as_str)
                        .unwrap_or("");
                    if !error_code.is_empty() {
                        return Err(AppError::upstream(format!(
                            "the Gmail connect failed with {} {}",
                            error_code,
                            status
                                .get("error_message")
                                .and_then(Value::as_str)
                                .unwrap_or("")
                        )));
                    }
                    // direct_connect_status already refreshed this one
                    // account entry in the map when the connect landed.
                    let email = status.get("email").and_then(Value::as_str).unwrap_or("");
                    lg(&format!(
                        "Gmail {} is now connected into Today account {}",
                        email, id
                    ));
                    return Ok(());
                }
                if std::time::Instant::now() >= deadline {
                    return Err(AppError::upstream(format!(
                        "the Gmail connect did not finish within {} seconds; the link may still work, check the accounts command or run connect again",
                        timeout
                    )));
                }
            }
        }
        Commands::Disconnect { target, yes } => {
            let state = build_state()?;
            let connection_id = {
                let registry = state.registry.read().unwrap();
                let mut found: Option<String> = None;
                for account in &registry.accounts {
                    for gmail in &account.gmail {
                        if gmail.email.eq_ignore_ascii_case(target.trim())
                            || gmail.connection_id == target.trim()
                        {
                            found = Some(gmail.connection_id.clone());
                        }
                    }
                }
                found
            };
            let connection_id = match connection_id {
                Some(value) if !value.is_empty() => value,
                _ => {
                    return Err(AppError::not_found(format!(
                        "no connected Gmail matches {} in the map; run the list command to see them",
                        target
                    )))
                }
            };
            if !confirm(&format!("Disconnect Gmail {}?", target), yes)? {
                ly("Nothing was disconnected.");
                return Ok(());
            }
            let value = state.direct_disconnect(&connection_id, None).await?;
            lg(&format!(
                "Gmail {} was disconnected from Today account {}",
                target,
                value.get("account_id").and_then(Value::as_str).unwrap_or("")
            ));
            Ok(())
        }
        Commands::Backup { out, force } => {
            let out = out.unwrap_or_else(|| PathBuf::from("todayai-mail-backup.json"));
            if out.exists() && !force {
                return Err(AppError::config(format!(
                    "{} already exists; pass --force to overwrite it",
                    out.display()
                )));
            }
            let password = read_password("Backup password: ")?;
            let again = read_password("Repeat the backup password: ")?;
            if password != again {
                return Err(AppError::config(String::from(
                    "the two backup passwords do not match, nothing was written",
                )));
            }
            let state = build_state()?;
            let value = state.create_backup(&password)?;
            let envelope = value.get("backup").cloned().unwrap_or(Value::Null);
            let text = serde_json::to_string_pretty(&envelope)
                .map_err(|err| AppError::json(err.to_string()))?;
            std::fs::write(&out, text)
                .map_err(|err| AppError::io(format!("the backup could not be written: {}", err)))?;
            lg(&format!(
                "Encrypted backup of {} Today account(s) written to {}",
                value.get("accounts").and_then(Value::as_u64).unwrap_or(0),
                out.display()
            ));
            ly("Keep the backup password safe; without it the backup cannot be opened.");
            Ok(())
        }
        Commands::Restore { file, yes } => {
            let text = std::fs::read_to_string(&file).map_err(|err| {
                AppError::io(format!("{} could not be read: {}", file.display(), err))
            })?;
            let value: Value = serde_json::from_str(&text).map_err(|err| {
                AppError::config(format!("{} is not valid json: {}", file.display(), err))
            })?;
            let envelope = unwrap_envelope(value)?;
            if !confirm(
                "Restore replaces every current Today account and session with the backup contents. Continue?",
                yes,
            )? {
                ly("Nothing was restored.");
                return Ok(());
            }
            let password = read_password("Backup password: ")?;
            let state = build_state()?;
            let value = state.restore_backup(&envelope, &password)?;
            lg(&format!(
                "Restored {} Today account(s) with {} Gmail account(s)",
                value.get("accounts").and_then(Value::as_u64).unwrap_or(0),
                value
                    .get("gmail_accounts")
                    .and_then(Value::as_array)
                    .map(|items| items.len())
                    .unwrap_or(0)
            ));
            Ok(())
        }
        Commands::Audit { limit, json } => {
            let entries = crate::support::audit::recent(limit);
            if json {
                print_json(&json!({ "ok": true, "entries": entries }));
            } else if entries.is_empty() {
                println!("The audit log is empty.");
            } else {
                for entry in &entries {
                    let field = |name: &str| {
                        entry
                            .get(name)
                            .map(|value| match value {
                                Value::String(text) => text.clone(),
                                other => other.to_string(),
                            })
                            .unwrap_or_default()
                    };
                    println!(
                        "{} {} {} status {} key {} ip {}",
                        field("time"),
                        field("method"),
                        field("path"),
                        field("status"),
                        field("key"),
                        field("ip")
                    );
                }
            }
            Ok(())
        }
        Commands::Model { name, json } => {
            let state = build_state()?;
            if let Some(name) = name {
                let selected = state.set_model(&name).await?;
                if json {
                    print_json(&json!({ "ok": true, "selected": selected }));
                } else {
                    lg(&format!("The selected model is now {}", selected));
                }
                return Ok(());
            }
            let selected = state.current_model();
            let models = state.list_models().await;
            if json {
                print_json(&json!({ "ok": true, "models": models, "selected": selected }));
            } else {
                println!(
                    "Selected: {}",
                    if selected.is_empty() {
                        "(account default)"
                    } else {
                        &selected
                    }
                );
                if models.is_empty() {
                    println!("No model list could be read; connect a Today account first.");
                } else {
                    println!("Available:");
                    for model in &models {
                        println!("  {}", model);
                    }
                }
            }
            Ok(())
        }
        Commands::Probe { account, chat } => {
            let state = build_state()?;
            let ids: Vec<String> = match &account {
                Some(selector) => {
                    vec![resolve_account(&state.registry.read().unwrap(), selector)?]
                }
                None => state
                    .registry
                    .read()
                    .unwrap()
                    .accounts
                    .iter()
                    .map(|item| item.id.clone())
                    .collect(),
            };
            if ids.is_empty() {
                return Err(AppError::auth(String::from("no Today account is connected")));
            }
            let mut failures = 0usize;
            for id in &ids {
                let email = state
                    .registry
                    .read()
                    .unwrap()
                    .get(id)
                    .map(|item| item.email.clone())
                    .unwrap_or_default();
                let outcome: AppResult<String> = async {
                    let account = state.account_for(id)?;
                    let uid = state.client.resolve_uid(&account).await?;
                    if chat {
                        let answer = state
                            .client
                            .ask(&account, "Reply with the single word ready and nothing else")
                            .await?;
                        Ok(format!(
                            "user id {}, chat answered {}",
                            uid,
                            crate::support::log::clean_text(&answer, "something unexpected")
                        ))
                    } else {
                        Ok(format!("user id {}", uid))
                    }
                }
                .await;
                match outcome {
                    Ok(detail) => lg(&format!("{} ({}) session valid, {}", id, email, detail)),
                    Err(err) => {
                        failures += 1;
                        state.note_session_failure(id, &err);
                        ly(&format!("{} ({}) probe failed: {}", id, email, err));
                    }
                }
            }
            if failures > 0 {
                return Err(AppError::auth(format!(
                    "{} of {} Today account probe(s) failed",
                    failures,
                    ids.len()
                )));
            }
            Ok(())
        }
        Commands::Tunnel { action } => match action {
            TunnelAction::Start { port } => {
                let loaded = Config::load()?;
                if loaded.server.api_key.trim().is_empty() {
                    return Err(AppError::config(String::from(
                        "the tunnel would publish the panel and api to anyone with the link; set server.api_key in config.json first",
                    )));
                }
                let target = port.unwrap_or(loaded.server.port);
                if let Some(state) = cloudflared::status() {
                    ly(&format!("A tunnel is already live for port {}", state.port));
                    lg(&state.url);
                    return Ok(());
                }
                let url = cloudflared::start(target).await?;
                ly(&format!("The tunnel is live for port {}", target));
                lg(&url);
                Ok(())
            }
            TunnelAction::Stop => {
                cloudflared::stop()?;
                ly("The tunnel was stopped and the state was cleared");
                Ok(())
            }
            TunnelAction::Status => {
                match cloudflared::status() {
                    Some(state) => {
                        ly(&format!("A tunnel is live for port {}", state.port));
                        lg(&state.url);
                    }
                    None => ly("No tunnel state file was found"),
                }
                Ok(())
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    fn parse(args: &[&str]) -> Commands {
        Cli::try_parse_from(args).unwrap().command
    }

    #[test]
    fn every_panel_feature_has_a_command() {
        assert!(matches!(parse(&["todaygmail", "accounts"]), Commands::Accounts { .. }));
        assert!(matches!(parse(&["todaygmail", "list"]), Commands::List { .. }));
        assert!(matches!(
            parse(&["todaygmail", "refresh", "today-2"]),
            Commands::Refresh { .. }
        ));
        assert!(matches!(
            parse(&["todaygmail", "remove", "today-2", "--yes"]),
            Commands::Remove { yes: true, .. }
        ));
        assert!(matches!(
            parse(&["todaygmail", "connect", "today-1"]),
            Commands::Connect { .. }
        ));
        assert!(matches!(
            parse(&["todaygmail", "disconnect", "a@gmail.com"]),
            Commands::Disconnect { .. }
        ));
        assert!(matches!(parse(&["todaygmail", "backup"]), Commands::Backup { .. }));
        assert!(matches!(
            parse(&["todaygmail", "restore", "file.json"]),
            Commands::Restore { .. }
        ));
        assert!(matches!(parse(&["todaygmail", "audit"]), Commands::Audit { .. }));
        assert!(matches!(parse(&["todaygmail", "model"]), Commands::Model { .. }));
        assert!(matches!(parse(&["todaygmail", "probe"]), Commands::Probe { .. }));
    }

    #[test]
    fn inbox_filters_parse_and_conflict() {
        match parse(&[
            "todaygmail",
            "inbox",
            "--from",
            "sender@example.com",
            "--to",
            "you@gmail.com",
            "--subject",
            "verify",
            "--since",
            "2026-12-24",
            "--unread",
            "--limit",
            "10",
            "--fresh",
            "--json",
        ]) {
            Commands::Inbox {
                from,
                to,
                subject,
                since,
                unread,
                limit,
                fresh,
                json,
                ..
            } => {
                assert_eq!(from.as_deref(), Some("sender@example.com"));
                assert_eq!(to.as_deref(), Some("you@gmail.com"));
                assert_eq!(subject.as_deref(), Some("verify"));
                assert_eq!(since.as_deref(), Some("2026-12-24"));
                assert!(unread && fresh && json);
                assert_eq!(limit, Some(10));
            }
            _ => panic!("expected inbox"),
        }
        assert!(Cli::try_parse_from(["todaygmail", "inbox", "--unread", "--read"]).is_err());
        assert!(matches!(
            parse(&["todaygmail", "get", "m_abc", "--fresh"]),
            Commands::Get { .. }
        ));
    }

    #[test]
    fn selectors_resolve_by_id_and_email() {
        let mut registry = Registry::default();
        registry.upsert_today("one@example.com");
        registry.upsert_today("two@example.com");
        assert_eq!(resolve_account(&registry, "today-2").unwrap(), "today-2");
        assert_eq!(resolve_account(&registry, "ONE@example.com").unwrap(), "today-1");
        assert!(resolve_account(&registry, "missing@example.com").is_err());
    }

    #[test]
    fn accounts_format_shows_slots_expiry_and_gmail() {
        let mut registry = Registry::default();
        let id = registry.upsert_today("one@example.com");
        registry.apply_connector_answer(
            &id,
            vec![crate::accounts::GmailConnection {
                email: String::from("a@gmail.com"),
                connection_id: String::from("conn-a"),
                provider: String::from("gmail"),
                status: String::from("active"),
                connected_at: String::new(),
            }],
            Some(5),
            Some(1),
            String::from("2026-12-25T07:00:00+08:00"),
        );
        registry.mark_session_expired(&id, String::from("2026-12-25T08:00:00+08:00"));
        let text = format_accounts(&registry);
        assert!(text.contains("today-1"));
        assert!(text.contains("1/5 Gmail slots used"));
        assert!(text.contains("session expired"));
        assert!(text.contains("a@gmail.com"));
        assert!(format_accounts(&Registry::default()).contains("No Today account"));
    }

    #[test]
    fn inbox_format_shows_otp_and_urls() {
        let value = json!({
            "ok": true,
            "messages": [{
                "id": "m_1",
                "from": "sender@example.com",
                "to": "you@gmail.com",
                "subject": "Verify",
                "date": "2026-12-25T07:00:00+08:00",
                "snippet": "Your code",
                "unread": true,
                "otp": "483920",
                "urls": ["https://example.com/verify"]
            }]
        });
        let text = format_inbox(&value);
        assert!(text.contains("otp: 483920"));
        assert!(text.contains("url: https://example.com/verify"));
        assert!(text.contains("unread"));
    }

    #[test]
    fn backup_envelope_unwraps_both_shapes() {
        let envelope = json!({
            "format": "todayai-mail-backup",
            "v": 1,
            "created_at": "2026-12-25T09:00:00+08:00",
            "kdf": "pbkdf2-hmac-sha256",
            "iterations": 600000,
            "salt": "00",
            "nonce": "00",
            "alg": "chacha20poly1305",
            "ciphertext": "00"
        });
        assert_eq!(unwrap_envelope(envelope.clone()).unwrap().v, 1);
        let wrapped = json!({ "ok": true, "backup": envelope });
        assert_eq!(unwrap_envelope(wrapped).unwrap().format, "todayai-mail-backup");
        assert!(unwrap_envelope(json!({ "nope": true })).is_err());
    }
}
