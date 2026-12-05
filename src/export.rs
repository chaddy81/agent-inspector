use crate::models::Session;
use maud::{html,DOCTYPE,PreEscaped};

/// Export session to markdown format
pub fn export_markdown(session: &Session) -> String {
    let mut output = String::new();

    output.push_str(&format!("# Session: {}\n\n", session.id));
    output.push_str(&format!("**Agent Type:** {}\n\n", session.agent_type));
    output.push_str(&format!("**Source:** {}\n\n", session.source));

    if let Some(start) = chrono::DateTime::from_timestamp(session.started_at, 0) {
        output.push_str(&format!("**Started:** {}\n\n", start.format("%Y-%m-%d %H:%M:%S UTC")));
    }

    if let Some(end) = chrono::DateTime::from_timestamp(session.ended_at, 0) {
        output.push_str(&format!("**Ended:** {}\n\n", end.format("%Y-%m-%d %H:%M:%S UTC")));
    }

    let duration = session.ended_at - session.started_at;
    let minutes = duration / 60;
    let seconds = duration % 60;
    output.push_str(&format!("**Duration:** {}m {}s\n\n", minutes, seconds));
    output.push_str(&format!("**Messages:** {}\n\n", session.message_count));

    let tool_calls = session.messages.iter().filter(|m| m.role == crate::models::MessageRole::ToolCall).count();
    output.push_str(&format!("**Tool Calls:** {}\n\n", tool_calls));

    output.push_str("## Conversation\n\n");

    for message in &session.messages {
        if let Some(timestamp) = chrono::DateTime::from_timestamp(message.timestamp, 0) {
            let time_str = timestamp.format("%H:%M:%S").to_string();

            match message.role {
                crate::models::MessageRole::User => {
                    output.push_str(&format!("### [{}] User\n\n", time_str));
                    output.push_str(&format!("{}\n\n", message.content));
                }
                crate::models::MessageRole::Assistant => {
                    output.push_str(&format!("### [{}] Assistant\n\n", time_str));
                    output.push_str(&format!("{}\n\n", message.content));
                }
                crate::models::MessageRole::ToolCall => {
                    output.push_str(&format!("### [{}] Tool Call\n\n", time_str));
                    if let Some(tool_name) = &message.tool_name {
                        output.push_str(&format!("**Tool:** `{}`\n\n", tool_name));
                    }
                    if let Some(args) = &message.tool_args {
                        output.push_str(&format!("```json\n{}\n```\n\n", serde_json::to_string_pretty(args).unwrap_or_default()));
                    }
                }
                crate::models::MessageRole::ToolResult => {
                    output.push_str(&format!("### [{}] Tool Result\n\n", time_str));
                    output.push_str(&format!("```\n{}\n```\n\n", message.content));
                }
                crate::models::MessageRole::System => {
                    output.push_str(&format!("### [{}] System\n\n", time_str));
                    output.push_str(&format!("{}\n\n", message.content));
                }
            }
        }
    }

    output
}

/// Export session to JSON format
pub fn export_json(session: &Session) -> String {
    serde_json::to_string_pretty(session).unwrap_or_else(|_| "{}".to_string())
}

/// Export session to HTML format
pub fn export_html(session: &Session) -> String {
    let html_content = html! {
        (DOCTYPE)
        html {
            head {
                meta charset="utf-8";
                title { "Session: " (session.id) }
                style {
                    "body { font-family: system-ui, sans-serif; max-width: 900px; margin: 40px auto; padding: 0 20px; line-height: 1.6; }"
                    "h1 { color: #333; border-bottom: 2px solid #007bff; padding-bottom: 10px; }"
                    "h2 { color: #555; margin-top: 30px; }"
                    "h3 { color: #666; margin-top: 20px; }"
                    ".meta { background: #f8f9fa; padding: 15px; border-radius: 5px; margin-bottom: 20px; }"
                    ".message { margin: 15px 0; padding: 10px; border-left: 3px solid #ddd; }"
                    ".user { border-left-color: #28a745; }"
                    ".assistant { border-left-color: #007bff; }"
                    ".tool { border-left-color: #ffc107; }"
                    ".timestamp { color: #999; font-size: 0.9em; }"
                    "pre { background: #f4f4f4; padding: 10px; border-radius: 3px; overflow-x: auto; }"
                    "code { background: #f4f4f4; padding: 2px 5px; border-radius: 3px; }"
                }
            }
            body {
                h1 { "Session: " (session.id) }

                div.meta {
                    p { strong { "Agent Type: " } (session.agent_type) }
                    p { strong { "Source: " } (session.source) }

                    @if let Some(start) = chrono::DateTime::from_timestamp(session.started_at, 0) {
                        p { strong { "Started: " } (start.format("%Y-%m-%d %H:%M:%S UTC")) }
                    }

                    @if let Some(end) = chrono::DateTime::from_timestamp(session.ended_at, 0) {
                        p { strong { "Ended: " } (end.format("%Y-%m-%d %H:%M:%S UTC")) }
                    }

                    p {
                        strong { "Duration: " }
                        ((session.ended_at - session.started_at) / 60) "m "
                        ((session.ended_at - session.started_at) % 60) "s"
                    }
                    p { strong { "Messages: " } (session.message_count) }
                    p {
                        strong { "Tool Calls: " }
                        (session.messages.iter().filter(|m| m.role == crate::models::MessageRole::ToolCall).count())
                    }
                }

                h2 { "Conversation" }

                @for message in &session.messages {
                    @if let Some(timestamp) = chrono::DateTime::from_timestamp(message.timestamp, 0) {
                        div.(message.role.as_str().to_lowercase()) {
                            h3 {
                                span.timestamp { (timestamp.format("%H:%M:%S")) }
                                " " (message.role.as_str())
                            }

                            @if let Some(tool_name) = &message.tool_name {
                                p { strong { "Tool: " } code { (tool_name) } }
                            }

                            pre { (message.content) }
                        }
                    }
                }
            }
        }
    };

    html_content.into_string()
}