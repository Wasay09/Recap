use crate::models::{AppSettings, CatchupBrief, PriorityLevel, SourceItem, SourceKind, WindowPos};
use rusqlite::{params, Connection, OptionalExtension};
use std::collections::HashSet;
use std::path::Path;
use std::sync::Mutex;

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn open(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed creating data directory: {e}"))?;
        }
        let conn = Connection::open(path).map_err(|e| format!("SQLite open failed: {e}"))?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.init_schema()?;
        Ok(db)
    }

    fn init_schema(&self) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|_| "DB lock poisoned")?;
        conn.execute_batch(
            r#"
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;

            CREATE TABLE IF NOT EXISTS kv (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS dismissed_items (
                id TEXT PRIMARY KEY,
                dismissed_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS items (
                id TEXT PRIMARY KEY,
                source TEXT NOT NULL,
                channel_or_folder TEXT NOT NULL,
                sender TEXT NOT NULL,
                title TEXT NOT NULL,
                preview TEXT NOT NULL,
                timestamp TEXT NOT NULL,
                url TEXT NOT NULL,
                priority TEXT NOT NULL,
                score INTEGER NOT NULL,
                tags_json TEXT NOT NULL,
                is_mention INTEGER NOT NULL,
                is_dm INTEGER NOT NULL
            );

            CREATE VIRTUAL TABLE IF NOT EXISTS items_fts USING fts5(
                id UNINDEXED,
                sender,
                channel_or_folder,
                title,
                preview
            );
            "#,
        )
        .map_err(|e| format!("SQLite schema error: {e}"))?;
        Ok(())
    }

    pub fn load_settings(&self) -> AppSettings {
        let raw = self.get_kv("settings").ok().flatten();
        raw.and_then(|s| serde_json::from_str::<AppSettings>(&s).ok())
            .unwrap_or_default()
    }

    pub fn save_settings(&self, settings: &AppSettings) -> Result<(), String> {
        let json = serde_json::to_string(settings)
            .map_err(|e| format!("Settings serialize error: {e}"))?;
        self.set_kv("settings", &json)
    }

    pub fn load_brief(&self) -> Option<CatchupBrief> {
        let raw = self.get_kv("last_brief").ok().flatten()?;
        serde_json::from_str::<CatchupBrief>(&raw).ok()
    }

    pub fn save_brief(&self, brief: &CatchupBrief) -> Result<(), String> {
        let json =
            serde_json::to_string(brief).map_err(|e| format!("Brief serialize error: {e}"))?;
        self.set_kv("last_brief", &json)
    }

    pub fn get_window_pos(&self, mode: &str) -> Option<WindowPos> {
        let key = format!("win_pos_{mode}");
        let raw = self.get_kv(&key).ok().flatten()?;
        serde_json::from_str::<WindowPos>(&raw).ok()
    }

    pub fn set_window_pos(&self, mode: &str, pos: &WindowPos) {
        if let Ok(json) = serde_json::to_string(pos) {
            let _ = self.set_kv(&format!("win_pos_{mode}"), &json);
        }
    }

    pub fn get_cursor(&self, key: &str) -> Option<String> {
        self.get_kv(&format!("cursor_{key}")).ok().flatten()
    }

    pub fn set_cursor(&self, key: &str, value: &str) {
        let _ = self.set_kv(&format!("cursor_{key}"), value);
    }

    pub fn get_dismissed_ids(&self) -> HashSet<String> {
        let Ok(conn) = self.conn.lock() else {
            return HashSet::new();
        };
        let Ok(mut stmt) = conn.prepare("SELECT id FROM dismissed_items") else {
            return HashSet::new();
        };
        let rows = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .ok()
            .into_iter()
            .flatten();
        rows.filter_map(Result::ok).collect()
    }

    pub fn set_dismissed(&self, id: &str, dismissed: bool) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|_| "DB lock poisoned")?;
        if dismissed {
            conn.execute(
                "INSERT OR REPLACE INTO dismissed_items (id, dismissed_at) VALUES (?1, ?2)",
                params![id, chrono::Utc::now().to_rfc3339()],
            )
            .map_err(|e| format!("Failed dismissing item: {e}"))?;
        } else {
            conn.execute("DELETE FROM dismissed_items WHERE id = ?1", params![id])
                .map_err(|e| format!("Failed restoring item: {e}"))?;
        }
        Ok(())
    }

    pub fn replace_items(&self, items: &[SourceItem]) -> Result<(), String> {
        let mut conn = self.conn.lock().map_err(|_| "DB lock poisoned")?;
        let tx = conn
            .transaction()
            .map_err(|e| format!("SQLite transaction failed: {e}"))?;

        tx.execute("DELETE FROM items", [])
            .map_err(|e| format!("Failed clearing items: {e}"))?;
        tx.execute("DELETE FROM items_fts", [])
            .map_err(|e| format!("Failed clearing FTS index: {e}"))?;

        for item in items {
            let source_str = match item.source {
                SourceKind::Outlook => "outlook",
                SourceKind::Teams => "teams",
            };
            let priority_str = match item.priority {
                PriorityLevel::Critical => "critical",
                PriorityLevel::High => "high",
                PriorityLevel::Normal => "normal",
            };
            let tags_json = serde_json::to_string(&item.tags).unwrap_or_else(|_| "[]".to_string());
            tx.execute(
                r#"INSERT INTO items
                   (id, source, channel_or_folder, sender, title, preview, timestamp, url, priority, score, tags_json, is_mention, is_dm)
                   VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)"#,
                params![
                    item.id,
                    source_str,
                    item.channel_or_folder,
                    item.sender,
                    item.title,
                    item.preview,
                    item.timestamp,
                    item.url,
                    priority_str,
                    item.score,
                    tags_json,
                    item.is_mention as i32,
                    item.is_dm as i32
                ],
            )
            .map_err(|e| format!("Failed inserting item: {e}"))?;

            tx.execute(
                "INSERT INTO items_fts (id, sender, channel_or_folder, title, preview) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    item.id,
                    item.sender,
                    item.channel_or_folder,
                    item.title,
                    item.preview
                ],
            )
            .map_err(|e| format!("Failed indexing item: {e}"))?;
        }

        tx.commit().map_err(|e| format!("SQLite commit failed: {e}"))
    }

    pub fn search_items(&self, query: &str, limit: usize) -> Vec<SourceItem> {
        let dismissed = self.get_dismissed_ids();
        let Ok(conn) = self.conn.lock() else {
            return Vec::new();
        };

        let cleaned_tokens: Vec<String> = query
            .split_whitespace()
            .filter_map(|t| {
                let c: String = t.chars().filter(|ch| ch.is_alphanumeric()).collect();
                if c.len() >= 2 {
                    Some(format!("{c}*"))
                } else {
                    None
                }
            })
            .collect();

        if cleaned_tokens.is_empty() {
            return self.load_all_items_inner(&conn, &dismissed, limit);
        }

        let match_expr = cleaned_tokens.join(" OR ");
        let sql = r#"
            SELECT i.id, i.source, i.channel_or_folder, i.sender, i.title, i.preview,
                   i.timestamp, i.url, i.priority, i.score, i.tags_json, i.is_mention, i.is_dm
            FROM items_fts f
            JOIN items i ON i.id = f.id
            WHERE items_fts MATCH ?1
            ORDER BY bm25(items_fts), i.score DESC
            LIMIT ?2
        "#;

        let Ok(mut stmt) = conn.prepare(sql) else {
            return self.load_all_items_inner(&conn, &dismissed, limit);
        };
        let rows = stmt
            .query_map(params![match_expr, limit as i64], |row| {
                Self::row_to_item(row, &dismissed)
            })
            .ok();

        match rows {
            Some(iter) => {
                let found: Vec<SourceItem> = iter.filter_map(Result::ok).collect();
                if found.is_empty() {
                    self.load_all_items_inner(&conn, &dismissed, limit)
                } else {
                    found
                }
            }
            None => self.load_all_items_inner(&conn, &dismissed, limit),
        }
    }

    pub fn clear_cache(&self) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|_| "DB lock poisoned")?;
        conn.execute_batch(
            r#"
            DELETE FROM items;
            DELETE FROM items_fts;
            DELETE FROM dismissed_items;
            DELETE FROM kv WHERE key = 'last_brief' OR key LIKE 'cursor_%';
            "#,
        )
        .map_err(|e| format!("Failed clearing cache: {e}"))
    }

    fn load_all_items_inner(
        &self,
        conn: &Connection,
        dismissed: &HashSet<String>,
        limit: usize,
    ) -> Vec<SourceItem> {
        let Ok(mut stmt) = conn.prepare(
            r#"SELECT id, source, channel_or_folder, sender, title, preview,
                      timestamp, url, priority, score, tags_json, is_mention, is_dm
               FROM items ORDER BY score DESC LIMIT ?1"#,
        ) else {
            return Vec::new();
        };
        stmt.query_map(params![limit as i64], |row| Self::row_to_item(row, dismissed))
            .ok()
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .collect()
    }

    fn row_to_item(row: &rusqlite::Row<'_>, dismissed: &HashSet<String>) -> rusqlite::Result<SourceItem> {
        let id: String = row.get(0)?;
        let source_str: String = row.get(1)?;
        let priority_str: String = row.get(8)?;
        let tags_json: String = row.get(10)?;
        let is_dismissed = dismissed.contains(&id);

        Ok(SourceItem {
            id,
            source: if source_str == "outlook" {
                SourceKind::Outlook
            } else {
                SourceKind::Teams
            },
            channel_or_folder: row.get(2)?,
            sender: row.get(3)?,
            title: row.get(4)?,
            preview: row.get(5)?,
            timestamp: row.get(6)?,
            url: row.get(7)?,
            priority: match priority_str.as_str() {
                "critical" => PriorityLevel::Critical,
                "high" => PriorityLevel::High,
                _ => PriorityLevel::Normal,
            },
            score: row.get::<_, i64>(9)?.max(0) as u32,
            tags: serde_json::from_str(&tags_json).unwrap_or_default(),
            is_mention: row.get::<_, i32>(11)? != 0,
            is_dm: row.get::<_, i32>(12)? != 0,
            dismissed: is_dismissed,
        })
    }

    fn get_kv(&self, key: &str) -> Result<Option<String>, String> {
        let conn = self.conn.lock().map_err(|_| "DB lock poisoned")?;
        conn.query_row("SELECT value FROM kv WHERE key = ?1", params![key], |row| {
            row.get(0)
        })
        .optional()
        .map_err(|e| format!("KV read error: {e}"))
    }

    fn set_kv(&self, key: &str, value: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|_| "DB lock poisoned")?;
        conn.execute(
            "INSERT OR REPLACE INTO kv (key, value) VALUES (?1, ?2)",
            params![key, value],
        )
        .map_err(|e| format!("KV write error: {e}"))?;
        Ok(())
    }
}
