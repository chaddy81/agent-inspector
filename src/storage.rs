use crate::models::{Message, MessageRole, Session};
use rusqlite::{params, Connection, Result};
use std::path::Path;

pub struct Storage {
    conn: Connection,
}

impl Storage {
    pub fn new(db_path: &Path) -> Result<Self> {
        let conn = Connection::open(db_path)?;
        let storage = Storage { conn };
        storage.initialize_schema()?;
        Ok(storage)
    }

    fn initialize_schema(&self) -> Result<()> {
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS sessions (
                id TEXT PRIMARY KEY,
                source TEXT,
                agent_type TEXT,
                started_at INTEGER,
                ended_at INTEGER,
                total_cost REAL,
                message_count INTEGER
            )",
            [],
        )?;

        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS messages (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                session_id TEXT,
                role TEXT,
                content TEXT,
                timestamp INTEGER,
                tool_name TEXT,
                tool_args TEXT
            )",
            [],
        )?;

        self.conn.execute(
            "CREATE VIRTUAL TABLE IF NOT EXISTS messages_fts USING fts5(
                content,
                content=messages,
                content_rowid=id
            )",
            [],
        )?;

        self.conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_sessions_agent ON sessions(agent_type)",
            [],
        )?;

        self.conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_messages_session ON messages(session_id)",
            [],
        )?;

        Ok(())
    }

    pub fn store_session(&mut self, session: &Session) -> Result<()> {
        let tx = self.conn.transaction()?;

        tx.execute(
            "INSERT OR REPLACE INTO sessions 
             (id, source, agent_type, started_at, ended_at, total_cost, message_count)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                session.id,
                session.source,
                session.agent_type,
                session.started_at,
                session.ended_at,
                session.total_cost,
                session.message_count as i64,
            ],
        )?;

        // Delete existing messages for this session
        tx.execute("DELETE FROM messages_fts WHERE rowid IN (SELECT id FROM messages WHERE session_id = ?1)", params![session.id])?;
        tx.execute("DELETE FROM messages WHERE session_id = ?1", params![session.id])?;
        for message in &session.messages {
            let tool_args_str = message
                .tool_args
                .as_ref()
                .map(|v| v.to_string())
                .unwrap_or_default();

            tx.execute(
                "INSERT INTO messages (session_id, role, content, timestamp, tool_name, tool_args)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    session.id,
                    message.role.as_str(),
                    message.content,
                    message.timestamp,
                    message.tool_name,
                    tool_args_str,
                ],
            )?;
        }

        // Populate FTS5 table
        tx.execute(
            "INSERT INTO messages_fts (rowid, content) 
             SELECT id, content FROM messages WHERE session_id = ?1",
            params![session.id],
        )?;

        tx.commit()?;
        Ok(())
    }

    pub fn list_sessions(&self) -> Result<Vec<SessionSummary>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, source, agent_type, started_at, ended_at, total_cost, message_count
             FROM sessions
             ORDER BY started_at DESC",
        )?;

        let sessions = stmt
            .query_map([], |row| {
                Ok(SessionSummary {
                    id: row.get(0)?,
                    source: row.get(1)?,
                    agent_type: row.get(2)?,
                    started_at: row.get(3)?,
                    ended_at: row.get(4)?,
                    total_cost: row.get(5)?,
                    message_count: row.get(6)?,
                })
            })?
            .filter_map(|r| r.ok())
            .collect();

        Ok(sessions)
    }

    pub fn get_session(&self, session_id: &str) -> Result<Option<Session>> {
        let session_row = self.conn.query_row(
            "SELECT id, source, agent_type, started_at, ended_at, total_cost, message_count
             FROM sessions WHERE id = ?1",
            params![session_id],
            |row| {
                Ok(Session {
                    id: row.get(0)?,
                    source: row.get(1)?,
                    agent_type: row.get(2)?,
                    started_at: row.get(3)?,
                    ended_at: row.get(4)?,
                    total_cost: row.get(5)?,
                    message_count: row.get(6)?,
                    messages: Vec::new(),
                })
            },
        );

        let mut session = match session_row {
            Ok(s) => s,
            Err(rusqlite::Error::QueryReturnedNoRows) => return Ok(None),
            Err(e) => return Err(e),
        };

        let mut msg_stmt = self.conn.prepare(
            "SELECT role, content, timestamp, tool_name, tool_args
             FROM messages WHERE session_id = ?1 ORDER BY timestamp",
        )?;

        let messages = msg_stmt
            .query_map(params![session_id], |row| {
                let role_str: String = row.get(0)?;
                let tool_args_str: Option<String> = row.get(4)?;

                let role = match role_str.as_str() {
                    "USER" => MessageRole::User,
                    "AGENT" => MessageRole::Assistant,
                    "TOOL" => MessageRole::ToolCall,
                    "RESULT" => MessageRole::ToolResult,
                    _ => MessageRole::System,
                };

                let tool_args = tool_args_str
                    .and_then(|s| serde_json::from_str(&s).ok());

                Ok(Message {
                    role,
                    content: row.get(1)?,
                    timestamp: row.get(2)?,
                    tool_name: row.get(3)?,
                    tool_args,
                })
            })?
            .filter_map(|r| r.ok())
            .collect();

        session.messages = messages;
        Ok(Some(session))
    }

    pub fn search_messages(&self, query: &str, agent_filter: Option<&str>) -> Result<Vec<SearchResult>> {
        let mut sql = String::from(
            "SELECT m.session_id, m.content, m.timestamp, s.agent_type
             FROM messages_fts fts
             JOIN messages m ON fts.rowid = m.id
             JOIN sessions s ON m.session_id = s.id
             WHERE messages_fts MATCH ?1"
        );

        if agent_filter.is_some() {
            sql.push_str(" AND s.agent_type = ?2");
        }

        sql.push_str(" ORDER BY m.timestamp");

        let mut stmt = self.conn.prepare(&sql)?;

        let results = if let Some(agent) = agent_filter {
            stmt.query_map(params![query, agent], |row| {
                Ok(SearchResult {
                    session_id: row.get(0)?,
                    content: row.get(1)?,
                    timestamp: row.get(2)?,
                    agent_type: row.get(3)?,
                })
            })?
            .filter_map(|r| r.ok())
            .collect()
        } else {
            stmt.query_map(params![query], |row| {
                Ok(SearchResult {
                    session_id: row.get(0)?,
                    content: row.get(1)?,
                    timestamp: row.get(2)?,
                    agent_type: row.get(3)?,
                })
            })?
            .filter_map(|r| r.ok())
            .collect()
        };

        Ok(results)
    }

    pub fn get_stats(&self) -> Result<Stats> {
        let session_count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM sessions",
            [],
            |row| row.get(0),
        )?;

        let total_cost: f64 = self.conn.query_row(
            "SELECT COALESCE(SUM(total_cost), 0) FROM sessions",
            [],
            |row| row.get(0),
        )?;

        let (min_date, max_date): (Option<i64>, Option<i64>) = self.conn.query_row(
            "SELECT MIN(started_at), MAX(started_at) FROM sessions",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;

        let mut agent_stmt = self.conn.prepare(
            "SELECT agent_type, COUNT(*), COALESCE(SUM(total_cost), 0)
             FROM sessions
             GROUP BY agent_type
             ORDER BY COUNT(*) DESC",
        )?;

        let agent_stats = agent_stmt
            .query_map([], |row| {
                Ok(AgentStats {
                    agent_type: row.get(0)?,
                    session_count: row.get(1)?,
                    total_cost: row.get(2)?,
                })
            })?
            .filter_map(|r| r.ok())
            .collect();

        Ok(Stats {
            session_count: session_count as usize,
            total_cost,
            min_date,
            max_date,
            agent_stats,
        })
    }
}

#[derive(Debug, Clone)]
pub struct SessionSummary {
    pub id: String,
    pub source: String,
    pub agent_type: String,
    pub started_at: i64,
    pub ended_at: i64,
    pub total_cost: f64,
    pub message_count: i64,
}

#[derive(Debug, Clone)]
pub struct SearchResult {
    pub session_id: String,
    pub content: String,
    pub timestamp: i64,
    pub agent_type: String,
}

#[derive(Debug, Clone)]
pub struct Stats {
    pub session_count: usize,
    pub total_cost: f64,
    pub min_date: Option<i64>,
    pub max_date: Option<i64>,
    pub agent_stats: Vec<AgentStats>,
}

#[derive(Debug, Clone)]
pub struct AgentStats {
    pub agent_type: String,
    pub session_count: i64,
    pub total_cost: f64,
}