use crate::models::{Message, MessageRole, Session};
use chrono::{DateTime, TimeZone, Utc};

/// Render a timeline view of a session
pub fn render_timeline(session: &Session) -> String {
    let mut output = String::new();

    // Header
    output.push_str(&format!("Session: {} ({})\n", session.id, session.agent_type));
    output.push_str(&format!("Source: {}\n", session.source));

    if let Some(start) = DateTime::from_timestamp(session.started_at, 0) {
        output.push_str(&format!("Started: {}\n", start.format("%Y-%m-%d %H:%M:%S UTC")));
    }

    if let Some(end) = DateTime::from_timestamp(session.ended_at, 0) {
        output.push_str(&format!("Ended: {}\n", end.format("%Y-%m-%d %H:%M:%S UTC")));
    }

    let duration = session.ended_at - session.started_at;
    let minutes = duration / 60;
    let seconds = duration % 60;
    output.push_str(&format!("Duration: {}m {}s\n", minutes, seconds));
    output.push_str(&format!("Messages: {}\n", session.message_count));

    // Count tool calls
    let tool_calls = session.messages.iter().filter(|m| m.role == MessageRole::ToolCall).count();
    output.push_str(&format!("Tool calls: {}\n", tool_calls));

    output.push_str("\n");

    // Timeline entries
    for message in &session.messages {
        if let Some(timestamp) = DateTime::from_timestamp(message.timestamp, 0) {
            let time_str = timestamp.format("%H:%M:%S").to_string();

            // Role indicator
            let role_indicator = match message.role {
                MessageRole::User => "[USER]     ",
                MessageRole::Assistant => "[AGENT]    ",
                MessageRole::ToolCall => "[TOOL]     ",
                MessageRole::ToolResult => "[RESULT]   ",
                MessageRole::System => "[SYSTEM]   ",
            };

            output.push_str(&format!("{}  {} ", time_str, role_indicator));

            // Tool name if present
            if let Some(tool_name) = &message.tool_name {
                output.push_str(&format!("({}) ", tool_name));
            }

            // Content preview (truncate to 150 chars)
            let content_preview = if message.content.len() > 150 {
                format!("{}...", &message.content.chars().take(150).collect::<String>())
            } else {
                message.content.clone()
            };

            output.push_str(&format!("\"{}\"\n", content_preview));
        }
    }

    output
}

/// Render a compact timeline (single line per message)
pub fn render_compact_timeline(session: &Session) -> String {
    let mut output = String::new();

    output.push_str(&format!("Session: {} | {} messages | {} tools\n", 
        session.id, 
        session.message_count,
        session.messages.iter().filter(|m| m.role == MessageRole::ToolCall).count()
    ));

    for message in &session.messages {
        if let Some(timestamp) = DateTime::from_timestamp(message.timestamp, 0) {
            let time_str = timestamp.format("%H:%M:%S").to_string();
            let role = message.role.as_str();
            let preview = if message.content.len() > 80 {
                format!("{}...", &message.content.chars().take(80).collect::<String>())
            } else {
                message.content.clone()
            };

            output.push_str(&format!("{} [{}] {}\n", time_str, role, preview));
        }
    }

    output
}