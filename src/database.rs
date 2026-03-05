use rusqlite::{Connection, Result, params};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug)]
pub struct Message {
    pub id: String,
    pub conversation_id: String,
    pub conversation_name: String,
    pub source: String,
    pub sender: String,
    pub timestamp: String,
    pub content: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SearchResult {
    pub conversation_id: String,
    pub conversation_name: String,
    pub source: String,
    pub sender: String,
    pub timestamp: String,
    pub snippet: String,
}

fn db_path() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("~/.local/share"))
        .join("glider")
        .join("search.db")
}

pub fn open_db() -> Result<Connection> {
    let path = db_path();

    // Ensure parent directory exists
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).ok();
    }

    Connection::open(&path)
}

pub fn open_db_readonly() -> Result<Connection> {
    let path = db_path();
    if !path.exists() {
        return Err(rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_CANTOPEN),
            Some(format!("Database not found at {:?}. Run 'glider index' first.", path)),
        ));
    }
    Connection::open(&path)
}

pub fn create_schema(conn: &Connection) -> Result<()> {
    conn.execute_batch("
        CREATE TABLE IF NOT EXISTS messages (
            id TEXT PRIMARY KEY,
            conversation_id TEXT NOT NULL,
            conversation_name TEXT NOT NULL,
            source TEXT NOT NULL,
            sender TEXT NOT NULL,
            timestamp TEXT NOT NULL,
            content TEXT NOT NULL
        );

        CREATE VIRTUAL TABLE IF NOT EXISTS messages_fts USING fts5(
            content,
            conversation_name,
            content='messages',
            content_rowid='rowid'
        );

        CREATE TRIGGER IF NOT EXISTS messages_ai AFTER INSERT ON messages BEGIN
            INSERT INTO messages_fts(rowid, content, conversation_name)
            VALUES (new.rowid, new.content, new.conversation_name);
        END;

        CREATE TRIGGER IF NOT EXISTS messages_ad AFTER DELETE ON messages BEGIN
            INSERT INTO messages_fts(messages_fts, rowid, content, conversation_name)
            VALUES ('delete', old.rowid, old.content, old.conversation_name);
        END;
    ")
}

pub fn insert_message(conn: &Connection, msg: &Message) -> Result<bool> {
    let rows_affected = conn.execute(
        "INSERT OR IGNORE INTO messages (id, conversation_id, conversation_name, source, sender, timestamp, content)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            msg.id,
            msg.conversation_id,
            msg.conversation_name,
            msg.source,
            msg.sender,
            msg.timestamp,
            msg.content,
        ],
    )?;
    Ok(rows_affected > 0)
}

pub fn delete_conversation(conn: &Connection, conversation_id: &str) -> Result<usize> {
    conn.execute(
        "DELETE FROM messages WHERE conversation_id = ?1",
        params![conversation_id],
    )
}

pub fn count_messages_for_conversation(conn: &Connection, conversation_id: &str) -> Result<usize> {
    conn.query_row(
        "SELECT COUNT(*) FROM messages WHERE conversation_id = ?1",
        params![conversation_id],
        |row| row.get::<_, i64>(0),
    ).map(|c| c as usize)
}

/// Truncate a UTF-8 string to at most `max_bytes` bytes, ending on a char boundary.
/// Use this instead of `&s[..n]` for any content that may contain non-ASCII characters
/// (user text, Claude Web messages, Cyrillic, CJK, etc.).
fn truncate_to_bytes(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = 0;
    for (i, _) in s.char_indices() {
        if i > max_bytes {
            break;
        }
        end = i;
    }
    &s[..end]
}

pub fn search(conn: &Connection, query: &str, limit: usize) -> Result<Vec<SearchResult>> {
    let sql = "
        SELECT m.conversation_id, m.conversation_name, m.source, m.sender, m.timestamp, m.content
        FROM messages_fts
        JOIN messages m ON m.rowid = messages_fts.rowid
        WHERE messages_fts MATCH ?1
        ORDER BY bm25(messages_fts)
        LIMIT ?2
    ";

    let mut stmt = conn.prepare(sql)?;
    let results = stmt.query_map(params![query, limit as i64], |row| {
        let content: String = row.get(5)?;
        let snippet = if content.len() > 300 {
            format!("{}...", truncate_to_bytes(&content, 297))
        } else {
            content
        };
        Ok(SearchResult {
            conversation_id: row.get(0)?,
            conversation_name: row.get(1)?,
            source: row.get(2)?,
            sender: row.get(3)?,
            timestamp: row.get(4)?,
            snippet,
        })
    })?;

    let mut out = vec![];
    for r in results {
        match r {
            Ok(sr) => out.push(sr),
            Err(e) => eprintln!("Warning: error reading search result: {}", e),
        }
    }
    Ok(out)
}
