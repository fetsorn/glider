use crate::database::Message;
use serde_json::Value;
use std::path::Path;

pub struct Conversation {
    pub id: String,
    pub name: String,
    pub messages: Vec<Message>,
}

pub fn parse(source_path: &Path, ref_id: &str) -> Option<Conversation> {
    // source_path is the base directory, ref_id is the session UUID
    // Sessions are in subdirectories (encoded project paths)
    let mut session_file: Option<std::path::PathBuf> = None;

    let read_dir = match std::fs::read_dir(source_path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Warning: cannot read claude-code source dir {:?}: {}", source_path, e);
            return None;
        }
    };

    for entry in read_dir.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let candidate = path.join(format!("{}.jsonl", ref_id));
            if candidate.exists() {
                session_file = Some(candidate);
                break;
            }
        }
    }

    let session_file = match session_file {
        Some(f) => f,
        None => {
            eprintln!("Warning: session file for ref '{}' not found in {:?}", ref_id, source_path);
            return None;
        }
    };

    parse_session_file(&session_file, ref_id)
}

pub fn parse_session_file(file_path: &Path, session_id: &str) -> Option<Conversation> {
    let content = match std::fs::read_to_string(file_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Warning: cannot read session file {:?}: {}", file_path, e);
            return None;
        }
    };

    let mut messages = vec![];
    let mut conversation_name = String::new();
    let mut first_message_text = String::new();
    let mut cwd: Option<String> = None;

    for (line_num, line) in content.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let obj: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("Warning: invalid JSON on line {} of {:?}: {}", line_num + 1, file_path, e);
                continue;
            }
        };

        // Capture cwd from first message that has it
        if cwd.is_none() {
            if let Some(c) = obj.get("cwd").and_then(|v| v.as_str()) {
                cwd = Some(c.to_string());
            }
        }

        let msg_type = obj.get("type").and_then(|v| v.as_str()).unwrap_or("");
        if msg_type != "user" && msg_type != "assistant" {
            continue;
        }

        let uuid = obj.get("uuid").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let timestamp = obj.get("timestamp").and_then(|v| v.as_str()).unwrap_or("").to_string();

        let message_content = obj.get("message").and_then(|m| m.get("content"));

        let text = if msg_type == "user" {
            // content is a string
            match message_content {
                Some(Value::String(s)) => s.clone(),
                Some(Value::Array(arr)) => {
                    // sometimes user content is also an array
                    extract_text_from_blocks(arr)
                }
                _ => continue,
            }
        } else {
            // assistant: content is array of blocks
            match message_content {
                Some(Value::Array(arr)) => {
                    let t = extract_text_from_blocks(arr);
                    if t.is_empty() {
                        continue;
                    }
                    t
                }
                _ => continue,
            }
        };

        if text.is_empty() {
            continue;
        }

        // Capture first user message text for naming
        if msg_type == "user" && first_message_text.is_empty() {
            first_message_text = text.clone();
        }

        messages.push(Message {
            id: uuid,
            conversation_id: session_id.to_string(),
            conversation_name: String::new(), // filled in after
            source: "claude-code".to_string(),
            sender: if msg_type == "user" { "human".to_string() } else { "assistant".to_string() },
            timestamp,
            content: text,
        });
    }

    if let Some(ref cwd_val) = cwd {
        let project = basename(cwd_val);
        let msg_truncated = truncate(&first_message_text, 50);
        if !msg_truncated.is_empty() {
            conversation_name = format!("{} \u{2014} {}", project, msg_truncated);
        } else {
            conversation_name = project.to_string();
        }
    } else if !first_message_text.is_empty() {
        conversation_name = truncate(&first_message_text, 60);
    }

    if conversation_name.is_empty() {
        conversation_name = session_id[..8.min(session_id.len())].to_string();
    }

    // Fill in conversation name
    for msg in &mut messages {
        msg.conversation_name = conversation_name.clone();
    }

    Some(Conversation {
        id: session_id.to_string(),
        name: conversation_name,
        messages,
    })
}

fn extract_text_from_blocks(blocks: &[Value]) -> String {
    let mut parts = vec![];
    for block in blocks {
        let block_type = block.get("type").and_then(|v| v.as_str()).unwrap_or("");
        if block_type == "text" {
            if let Some(text) = block.get("text").and_then(|v| v.as_str()) {
                parts.push(text.to_string());
            }
        }
        // skip tool_use, tool_result, thinking
    }
    parts.join("\n")
}

fn truncate(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        s.chars().take(max_chars).collect()
    }
}

fn basename(path: &str) -> &str {
    path.trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or(path)
}
