use crate::database::Message;
use sha2::{Digest, Sha256};
use std::path::Path;
use std::time::UNIX_EPOCH;

pub struct Conversation {
    pub id: String,
    pub name: String,
    pub messages: Vec<Message>,
}

pub fn parse(source_path: &Path, ref_id: &str) -> Option<Conversation> {
    let content = match std::fs::read_to_string(source_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Warning: cannot read markdown file {:?}: {}", source_path, e);
            return None;
        }
    };

    let timestamp = match std::fs::metadata(source_path) {
        Ok(meta) => {
            match meta.modified() {
                Ok(mtime) => {
                    let secs = mtime.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
                    format_timestamp(secs)
                }
                Err(_) => String::new(),
            }
        }
        Err(_) => String::new(),
    };

    let name = source_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(ref_id)
        .to_string();

    let msg_id = sha256_prefix(ref_id);

    let message = Message {
        id: msg_id,
        conversation_id: ref_id.to_string(),
        conversation_name: name.clone(),
        source: "markdown".to_string(),
        sender: "human".to_string(),
        timestamp,
        content,
    };

    Some(Conversation {
        id: ref_id.to_string(),
        name,
        messages: vec![message],
    })
}

fn sha256_prefix(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    let result = hasher.finalize();
    hex::encode(&result[..8]) // 16 hex chars from first 8 bytes
}

fn format_timestamp(secs: u64) -> String {
    // Simple ISO-like format: YYYY-MM-DDTHH:MM:SSZ
    let secs = secs as i64;
    let days = secs / 86400;
    let rem = secs % 86400;
    let hours = rem / 3600;
    let minutes = (rem % 3600) / 60;
    let seconds = rem % 60;

    // Days since Unix epoch to date
    let (year, month, day) = days_to_date(days);

    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        year, month, day, hours, minutes, seconds
    )
}

fn days_to_date(days: i64) -> (i64, i64, i64) {
    // Algorithm from https://howardhinnant.github.io/date_algorithms.html
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d)
}
