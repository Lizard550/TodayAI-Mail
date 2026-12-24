use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde_json::{json, Value};

/// Append only audit trail for /api access, one JSON object per line in
/// database/audit.jsonl. Entries carry time, client ip, method, path,
/// which key identity was used (full, readonly or rejected) and the
/// response status. Key values, request bodies, email content and login
/// codes are never recorded. The file rotates to audit.jsonl.1 once it
/// passes the size cap, keeping one previous generation.
const MAX_AUDIT_BYTES: u64 = 1024 * 1024;

static AUDIT_LOCK: Mutex<()> = Mutex::new(());

pub fn record(
    ip: &str,
    forwarded_for: Option<&str>,
    method: &str,
    path: &str,
    key_identity: &str,
    status: u16,
) {
    let entry = json!({
        "time": chrono::Local::now().to_rfc3339(),
        "ip": ip,
        "forwarded_for": forwarded_for,
        "method": method,
        "path": path,
        "key": key_identity,
        "status": status
    });
    record_to(
        Path::new(crate::support::consts::AUDIT_FILE),
        &entry,
        MAX_AUDIT_BYTES,
    );
}

fn rotated_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".1");
    PathBuf::from(name)
}

fn record_to(path: &Path, entry: &Value, max_bytes: u64) {
    let _guard = match AUDIT_LOCK.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(meta) = std::fs::metadata(path) {
        if meta.len() >= max_bytes {
            let _ = std::fs::rename(path, rotated_path(path));
        }
    }
    let mut options = std::fs::OpenOptions::new();
    options.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    if let Ok(mut file) = options.open(path) {
        let _ = writeln!(file, "{}", entry);
    }
}

/// Newest first, reading the current file and then the rotated one.
pub fn recent(limit: usize) -> Vec<Value> {
    recent_from(Path::new(crate::support::consts::AUDIT_FILE), limit)
}

fn recent_from(path: &Path, limit: usize) -> Vec<Value> {
    let mut entries: Vec<Value> = Vec::new();
    for candidate in [rotated_path(path), path.to_path_buf()] {
        if let Ok(text) = std::fs::read_to_string(&candidate) {
            for line in text.lines() {
                if let Ok(value) = serde_json::from_str::<Value>(line) {
                    entries.push(value);
                }
            }
        }
    }
    entries.reverse();
    entries.truncate(limit.max(1));
    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "todayai-mail-audit-test-{}-{}",
            std::process::id(),
            name
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("audit.jsonl")
    }

    #[test]
    fn entries_are_recorded_without_key_values_and_read_back_newest_first() {
        let path = scratch("record");
        for (identity, status) in [("rejected", 401), ("readonly", 200), ("full", 200)] {
            let entry = json!({
                "time": "2026-12-24T15:00:00+07:00",
                "ip": "127.0.0.1",
                "forwarded_for": null,
                "method": "GET",
                "path": "/api/session",
                "key": identity,
                "status": status
            });
            record_to(&path, &entry, MAX_AUDIT_BYTES);
        }
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(!text.contains("secret"));
        let entries = recent_from(&path, 10);
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0]["key"], "full");
        assert_eq!(entries[2]["key"], "rejected");
        assert_eq!(entries[2]["status"], 401);
        assert_eq!(recent_from(&path, 2).len(), 2);
    }

    #[test]
    fn the_file_rotates_past_the_size_cap() {
        let path = scratch("rotate");
        let entry = json!({ "key": "full", "status": 200, "path": "/api/session" });
        // Tiny cap so the second write rotates the first generation away.
        record_to(&path, &entry, 10);
        record_to(&path, &entry, 10);
        assert!(rotated_path(&path).exists());
        // Both generations are still readable through recent().
        assert_eq!(recent_from(&path, 10).len(), 2);
    }
}
