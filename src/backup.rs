//! Encrypted backup and restore of the account map plus every saved
//! Today session.
//!
//! The session files on disk are already encrypted, but under a key
//! derived from this machine api key, so copying the database folder to
//! a machine with a different api key leaves unreadable files. A backup
//! opens every session with the current api key, bundles the map and
//! the sessions, and seals the bundle again under a password the
//! operator chooses for the backup alone. Restoring on another machine
//! opens the bundle with that password and writes the sessions back
//! encrypted under that machine api key. The password is never stored
//! and never logged, and the backup carries no api key, readonly key
//! or other config secret.

use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::accounts::Registry;
use crate::support::error::{AppError, AppResult};
use crate::today::session::StoredSession;

pub const BACKUP_FORMAT: &str = "todayai-mail-backup";
pub const BACKUP_VERSION: u32 = 1;
/// OWASP guidance for PBKDF2 HMAC SHA256. The count travels inside the
/// file so a future raise never breaks restoring an older backup.
pub const PBKDF2_ITERATIONS: u32 = 600_000;
pub const MIN_PASSWORD_LEN: usize = 8;

#[derive(Debug, Serialize, Deserialize)]
pub struct BackupEnvelope {
    pub format: String,
    pub v: u32,
    pub created_at: String,
    pub kdf: String,
    pub iterations: u32,
    pub salt: String,
    pub nonce: String,
    pub alg: String,
    pub ciphertext: String,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct BackupSession {
    pub account_id: String,
    pub session: StoredSession,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct BackupPayload {
    pub v: u32,
    pub created_at: String,
    pub registry: Registry,
    pub sessions: Vec<BackupSession>,
}

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

fn hex_decode(text: &str) -> Option<Vec<u8>> {
    let text = text.trim();
    if !text.len().is_multiple_of(2) {
        return None;
    }
    let mut out = Vec::with_capacity(text.len() / 2);
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let hi = char::from(bytes[i]).to_digit(16)?;
        let lo = char::from(bytes[i + 1]).to_digit(16)?;
        out.push(((hi << 4) | lo) as u8);
        i += 2;
    }
    Some(out)
}

fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    let mut key_block = [0u8; 64];
    if key.len() > 64 {
        let digest = Sha256::digest(key);
        key_block[..32].copy_from_slice(&digest);
    } else {
        key_block[..key.len()].copy_from_slice(key);
    }
    let mut inner = Sha256::new();
    inner.update(key_block.iter().map(|b| b ^ 0x36).collect::<Vec<_>>());
    inner.update(message);
    let inner_digest = inner.finalize();
    let mut outer = Sha256::new();
    outer.update(key_block.iter().map(|b| b ^ 0x5c).collect::<Vec<_>>());
    outer.update(inner_digest);
    let digest = outer.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

/// PBKDF2 HMAC SHA256 for a human password. Deliberately slow, unlike
/// the HKDF used for the machine api key, so guessing the backup
/// password offline stays expensive.
fn derive_backup_key(password: &str, salt: &[u8], iterations: u32) -> [u8; 32] {
    let mut block = salt.to_vec();
    block.extend_from_slice(&1u32.to_be_bytes());
    let mut u = hmac_sha256(password.as_bytes(), &block);
    let mut out = u;
    for _ in 1..iterations.max(1) {
        u = hmac_sha256(password.as_bytes(), &u);
        for i in 0..32 {
            out[i] ^= u[i];
        }
    }
    out
}

pub fn check_password(password: &str) -> AppResult<()> {
    if password.chars().count() < MIN_PASSWORD_LEN {
        return Err(AppError::config(format!(
            "the backup password needs at least {} characters",
            MIN_PASSWORD_LEN
        )));
    }
    Ok(())
}

pub fn create_backup(payload: &BackupPayload, password: &str) -> AppResult<BackupEnvelope> {
    create_backup_with_iterations(payload, password, PBKDF2_ITERATIONS)
}

fn create_backup_with_iterations(
    payload: &BackupPayload,
    password: &str,
    iterations: u32,
) -> AppResult<BackupEnvelope> {
    check_password(password)?;
    let plaintext = serde_json::to_vec(payload)
        .map_err(|err| AppError::json(format!("the backup could not be encoded: {}", err)))?;
    let mut salt = [0u8; 16];
    let mut nonce_bytes = [0u8; 12];
    rand::rngs::OsRng.fill_bytes(&mut salt);
    rand::rngs::OsRng.fill_bytes(&mut nonce_bytes);
    let key = derive_backup_key(password, &salt, iterations);
    let cipher = ChaCha20Poly1305::new(Key::from_slice(&key));
    let ciphertext = cipher
        .encrypt(Nonce::from_slice(&nonce_bytes), plaintext.as_ref())
        .map_err(|_| AppError::io(String::from("the backup could not be encrypted")))?;
    Ok(BackupEnvelope {
        format: String::from(BACKUP_FORMAT),
        v: BACKUP_VERSION,
        created_at: payload.created_at.clone(),
        kdf: String::from("pbkdf2-hmac-sha256"),
        iterations,
        salt: hex_encode(&salt),
        nonce: hex_encode(&nonce_bytes),
        alg: String::from("chacha20poly1305"),
        ciphertext: hex_encode(&ciphertext),
    })
}

/// Open a backup envelope. A wrong password and a damaged file answer
/// the same way, and nothing on disk has been touched yet at this
/// point, so a failed restore never changes existing data.
pub fn open_backup(envelope: &BackupEnvelope, password: &str) -> AppResult<BackupPayload> {
    let wrong = || {
        AppError::config(String::from(
            "the backup could not be opened, the password is wrong or the file is damaged",
        ))
    };
    if envelope.format != BACKUP_FORMAT || envelope.v != BACKUP_VERSION {
        return Err(AppError::config(String::from(
            "this file is not a supported TodayAI Mail backup",
        )));
    }
    if envelope.kdf != "pbkdf2-hmac-sha256" || envelope.alg != "chacha20poly1305" {
        return Err(AppError::config(String::from(
            "this backup uses an unsupported protection scheme",
        )));
    }
    if envelope.iterations == 0 || envelope.iterations > 5_000_000 {
        return Err(wrong());
    }
    let salt = hex_decode(&envelope.salt).ok_or_else(wrong)?;
    let nonce = hex_decode(&envelope.nonce).ok_or_else(wrong)?;
    let ciphertext = hex_decode(&envelope.ciphertext).ok_or_else(wrong)?;
    if salt.len() < 8 || nonce.len() != 12 {
        return Err(wrong());
    }
    let key = derive_backup_key(password, &salt, envelope.iterations);
    let cipher = ChaCha20Poly1305::new(Key::from_slice(&key));
    let plaintext = cipher
        .decrypt(Nonce::from_slice(&nonce), ciphertext.as_ref())
        .map_err(|_| wrong())?;
    let payload: BackupPayload = serde_json::from_slice(&plaintext).map_err(|_| wrong())?;
    validate_payload(&payload)?;
    Ok(payload)
}

fn validate_payload(payload: &BackupPayload) -> AppResult<()> {
    let bad = |detail: &str| {
        AppError::config(format!("the backup content is not usable: {}", detail))
    };
    if payload.v != BACKUP_VERSION {
        return Err(bad("unsupported payload version"));
    }
    let mut account_ids = std::collections::HashSet::new();
    for account in &payload.registry.accounts {
        if account.id.trim().is_empty() || account.email.trim().is_empty() {
            return Err(bad("an account entry is missing its id or email"));
        }
        // The id becomes a session file name, keep it a plain name.
        if !account
            .id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err(bad("an account id is not a safe file name"));
        }
        if !account_ids.insert(account.id.clone()) {
            return Err(bad("duplicate account id"));
        }
    }
    let mut session_ids = std::collections::HashSet::new();
    for entry in &payload.sessions {
        if !account_ids.contains(&entry.account_id) {
            return Err(bad("a session belongs to no account in the map"));
        }
        if !session_ids.insert(entry.account_id.clone()) {
            return Err(bad("duplicate session for one account"));
        }
        if entry.session.cookie.trim().is_empty() {
            return Err(bad("a session is missing its cookie"));
        }
    }
    if session_ids.len() != account_ids.len() {
        return Err(bad("an account in the map has no session in the backup"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accounts::{GmailConnection, TodayAccount};

    fn payload() -> BackupPayload {
        let mut registry = Registry::default();
        registry.accounts.push(TodayAccount {
            id: String::from("today-1"),
            email: String::from("one@example.com"),
            gmail: vec![GmailConnection {
                email: String::from("a@gmail.com"),
                connection_id: String::from("conn-a"),
                provider: String::from("gmail"),
                status: String::from("active"),
                connected_at: String::new(),
            }],
            max_google_accounts: Some(5),
            current_google_accounts: Some(1),
            last_checked: Some(String::from("2026-12-25T07:00:00+08:00")),
            session_expired: true,
            session_expired_at: Some(String::from("2026-12-25T08:00:00+08:00")),
        });
        BackupPayload {
            v: BACKUP_VERSION,
            created_at: String::from("2026-12-25T09:00:00+08:00"),
            registry,
            sessions: vec![BackupSession {
                account_id: String::from("today-1"),
                session: StoredSession {
                    email: String::from("one@example.com"),
                    cookie: String::from("cookie-value-that-must-not-leak"),
                    device_id: String::from("device-1"),
                    uid: String::from("uid-1"),
                },
            }],
        }
    }

    #[test]
    fn pbkdf2_matches_the_published_vector() {
        // RFC 6070 style vector for PBKDF2 HMAC SHA256, one iteration.
        let key = derive_backup_key("password", b"salt", 1);
        assert_eq!(
            hex_encode(&key),
            "120fb6cffcf8b32c43e7225256c4f837a86548c92ccc35480805987cb70be17b"
        );
        let key = derive_backup_key("password", b"salt", 2);
        assert_eq!(
            hex_encode(&key),
            "ae4d0c95af6b46d32d0adff928f06dd02a303f8ef3c251dfd6e2d85a95474c43"
        );
    }

    #[test]
    fn backup_round_trips_and_hides_secrets() {
        let payload = payload();
        let envelope =
            create_backup_with_iterations(&payload, "correct horse battery", 1000).unwrap();
        let text = serde_json::to_string(&envelope).unwrap();
        assert!(!text.contains("cookie-value-that-must-not-leak"));
        assert!(!text.contains("one@example.com"));
        assert!(!text.contains("a@gmail.com"));
        assert_eq!(envelope.format, BACKUP_FORMAT);
        assert_eq!(envelope.kdf, "pbkdf2-hmac-sha256");
        let opened = open_backup(&envelope, "correct horse battery").unwrap();
        assert_eq!(opened, payload);
    }

    #[test]
    fn wrong_password_and_tampering_are_rejected() {
        let envelope =
            create_backup_with_iterations(&payload(), "correct horse battery", 1000).unwrap();
        assert!(open_backup(&envelope, "wrong horse battery").is_err());
        let mut tampered = BackupEnvelope {
            format: envelope.format.clone(),
            v: envelope.v,
            created_at: envelope.created_at.clone(),
            kdf: envelope.kdf.clone(),
            iterations: envelope.iterations,
            salt: envelope.salt.clone(),
            nonce: envelope.nonce.clone(),
            alg: envelope.alg.clone(),
            ciphertext: envelope.ciphertext.clone(),
        };
        tampered.ciphertext.replace_range(0..2, "ff");
        if tampered.ciphertext == envelope.ciphertext {
            tampered.ciphertext.replace_range(0..2, "00");
        }
        assert!(open_backup(&tampered, "correct horse battery").is_err());
        // Short passwords never create a backup.
        assert!(create_backup_with_iterations(&payload(), "short", 1000).is_err());
    }
}
