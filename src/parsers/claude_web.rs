use crate::database::Message;
use serde_json::Value;
use std::io::Read;
use std::path::Path;

pub struct Conversation {
    pub id: String,
    pub name: String,
    pub messages: Vec<Message>,
}

pub fn parse(source_path: &Path, ref_id: &str) -> Option<Conversation> {
    let conversations_json = load_conversations_json(source_path)?;

    let conversations: Value = match serde_json::from_str(&conversations_json) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("Warning: failed to parse conversations.json: {}", e);
            return None;
        }
    };

    let arr = conversations.as_array()?;
    let conv = arr.iter().find(|c| {
        c.get("uuid").and_then(|v| v.as_str()) == Some(ref_id)
    })?;

    let name = conv.get("name")
        .and_then(|v| v.as_str())
        .unwrap_or(ref_id)
        .to_string();

    let chat_messages = conv.get("chat_messages")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let mut messages = vec![];
    for msg in &chat_messages {
        let uuid = msg.get("uuid").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let text = msg.get("text").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let sender_raw = msg.get("sender").and_then(|v| v.as_str()).unwrap_or("human");
        let sender = if sender_raw == "assistant" { "assistant" } else { "human" }.to_string();
        let timestamp = msg.get("created_at").and_then(|v| v.as_str()).unwrap_or("").to_string();

        if text.is_empty() {
            continue;
        }

        messages.push(Message {
            id: uuid,
            conversation_id: ref_id.to_string(),
            conversation_name: name.clone(),
            source: "claude-web".to_string(),
            sender,
            timestamp,
            content: text,
        });
    }

    Some(Conversation {
        id: ref_id.to_string(),
        name,
        messages,
    })
}

fn load_conversations_json(source_path: &Path) -> Option<String> {
    if source_path.is_dir() {
        let file_path = source_path.join("conversations.json");
        match std::fs::read_to_string(&file_path) {
            Ok(content) => Some(content),
            Err(e) => {
                eprintln!("Warning: cannot read conversations.json from {:?}: {}", source_path, e);
                None
            }
        }
    } else if source_path.is_file() {
        // Try as zip
        let file = match std::fs::File::open(source_path) {
            Ok(f) => f,
            Err(e) => {
                eprintln!("Warning: cannot open file {:?}: {}", source_path, e);
                return None;
            }
        };

        let mut archive = match zip::ZipArchive::new(file) {
            Ok(a) => a,
            Err(e) => {
                eprintln!("Warning: cannot open zip archive {:?}: {}", source_path, e);
                return None;
            }
        };

        for i in 0..archive.len() {
            let mut entry = match archive.by_index(i) {
                Ok(e) => e,
                Err(_) => continue,
            };
            if entry.name() == "conversations.json" || entry.name().ends_with("/conversations.json") {
                let mut content = String::new();
                if let Err(e) = entry.read_to_string(&mut content) {
                    eprintln!("Warning: failed to read conversations.json from zip: {}", e);
                    return None;
                }
                return Some(content);
            }
        }

        eprintln!("Warning: conversations.json not found in zip {:?}", source_path);
        None
    } else {
        eprintln!("Warning: source path {:?} does not exist or is not accessible", source_path);
        None
    }
}
