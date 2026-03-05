use crate::config::{expand_tilde, load_config};
use crate::registry::{load_conversations, save_conversations, ConversationEntry};
use serde_json::Value;
use std::io::Read;
use std::path::Path;

struct DiscoveredConversation {
    source: String,
    ref_id: String,
    name: String,
    message_count: usize,
    date_range: String,
}

pub fn run(_list: bool, refresh: bool) {
    let config = load_config();
    let mut registry = load_conversations();

    let mut discovered: Vec<DiscoveredConversation> = vec![];

    for source in &config.sources {
        let source_path = expand_tilde(&source.path);

        if !source_path.exists() {
            eprintln!(
                "Warning: source path {:?} does not exist, skipping",
                source_path
            );
            continue;
        }

        match source.source_type.as_str() {
            "claude-code" => {
                let mut convs = scan_claude_code(&source_path);
                discovered.append(&mut convs);
            }
            "claude-web" => {
                let mut convs = scan_claude_web(&source_path);
                discovered.append(&mut convs);
            }
            "markdown" => {
                if let Some(conv) = scan_markdown(&source_path) {
                    discovered.push(conv);
                }
            }
            other => {
                eprintln!("Warning: unknown source type '{}', skipping", other);
            }
        }
    }

    // Add new conversations to registry (dedup by ref_id), or refresh existing entries
    for conv in discovered {
        if refresh {
            if let Some(entry) = registry.iter_mut().find(|e| e.ref_id == conv.ref_id) {
                entry.name = conv.name;
                entry.message_count = conv.message_count;
                entry.date_range = conv.date_range;
                continue;
            }
        } else {
            let already_in_registry = registry.iter().any(|e| e.ref_id == conv.ref_id);
            if already_in_registry {
                continue;
            }
        }

        let prefix = source_type_prefix(&conv.source);
        let next_num = next_id_number(&registry, prefix);
        let id = format!("{}-{:02}", prefix, next_num);

        registry.push(ConversationEntry {
            id,
            source: conv.source,
            ref_id: conv.ref_id,
            name: conv.name,
            message_count: conv.message_count,
            indexed_count: 0,
            date_range: conv.date_range,
            status: "new".to_string(),
        });
    }

    save_conversations(&registry);

    match serde_json::to_string_pretty(&registry) {
        Ok(json) => println!("{}", json),
        Err(e) => {
            eprintln!("Error: failed to serialize registry: {}", e);
            std::process::exit(1);
        }
    }
}

fn source_type_prefix(source_type: &str) -> &'static str {
    match source_type {
        "claude-web" => "cw",
        "claude-code" => "cc",
        "markdown" => "md",
        _ => "xx",
    }
}

fn next_id_number(registry: &[ConversationEntry], prefix: &str) -> usize {
    let mut max = 0usize;
    for entry in registry {
        if let Some(rest) = entry.id.strip_prefix(&format!("{}-", prefix)) {
            if let Ok(n) = rest.parse::<usize>() {
                if n > max {
                    max = n;
                }
            }
        }
    }
    max + 1
}

// --- claude-code scanner ---

fn scan_claude_code(source_path: &Path) -> Vec<DiscoveredConversation> {
    let mut result = vec![];
    scan_claude_code_dir(source_path, &mut result);
    result
}

fn scan_claude_code_dir(dir: &Path, result: &mut Vec<DiscoveredConversation>) {
    let read_dir = match std::fs::read_dir(dir) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Warning: cannot read directory {:?}: {}", dir, e);
            return;
        }
    };

    for entry in read_dir.flatten() {
        let path = entry.path();
        if path.is_dir() {
            scan_claude_code_dir(&path, result);
        } else if path.is_file() {
            if path.extension().and_then(|e| e.to_str()) == Some("jsonl") {
                if let Some(conv) = parse_claude_code_file(&path) {
                    result.push(conv);
                }
            }
        }
    }
}

fn parse_claude_code_file(file_path: &Path) -> Option<DiscoveredConversation> {
    let session_id = file_path.file_stem()?.to_str()?.to_string();

    let content = match std::fs::read_to_string(file_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Warning: cannot read session file {:?}: {}", file_path, e);
            return None;
        }
    };

    let mut conversation_name = String::new();
    let mut first_message_text = String::new();
    let mut cwd: Option<String> = None;
    let mut message_count = 0usize;
    let mut min_timestamp: Option<String> = None;
    let mut max_timestamp: Option<String> = None;

    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let obj: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(_) => continue,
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

        message_count += 1;

        let timestamp = obj
            .get("timestamp")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        if !timestamp.is_empty() {
            match (&min_timestamp, &max_timestamp) {
                (None, _) => {
                    min_timestamp = Some(timestamp.clone());
                    max_timestamp = Some(timestamp);
                }
                (Some(min), Some(max)) => {
                    if timestamp < *min {
                        min_timestamp = Some(timestamp.clone());
                    }
                    if timestamp > *max {
                        max_timestamp = Some(timestamp);
                    }
                }
                _ => {}
            }
        }

        // Extract name from first user message
        if msg_type == "user" && first_message_text.is_empty() {
            let message_content = obj.get("message").and_then(|m| m.get("content"));
            let text = match message_content {
                Some(Value::String(s)) => s.clone(),
                Some(Value::Array(arr)) => extract_text_from_blocks(arr),
                _ => String::new(),
            };
            if !text.is_empty() {
                first_message_text = text;
            }
        }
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

    let date_range = match (min_timestamp, max_timestamp) {
        (Some(min), Some(max)) => {
            let min_date = &min[..10.min(min.len())];
            let max_date = &max[..10.min(max.len())];
            format!("{} — {}", min_date, max_date)
        }
        _ => String::new(),
    };

    Some(DiscoveredConversation {
        source: "claude-code".to_string(),
        ref_id: session_id,
        name: conversation_name,
        message_count,
        date_range,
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

// --- claude-web scanner ---

fn scan_claude_web(source_path: &Path) -> Vec<DiscoveredConversation> {
    let conversations_json = match load_conversations_json(source_path) {
        Some(s) => s,
        None => return vec![],
    };

    let conversations: Value = match serde_json::from_str(&conversations_json) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("Warning: failed to parse conversations.json: {}", e);
            return vec![];
        }
    };

    let arr = match conversations.as_array() {
        Some(a) => a,
        None => return vec![],
    };

    let mut result = vec![];

    for conv in arr {
        let ref_id = match conv.get("uuid").and_then(|v| v.as_str()) {
            Some(u) => u.to_string(),
            None => continue,
        };

        let name = conv
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or(&ref_id)
            .to_string();

        let chat_messages = conv
            .get("chat_messages")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();

        let message_count = chat_messages.len();

        let mut min_ts: Option<String> = None;
        let mut max_ts: Option<String> = None;

        for msg in &chat_messages {
            let ts = msg
                .get("created_at")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if ts.is_empty() {
                continue;
            }
            match (&min_ts, &max_ts) {
                (None, _) => {
                    min_ts = Some(ts.clone());
                    max_ts = Some(ts);
                }
                (Some(min), Some(max)) => {
                    if ts < *min {
                        min_ts = Some(ts.clone());
                    }
                    if ts > *max {
                        max_ts = Some(ts);
                    }
                }
                _ => {}
            }
        }

        let date_range = match (min_ts, max_ts) {
            (Some(min), Some(max)) => {
                let min_date = &min[..10.min(min.len())];
                let max_date = &max[..10.min(max.len())];
                format!("{} — {}", min_date, max_date)
            }
            _ => String::new(),
        };

        result.push(DiscoveredConversation {
            source: "claude-web".to_string(),
            ref_id,
            name,
            message_count,
            date_range,
        });
    }

    result
}

fn load_conversations_json(source_path: &Path) -> Option<String> {
    if source_path.is_dir() {
        let file_path = source_path.join("conversations.json");
        match std::fs::read_to_string(&file_path) {
            Ok(content) => Some(content),
            Err(e) => {
                eprintln!(
                    "Warning: cannot read conversations.json from {:?}: {}",
                    source_path, e
                );
                None
            }
        }
    } else if source_path.is_file() {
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
                eprintln!(
                    "Warning: cannot open zip archive {:?}: {}",
                    source_path, e
                );
                return None;
            }
        };

        for i in 0..archive.len() {
            let mut entry = match archive.by_index(i) {
                Ok(e) => e,
                Err(_) => continue,
            };
            if entry.name() == "conversations.json"
                || entry.name().ends_with("/conversations.json")
            {
                let mut content = String::new();
                if let Err(e) = entry.read_to_string(&mut content) {
                    eprintln!(
                        "Warning: failed to read conversations.json from zip: {}",
                        e
                    );
                    return None;
                }
                return Some(content);
            }
        }

        eprintln!(
            "Warning: conversations.json not found in zip {:?}",
            source_path
        );
        None
    } else {
        eprintln!(
            "Warning: source path {:?} does not exist or is not accessible",
            source_path
        );
        None
    }
}

// --- markdown scanner ---

fn scan_markdown(source_path: &Path) -> Option<DiscoveredConversation> {
    let ref_id = source_path.to_string_lossy().to_string();

    let content = match std::fs::read_to_string(source_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!(
                "Warning: cannot read markdown file {:?}: {}",
                source_path, e
            );
            return None;
        }
    };

    let name = content
        .lines()
        .find(|l| !l.trim().is_empty())
        .map(|l| l.to_string())
        .unwrap_or_else(|| {
            source_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(&ref_id)
                .to_string()
        });

    Some(DiscoveredConversation {
        source: "markdown".to_string(),
        ref_id,
        name,
        message_count: 1,
        date_range: String::new(),
    })
}
