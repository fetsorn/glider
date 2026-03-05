use crate::config::{expand_tilde, load_config};
use crate::database::{
    count_messages_for_conversation, create_schema, delete_conversation, insert_message, open_db,
};
use crate::parsers;
use crate::registry::{load_conversations, save_conversations};

pub fn run() {
    let config = load_config();
    let mut registry = load_conversations();

    let conn = match open_db() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error: failed to open database: {}", e);
            std::process::exit(1);
        }
    };

    if let Err(e) = create_schema(&conn) {
        eprintln!("Error: failed to create database schema: {}", e);
        std::process::exit(1);
    }

    let mut conversations_indexed = 0usize;
    let mut messages_added = 0usize;

    // Delete messages for entries that are no longer included but have data in DB
    for entry in registry.iter().filter(|e| e.status != "included") {
        if entry.indexed_count > 0 {
            match delete_conversation(&conn, &entry.ref_id) {
                Ok(n) => {
                    if n > 0 {
                        eprintln!("Removed {} messages for excluded conversation '{}'", n, entry.name);
                    }
                }
                Err(e) => eprintln!("Warning: failed to delete messages for '{}': {}", entry.name, e),
            }
        }
    }

    // Also clean up any DB entries for conversations not in registry as included
    // (handled above by indexed_count check)

    for entry in registry.iter_mut() {
        if entry.status != "included" {
            // Reset indexed count if it was removed
            entry.indexed_count = 0;
            continue;
        }

        // Find matching source
        let source = config
            .sources
            .iter()
            .find(|s| s.source_type == entry.source);

        let source = match source {
            Some(s) => s,
            None => {
                eprintln!(
                    "Warning: no source of type '{}' found in config for entry '{}'",
                    entry.source, entry.name
                );
                continue;
            }
        };

        let source_path = expand_tilde(&source.path);

        if !source_path.exists() {
            eprintln!("Warning: source path {:?} does not exist", source_path);
            continue;
        }

        // Parse conversation
        let conv_messages = match entry.source.as_str() {
            "claude-code" => {
                parsers::claude_code::parse(&source_path, &entry.ref_id)
                    .map(|c| (c.messages, c.name))
            }
            "claude-web" => {
                parsers::claude_web::parse(&source_path, &entry.ref_id)
                    .map(|c| (c.messages, c.name))
            }
            "markdown" => {
                parsers::markdown::parse(&source_path, &entry.ref_id)
                    .map(|c| (c.messages, c.name))
            }
            other => {
                eprintln!("Warning: unknown source type '{}', skipping", other);
                None
            }
        };

        let (messages, _conv_name) = match conv_messages {
            Some(m) => m,
            None => continue,
        };

        let message_count = messages.len();
        entry.message_count = message_count;

        if message_count > entry.indexed_count {
            let mut added = 0usize;
            for msg in &messages {
                match insert_message(&conn, msg) {
                    Ok(true) => added += 1,
                    Ok(false) => {}
                    Err(e) => eprintln!("Warning: failed to insert message '{}': {}", msg.id, e),
                }
            }

            // Re-count what's actually in the DB
            match count_messages_for_conversation(&conn, &entry.ref_id) {
                Ok(count) => entry.indexed_count = count,
                Err(e) => eprintln!("Warning: failed to count messages: {}", e),
            }

            if added > 0 {
                conversations_indexed += 1;
                messages_added += added;
            }
        }
    }

    save_conversations(&registry);

    println!(
        "Indexed {} conversation(s), added {} message(s).",
        conversations_indexed, messages_added
    );
}
