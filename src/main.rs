mod accounts;
mod backup;
mod config;
mod gmail;
mod net;
mod server;
mod support;
mod today;
mod web;

use clap::{Parser, Subcommand};
use std::io::Write;

use crate::config::Config;
use crate::gmail::service::AppState;
use crate::net::cloudflared;
use crate::support::error::{AppError, AppResult};
use crate::support::log::{lg, lr, ly};
use crate::today::auth;
use crate::today::client::{Account, Client};
use crate::today::session::load_pending_email;

#[derive(Parser)]
#[command(name = "todaygmail", version, about = "Gmail reader over Today")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Run,
    Login {
        #[arg(long)]
        email: Option<String>,
    },
    LoginVerify {
        #[arg(long)]
        code: String,
    },
    Probe,
    Tunnel {
        #[command(subcommand)]
        action: TunnelAction,
    },
}

#[derive(Subcommand)]
enum TunnelAction {
    Start {
        #[arg(long)]
        port: Option<u16>,
    },
    Stop,
    Status,
}

#[tokio::main]
async fn main() {
    support::banner::print_banner();
    let result = run().await;
    if let Err(err) = result {
        lr(&format!(
            "The command failed because {}",
            support::log::clean_text(&err.to_string(), "of an unknown error")
        ));
        std::process::exit(1);
    }
}

async fn run() -> AppResult<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Run => {
            let cfg = Config::load()?;
            let client = Client::new(cfg.clone())?;
            let state = AppState::build(cfg, client);
            if let Some(email) = state.connected_email() {
                lg(&format!("The saved Today session is ready for {}", email));
            } else {
                ly(
                    String::from("No Today account is connected yet open the panel to connect one")
                        .as_str(),
                );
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
            let email = load_pending_email().ok_or_else(|| {
                AppError::config(String::from("no pending login email was found"))
            })?;
            let cookie = auth::verify_otp(&cfg, &email, &code).await?;
            let normal = auth::normalise_cookie(&cookie);
            let device = crate::today::client::device_id(&normal);
            let mut temp = Account::new(normal.clone(), device, String::new());
            let client = Client::new(cfg.clone())?;
            let uid = client.resolve_uid(&temp).await?;
            temp.uid = uid.clone();
            let stored = auth::build_session(&email, &normal, &uid);
            let mut registry = crate::accounts::migrate_legacy_session(&cfg.server.api_key);
            let id = registry.upsert_today(&stored.email);
            registry.clear_session_expired(&id);
            registry.save()?;
            crate::accounts::save_account_session(&id, &stored, &cfg.server.api_key)?;
            lg("The Today session was verified and saved as one account in the map");
            Ok(())
        }
        Commands::Probe => {
            let cfg = Config::load()?;
            let registry = crate::accounts::migrate_legacy_session(&cfg.server.api_key);
            let first = registry
                .first()
                .ok_or_else(|| AppError::auth(String::from("no Today session is saved")))?;
            let stored = crate::accounts::load_account_session(&first.id, &cfg.server.api_key)
                .ok_or_else(|| AppError::auth(String::from("no Today session is saved")))?;
            let client = Client::new(cfg.clone())?;
            let account = Account::from_session(&stored);
            let uid = client.resolve_uid(&account).await?;
            lg(&format!("The Today session is valid for user id {}", uid));
            let answer = client
                .ask(
                    &account,
                    "Reply with the single word ready and nothing else",
                )
                .await?;
            lg(&format!(
                "The Today chat probe answered {}",
                support::log::clean_text(&answer, "something unexpected")
            ));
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
                let configured = loaded.server.port;
                let target = port.unwrap_or(configured);
                if let Some(state) = cloudflared::status() {
                    ly(&format!("A tunnel is already live for port {}", state.port));
                    lg(&state.url);
                    return Ok(());
                }
                match cloudflared::start(target).await {
                    Ok(url) => {
                        ly(&format!("The tunnel is live for port {}", target));
                        lg(&url);
                        Ok(())
                    }
                    Err(err) => Err(err),
                }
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
