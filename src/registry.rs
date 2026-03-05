use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ConversationEntry {
    pub id: String,
    pub source: String,
    #[serde(rename = "ref")]
    pub ref_id: String,
    pub name: String,
    pub message_count: usize,
    pub indexed_count: usize,
    pub date_range: String,
    pub status: String,
}

fn registry_path() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("~/.local/share"))
        .join("glider")
        .join("conversations.json")
}

pub fn load_conversations() -> Vec<ConversationEntry> {
    let path = registry_path();

    if !path.exists() {
        eprintln!("Warning: registry file not found at {:?}, using empty registry", path);
        return vec![];
    }

    match std::fs::read_to_string(&path) {
        Ok(content) => match serde_json::from_str(&content) {
            Ok(entries) => entries,
            Err(e) => {
                eprintln!("Warning: failed to parse registry file: {}", e);
                vec![]
            }
        },
        Err(e) => {
            eprintln!("Warning: failed to read registry file: {}", e);
            vec![]
        }
    }
}

pub fn save_conversations(entries: &[ConversationEntry]) {
    let path = registry_path();

    // Ensure parent directory exists
    if let Some(parent) = path.parent() {
        if let Err(e) = std::fs::create_dir_all(parent) {
            eprintln!("Error: failed to create registry directory: {}", e);
            return;
        }
    }

    match serde_json::to_string_pretty(entries) {
        Ok(content) => {
            if let Err(e) = std::fs::write(&path, content) {
                eprintln!("Error: failed to write registry file: {}", e);
            }
        }
        Err(e) => {
            eprintln!("Error: failed to serialize registry: {}", e);
        }
    }
}
