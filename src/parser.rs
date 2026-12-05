use crate::models::{Message, MessageRole, ParseError, Session};
use chrono::DateTime;
use serde_json::Value;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use walkdir::WalkDir;

/// Parse a session log file (JSONL format)
pub fn parse_session(path: &Path) -> Result<Session, ParseError> {
    let file = File::open(path).map_err(ParseError::IoError)?;
    let reader = BufReader::new(file);

    let mut session_id = String::new();
    let mut agent_type = String::new();
    let mut messages = Vec::new();
    let mut started_at: i64 = i64::MAX;
    let mut ended_at: i64 = i64::MIN;
    let total_cost = 0.0;

    for line in reader.lines() {
        let line = line.map_err(ParseError::IoError)?;
        if line.trim().is_empty() {
            continue;
        }

        let value: Value = serde_json::from_str(&line)
            .map_err(|e| ParseError::InvalidFormat(e.to_string()))?;

        // Extract session ID if not already set
        if session_id.is_empty() {
            if let Some(id) = value.get("sessionId").and_then(|v| v.as_str()) {
                session_id = id.to_string();
            } else if let Some(id) = value.get("session_id").and_then(|v| v.as_str()) {
                session_id = id.to_string();
            }
        }

        // Extract agent type
        if agent_type.is_empty() {
            if let Some(ctype) = value.get("type").and_then(|v| v.as_str()) {
                agent_type = ctype.to_string();
            }
        }

        // Parse timestamp
        let timestamp = value
            .get("timestamp")
            .and_then(|v| v.as_str())
            .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
            .map(|dt| dt.timestamp())
            .unwrap_or(0);

        if timestamp > 0 {
            started_at = started_at.min(timestamp);
            ended_at = ended_at.max(timestamp);
        }

        // Parse message content
        let role = if let Some(role_str) = value.get("role").and_then(|v| v.as_str()) {
            match role_str {
                "user" => MessageRole::User,
                "assistant" => MessageRole::Assistant,
                "tool_use" => MessageRole::ToolCall,
                "tool_result" => MessageRole::ToolResult,
                "system" => MessageRole::System,
                _ => MessageRole::System,
            }
        } else if value.get("message").is_some() {
            MessageRole::Assistant
        } else {
            MessageRole::System
        };

        let content = value
            .get("message")
            .and_then(|m| m.get("content"))
            .and_then(|c| c.as_str())
            .unwrap_or("")
            .to_string();

        let tool_name = value
            .get("tool_use")
            .and_then(|t| t.get("name"))
            .and_then(|n| n.as_str())
            .map(|s| s.to_string());

        let tool_args = value.get("tool_use").and_then(|t| t.get("input")).cloned();

        if !content.is_empty() || tool_name.is_some() {
            messages.push(Message {
                role,
                content,
                timestamp,
                tool_name,
                tool_args,
            });
        }
    }

    // Generate session ID if not found
    if session_id.is_empty() {
        session_id = format!(
            "session_{}",
            chrono::Utc::now().format("%Y%m%d_%H%M%S")
        );
    }

    // Determine agent type from file path if not found
    if agent_type.is_empty() {
        agent_type = if path.to_string_lossy().contains("claude") {
            "claude-code".to_string()
        } else {
            "unknown".to_string()
        };
    }

    Ok(Session {
        id: session_id,
        source: path.to_string_lossy().to_string(),
        agent_type,
        started_at,
        ended_at,
        total_cost,
        message_count: messages.len(),
        messages,
    })
}

/// Scan a directory for session log files
/// Prefers main session files over subagent logs
pub fn scan_directory(path: &Path) -> Result<Vec<Session>, ParseError> {
    let mut sessions = Vec::new();
    let mut errors = Vec::new();
    let mut seen_session_ids = std::collections::HashSet::new();

    // First pass: collect all JSONL files, prioritizing main sessions
    let mut main_sessions = Vec::new();
    let mut subagent_sessions = Vec::new();

    for entry in WalkDir::new(path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
    {
        let path = entry.path();

        // Look for JSONL files
        if path.extension().and_then(|s| s.to_str()) == Some("jsonl") {
            let path_str = path.to_string_lossy();
            
            // Check if this is a subagent log (contains /subagents/ in path)
            if path_str.contains("/subagents/") {
                subagent_sessions.push(path.to_path_buf());
            } else {
                main_sessions.push(path.to_path_buf());
            }
        }
    }

    // Parse main sessions first (these have full conversations)
    for path in main_sessions {
        match parse_session(&path) {
            Ok(session) => {
                // Only add if we haven't seen this session ID yet
                if !seen_session_ids.contains(&session.id) {
                    seen_session_ids.insert(session.id.clone());
                    sessions.push(session);
                }
            }
            Err(e) => {
                eprintln!("Warning: Failed to parse main session {:?}: {}", path, e);
                errors.push(e);
            }
        }
    }

    // Only parse subagent logs if we didn't find any main sessions
    // (This handles edge cases where only subagent logs exist)
    if sessions.is_empty() {
        for path in subagent_sessions {
            match parse_session(&path) {
                Ok(session) => {
                    if !seen_session_ids.contains(&session.id) {
                        seen_session_ids.insert(session.id.clone());
                        sessions.push(session);
                    }
                }
                Err(e) => {
                    eprintln!("Warning: Failed to parse subagent log {:?}: {}", path, e);
                    errors.push(e);
                }
            }
        }
    }

    if sessions.is_empty() && !errors.is_empty() {
        return Err(ParseError::InvalidFormat(
            "No valid sessions found".to_string(),
        ));
    }

    Ok(sessions)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_parse_valid_session() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(
            file,
            r#"{{"sessionId":"test123","timestamp":"2026-12-05T14:30:00Z","role":"user","message":"Hello"}}"#
        )
        .unwrap();
        writeln!(
            file,
            r#"{{"sessionId":"test123","timestamp":"2026-12-05T14:30:05Z","role":"assistant","message":{"content":"Hi!"}}}"#
        )
        .unwrap();

        let session = parse_session(file.path()).unwrap();
        assert_eq!(session.id, "test123");
        assert_eq!(session.messages.len(), 2);
    }

    #[test]
    fn test_parse_invalid_json() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(file, "not json").unwrap();

        let result = parse_session(file.path());
        assert!(result.is_err());
    }
}