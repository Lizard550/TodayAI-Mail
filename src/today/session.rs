use std::path::{Path, PathBuf};

use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use hkdf::Hkdf;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::Sha256;

use crate::support::error::{AppError, AppResult};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct StoredSession {
    pub email: String,
    pub cookie: String,
    pub device_id: String,
    pub uid: String,
}

/// On disk envelope for the encrypted session. The plaintext session JSON
/// is sealed with ChaCha20-Poly1305 under a key derived with HKDF-SHA256
/// from the server api key, or from a generated local key file when no
/// api key is configured (loopback mode). Salt and nonce are random per
/// save, so two saves of the same session never look alike.
#[derive(Debug, Serialize, Deserialize)]
struct EncryptedSession {
    v: u32,
    alg: String,
    kdf: String,
    salt: String,
    nonce: String,
    ciphertext: String,
}

const ENVELOPE_VERSION: u32 = 1;
const HKDF_INFO: &[u8] = b"todayai-mail session encryption v1";

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

fn hex_decode(text: &str) -> Option<Vec<u8>> {
    let text = text.trim();
    if text.len() % 2 != 0 {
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

fn derive_key(secret: &[u8], salt: &[u8]) -> [u8; 32] {
    let hkdf = Hkdf::<Sha256>::new(Some(salt), secret);
    let mut key = [0u8; 32];
    hkdf.expand(HKDF_INFO, &mut key)
        .expect("32 bytes is a valid HKDF output length");
    key
}

fn encrypt_session(session: &StoredSession, secret: &[u8]) -> AppResult<String> {
    let plaintext = serde_json::to_vec(session)
        .map_err(|err| AppError::json(format!("the session could not be encoded: {}", err)))?;
    let mut salt = [0u8; 16];
    let mut nonce_bytes = [0u8; 12];
    rand::rngs::OsRng.fill_bytes(&mut salt);
    rand::rngs::OsRng.fill_bytes(&mut nonce_bytes);
    let key = derive_key(secret, &salt);
    let cipher = ChaCha20Poly1305::new(Key::from_slice(&key));
    let ciphertext = cipher
        .encrypt(Nonce::from_slice(&nonce_bytes), plaintext.as_ref())
        .map_err(|_| AppError::io(String::from("the session could not be encrypted")))?;
    let envelope = EncryptedSession {
        v: ENVELOPE_VERSION,
        alg: String::from("chacha20poly1305"),
        kdf: String::from("hkdf-sha256"),
        salt: hex_encode(&salt),
        nonce: hex_encode(&nonce_bytes),
        ciphertext: hex_encode(&ciphertext),
    };
    serde_json::to_string_pretty(&envelope)
        .map_err(|err| AppError::json(format!("the session could not be encoded: {}", err)))
}

fn decrypt_session(text: &str, secret: &[u8]) -> Option<StoredSession> {
    let envelope: EncryptedSession = serde_json::from_str(text).ok()?;
    if envelope.v != ENVELOPE_VERSION || envelope.alg != "chacha20poly1305" {
        return None;
    }
    let salt = hex_decode(&envelope.salt)?;
    let nonce = hex_decode(&envelope.nonce)?;
    let ciphertext = hex_decode(&envelope.ciphertext)?;
    if nonce.len() != 12 {
        return None;
    }
    let key = derive_key(secret, &salt);
    let cipher = ChaCha20Poly1305::new(Key::from_slice(&key));
    let plaintext = cipher
        .decrypt(Nonce::from_slice(&nonce), ciphertext.as_ref())
        .ok()?;
    serde_json::from_slice(&plaintext).ok()
}

fn write_private(path: &Path, text: &str) -> AppResult<()> {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    // Write to a sibling temp file and rename over the target so a crash
    // mid write never leaves a torn session behind.
    let tmp: PathBuf = path.with_extension("tmp");
    {
        use std::io::Write;
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options
            .open(&tmp)
            .map_err(|err| AppError::io(format!("the session could not be saved: {}", err)))?;
        file.write_all(text.as_bytes())
            .map_err(|err| AppError::io(format!("the session could not be saved: {}", err)))?;
        let _ = file.sync_all();
    }
    std::fs::rename(&tmp, path)
        .map_err(|err| AppError::io(format!("the session could not be saved: {}", err)))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

/// The local key used when no api key is configured. Generated once,
/// stored hex encoded with owner only permissions next to the session.
/// It protects the session file against being copied on its own; anyone
/// who can read both files can still decrypt, which is why setting an
/// api key is the stronger mode.
fn local_key(key_path: &Path, create: bool) -> Option<Vec<u8>> {
    if let Ok(text) = std::fs::read_to_string(key_path) {
        if let Some(bytes) = hex_decode(&text) {
            if bytes.len() >= 32 {
                return Some(bytes);
            }
        }
    }
    if !create {
        return None;
    }
    let mut bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    write_private(key_path, &hex_encode(&bytes)).ok()?;
    Some(bytes.to_vec())
}

/// Secret material for the primary encryption key: the api key when one
/// is configured, otherwise the generated local key.
fn primary_secret(api_key: &str, key_path: &Path, create_local: bool) -> Option<Vec<u8>> {
    let api_key = api_key.trim();
    if !api_key.is_empty() {
        return Some(api_key.as_bytes().to_vec());
    }
    local_key(key_path, create_local)
}

pub fn load_session(api_key: &str) -> Option<StoredSession> {
    load_session_from(
        Path::new(crate::support::consts::SESSION_FILE),
        Path::new(crate::support::consts::SESSION_KEY_FILE),
        api_key,
    )
}

pub fn load_session_from(path: &Path, key_path: &Path, api_key: &str) -> Option<StoredSession> {
    let text = std::fs::read_to_string(path).ok()?;
    // Encrypted with the current primary secret.
    if let Some(secret) = primary_secret(api_key, key_path, false) {
        if let Some(stored) = decrypt_session(&text, &secret) {
            return usable(stored);
        }
    }
    // Encrypted with the local key before an api key was configured:
    // decrypt with the local key, then rewrite under the api key so the
    // upgrade never logs the user out.
    if !api_key.trim().is_empty() {
        if let Some(local) = local_key(key_path, false) {
            if let Some(stored) = decrypt_session(&text, &local) {
                let stored = usable(stored)?;
                let _ = save_session_to(path, key_path, &stored, api_key);
                return Some(stored);
            }
        }
    }
    // Legacy plaintext session from before encryption existed: read it,
    // then rewrite it encrypted right away.
    if let Ok(stored) = serde_json::from_str::<StoredSession>(&text) {
        let stored = usable(stored)?;
        let _ = save_session_to(path, key_path, &stored, api_key);
        return Some(stored);
    }
    None
}

fn usable(stored: StoredSession) -> Option<StoredSession> {
    if stored.cookie.trim().is_empty() {
        None
    } else {
        Some(stored)
    }
}

pub fn save_session(session: &StoredSession, api_key: &str) -> AppResult<()> {
    save_session_to(
        Path::new(crate::support::consts::SESSION_FILE),
        Path::new(crate::support::consts::SESSION_KEY_FILE),
        session,
        api_key,
    )
}

pub fn save_session_to(
    path: &Path,
    key_path: &Path,
    session: &StoredSession,
    api_key: &str,
) -> AppResult<()> {
    let secret = primary_secret(api_key, key_path, true).ok_or_else(|| {
        AppError::io(String::from(
            "the local session key could not be created, so the session was not saved",
        ))
    })?;
    let text = encrypt_session(session, &secret)?;
    write_private(path, &text)
}

pub fn clear_session() {
    let _ = std::fs::remove_file(crate::support::consts::SESSION_FILE);
}

pub fn save_pending_email(email: &str) -> AppResult<()> {
    let path = Path::new(crate::support::consts::PENDING_FILE);
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(path, email.trim())
        .map_err(|err| AppError::io(format!("the pending email could not be saved: {}", err)))
}

pub fn load_pending_email() -> Option<String> {
    let text = std::fs::read_to_string(crate::support::consts::PENDING_FILE).ok()?;
    let trimmed = text.trim().to_string();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> StoredSession {
        StoredSession {
            email: String::from("name@gmail.com"),
            cookie: String::from("session-cookie-value-that-must-not-leak"),
            device_id: String::from("device-1"),
            uid: String::from("uid-1"),
        }
    }

    fn scratch(name: &str) -> (PathBuf, PathBuf) {
        let dir = std::env::temp_dir().join(format!(
            "todayai-mail-session-test-{}-{}",
            std::process::id(),
            name
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        (dir.join("login-state.json"), dir.join("session.key"))
    }

    #[test]
    fn encrypted_round_trip_and_no_plaintext_on_disk() {
        let (path, key_path) = scratch("roundtrip");
        save_session_to(&path, &key_path, &sample(), "the-api-key").unwrap();
        let on_disk = std::fs::read_to_string(&path).unwrap();
        assert!(!on_disk.contains("session-cookie-value-that-must-not-leak"));
        assert!(!on_disk.contains("name@gmail.com"));
        assert!(on_disk.contains("chacha20poly1305"));
        let loaded = load_session_from(&path, &key_path, "the-api-key").unwrap();
        assert_eq!(loaded, sample());
        // A wrong api key cannot open the session.
        assert!(load_session_from(&path, &key_path, "wrong-key").is_none());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
    }

    #[test]
    fn legacy_plaintext_session_migrates_to_encrypted() {
        let (path, key_path) = scratch("legacy");
        let plain = serde_json::to_string_pretty(&sample()).unwrap();
        std::fs::write(&path, plain).unwrap();
        let loaded = load_session_from(&path, &key_path, "the-api-key").unwrap();
        assert_eq!(loaded, sample());
        let on_disk = std::fs::read_to_string(&path).unwrap();
        assert!(!on_disk.contains("session-cookie-value-that-must-not-leak"));
        assert!(on_disk.contains("chacha20poly1305"));
        // And it still loads after migration.
        assert_eq!(
            load_session_from(&path, &key_path, "the-api-key").unwrap(),
            sample()
        );
    }

    #[test]
    fn empty_api_key_uses_local_key_and_upgrades_when_key_is_set() {
        let (path, key_path) = scratch("localkey");
        save_session_to(&path, &key_path, &sample(), "").unwrap();
        assert!(key_path.exists());
        let on_disk = std::fs::read_to_string(&path).unwrap();
        assert!(!on_disk.contains("session-cookie-value-that-must-not-leak"));
        assert_eq!(load_session_from(&path, &key_path, "").unwrap(), sample());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&key_path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        // Setting an api key later keeps the session and re-encrypts it
        // under the api key, so the local key alone no longer opens it.
        assert_eq!(
            load_session_from(&path, &key_path, "new-api-key").unwrap(),
            sample()
        );
        std::fs::remove_file(&key_path).unwrap();
        assert_eq!(
            load_session_from(&path, &key_path, "new-api-key").unwrap(),
            sample()
        );
    }
}
