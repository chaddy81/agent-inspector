use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
    Terminal,
};
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io;
use crate::storage::Storage;
use crate::timeline;

pub struct SimpleBrowser {
    sessions: Vec<crate::storage::SessionSummary>,
    list_state: ListState,
    selected_session: Option<crate::models::Session>,
    showing_report: bool,
}

impl SimpleBrowser {
    pub fn new(sessions: Vec<crate::storage::SessionSummary>) -> Self {
        let mut list_state = ListState::default();
        if !sessions.is_empty() {
            list_state.select(Some(0));
        }
        
        Self {
            sessions,
            list_state,
            selected_session: None,
            showing_report: false,
        }
    }
    
    pub fn run(&mut self, storage: &Storage) -> Result<(), Box<dyn std::error::Error>> {
        // Setup terminal
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen)?;
        let backend = CrosstermBackend::new(stdout);
        let mut terminal = Terminal::new(backend)?;
        
        // Main loop
        let result = self.event_loop(&mut terminal, storage);
        
        // Restore terminal
        disable_raw_mode()?;
        execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
        terminal.show_cursor()?;
        
        result
    }
    
    fn event_loop(
        &mut self,
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
        storage: &Storage,
    ) -> Result<(), Box<dyn std::error::Error>> {
        loop {
            terminal.draw(|f| self.ui(f))?;
            
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Esc => {
                            if self.showing_report {
                                self.showing_report = false;
                                self.selected_session = None;
                            } else {
                                return Ok(());
                            }
                        }
                        KeyCode::Down | KeyCode::Char('j') => {
                            if self.showing_report {
                                // Scroll down in report
                                let current = self.list_state.selected().unwrap_or(0);
                                self.list_state.select(Some(current + 1));
                            } else if !self.sessions.is_empty() {
                                let i = match self.list_state.selected() {
                                    Some(i) => {
                                        if i >= self.sessions.len() - 1 {
                                            0
                                        } else {
                                            i + 1
                                        }
                                    }
                                    None => 0,
                                };
                                self.list_state.select(Some(i));
                            }
                        }
                        KeyCode::Up | KeyCode::Char('k') => {
                            if self.showing_report {
                                // Scroll up in report
                                let current = self.list_state.selected().unwrap_or(0);
                                if current > 0 {
                                    self.list_state.select(Some(current - 1));
                                }
                            } else if !self.sessions.is_empty() {
                                let i = match self.list_state.selected() {
                                    Some(i) => {
                                        if i == 0 {
                                            self.sessions.len() - 1
                                        } else {
                                            i - 1
                                        }
                                    }
                                    None => 0,
                                };
                                self.list_state.select(Some(i));
                            }
                        }
                        KeyCode::Enter => {
                            if !self.showing_report {
                                if let Some(i) = self.list_state.selected() {
                                    if let Some(session_summary) = self.sessions.get(i) {
                                        if let Ok(Some(session)) = storage.get_session(&session_summary.id) {
                                            self.selected_session = Some(session);
                                            self.showing_report = true;
                                        }
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    
    fn ui(&self, f: &mut ratatui::Frame) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Min(0),
            ])
            .split(f.size());
        
        // Header
        let title = if self.showing_report {
            "Session Report (Press Esc to go back, q to quit)"
        } else {
            "Agent Inspector - Select Session (Press Enter to view, q to quit)"
        };
        
        let header = Paragraph::new(title)
            .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
            .block(Block::default().borders(Borders::ALL));
        f.render_widget(header, chunks[0]);
        
        if self.showing_report {
            // Report view - make it scrollable
            if let Some(session) = &self.selected_session {
                let report = self.generate_report(session);
                
                // Split report into lines for scrolling
                let lines: Vec<&str> = report.lines().collect();
                let scroll_offset = self.list_state.selected().unwrap_or(0);
                
                let visible_lines: Vec<Line> = lines
                    .iter()
                    .skip(scroll_offset)
                    .take(f.size().height as usize - 4) // Leave room for borders
                    .map(|line| Line::from(*line))
                    .collect();
                
                let detail = Paragraph::new(visible_lines)
                    .block(Block::default()
                        .title(format!("Session Report (↑/↓ to scroll, Esc to go back, q to quit)"))
                        .borders(Borders::ALL))
                    .wrap(ratatui::widgets::Wrap { trim: true });
                
                f.render_widget(detail, chunks[1]);
            }
        } else {
            // List view - grouped by project and date
            let mut items = Vec::new();
            let mut current_date = String::new();
            let mut session_indices = Vec::new(); // Track which items are actual sessions
            
            for (idx, session) in self.sessions.iter().enumerate() {
                let date = chrono::DateTime::from_timestamp(session.started_at, 0)
                    .map(|dt| dt.format("%Y-%m-%d").to_string())
                    .unwrap_or_else(|| "unknown".to_string());
                
                // Add date header if new date (not selectable)
                if date != current_date {
                    current_date = date.clone();
                    items.push(ListItem::new(format!("\n📅 {}", date))
                        .style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)));
                }
                
                // Extract project name from source path
                let project = session.source
                    .split("/.claude/projects/")
                    .nth(1)
                    .and_then(|s| s.split('/').next())
                    .unwrap_or("unknown")
                    .replace('-', " ");
                
                let time = chrono::DateTime::from_timestamp(session.started_at, 0)
                    .map(|dt| dt.format("%H:%M").to_string())
                    .unwrap_or_else(|| "??:??".to_string());
                
                let content = format!(
                    "  {}. {} | {} | {} msgs | {}",
                    idx + 1,
                    project,
                    time,
                    session.message_count,
                    session.id
                );
                
                // Track this as a selectable session
                session_indices.push(items.len());
                
                let style = if Some(idx) == self.list_state.selected() {
                    Style::default().fg(Color::Black).bg(Color::Cyan)
                } else {
                    Style::default()
                };
                
                items.push(ListItem::new(content).style(style));
            }
            
            let list = List::new(items)
                .block(Block::default()
                    .title(format!("Sessions ({} total)", self.sessions.len()))
                    .borders(Borders::ALL))
                .highlight_style(Style::default().add_modifier(Modifier::REVERSED));
            
            let mut list_state = ListState::default();
            // Map session index to item index (accounting for date headers)
            if let Some(selected_idx) = self.list_state.selected() {
                if selected_idx < session_indices.len() {
                    list_state.select(Some(session_indices[selected_idx]));
                }
            }
            f.render_stateful_widget(list, chunks[1], &mut list_state);
        }
    }
    
    fn generate_report(&self, session: &crate::models::Session) -> String {
        let mut report = String::new();
        
        // Header
        report.push_str("╔═══════════════════════════════════════════════════════════════════╗\n");
        report.push_str("║                        SESSION INSPECTOR REPORT                   ║\n");
        report.push_str("╚═══════════════════════════════════════════════════════════════════╝\n\n");
        
        // Session metadata section
        report.push_str("## Session Details\n\n");
        report.push_str(&format!("- **ID:** `{}`\n", session.id));
        report.push_str(&format!("- **Type:** {}\n", session.agent_type));
        report.push_str(&format!("- **Source:** `{}`\n", session.source));
        
        if let Some(start) = chrono::DateTime::from_timestamp(session.started_at, 0) {
            report.push_str(&format!("- **Started:** {}\n", start.format("%B %d, %Y at %I:%M %p UTC")));
        }
        
        if let Some(end) = chrono::DateTime::from_timestamp(session.ended_at, 0) {
            report.push_str(&format!("- **Ended:** {}\n", end.format("%B %d, %Y at %I:%M %p UTC")));
        }
        
        let duration = session.ended_at - session.started_at;
        let minutes = duration / 60;
        let seconds = duration % 60;
        report.push_str(&format!("- **Duration:** {} minutes {} seconds\n", minutes, seconds));
        report.push_str(&format!("- **Messages:** {}\n", session.message_count));
        
        // Analyze the session content
        let tool_calls = session.messages.iter()
            .filter(|m| m.role == crate::models::MessageRole::ToolCall)
            .count();
        
        let user_messages = session.messages.iter()
            .filter(|m| m.role == crate::models::MessageRole::User)
            .count();
        
        let assistant_messages = session.messages.iter()
            .filter(|m| m.role == crate::models::MessageRole::Assistant)
            .count();
        
        report.push_str(&format!("- **Tool Calls:** {}\n", tool_calls));
        report.push_str(&format!("- **User Messages:** {}\n", user_messages));
        report.push_str(&format!("- **Assistant Messages:** {}\n\n", assistant_messages));
        
        // Analyze the session content
        report.push_str("## Session Analysis\n\n");
        
        // Detect potential issues and concerns
        let mut issues = Vec::new();
        let mut warnings = Vec::new();
        let mut insights = Vec::new();
        
        for message in &session.messages {
            let content = &message.content;
            let content_lower = content.to_lowercase();
            
            // Check for errors
            if content_lower.contains("error") || content_lower.contains("failed") || content_lower.contains("exception") {
                issues.push(format!("Error detected: {}", 
                    content.chars().take(100).collect::<String>()));
            }
            
            // Check for security concerns
            if content_lower.contains("secret") || content_lower.contains("password") || 
               content_lower.contains("api_key") || content_lower.contains("token") {
                warnings.push("Potential security concern: sensitive data mentioned".to_string());
            }
            
            // Check for permission issues
            if content_lower.contains("permission denied") || content_lower.contains("access denied") {
                issues.push("Permission issue detected".to_string());
            }
            
            // Check for timeouts or hangs
            if content_lower.contains("timeout") || content_lower.contains("timed out") {
                warnings.push("Timeout detected - possible performance issue".to_string());
            }
            
            // Check for destructive operations
            if content_lower.contains("rm -rf") || content_lower.contains("delete") || 
               content_lower.contains("drop table") || content_lower.contains("truncate") {
                warnings.push("Destructive operation detected - review carefully".to_string());
            }
            
            // Check for expensive operations
            if content_lower.contains("npm install") || content_lower.contains("cargo build") ||
               content_lower.contains("docker build") || content_lower.contains("compile") {
                insights.push("Resource-intensive operation performed".to_string());
            }
            
            // Check for test failures
            if content_lower.contains("test failed") || content_lower.contains("tests failed") ||
               content_lower.contains("assertion failed") {
                issues.push("Test failure detected".to_string());
            }
            
            // Check for linting/style issues
            if content_lower.contains("lint") || content_lower.contains("warning:") ||
               content_lower.contains("deprecated") {
                insights.push("Code quality issues mentioned".to_string());
            }
            
            // Check for git issues
            if content_lower.contains("merge conflict") || content_lower.contains("conflict") {
                issues.push("Git merge conflict detected".to_string());
            }
            
            // Check for deployment issues
            if content_lower.contains("deploy failed") || content_lower.contains("deployment failed") {
                issues.push("Deployment failure detected".to_string());
            }
        }
        
        // Display issues
        if !issues.is_empty() {
            report.push_str("### ⚠️ Issues Detected\n\n");
            for issue in &issues {
                report.push_str(&format!("- {}\n", issue));
            }
            report.push_str("\n");
        }
        
        // Display warnings
        if !warnings.is_empty() {
            report.push_str("### ⚡ Warnings\n\n");
            for warning in &warnings {
                report.push_str(&format!("- {}\n", warning));
            }
            report.push_str("\n");
        }
        
        // Display insights
        if !insights.is_empty() {
            report.push_str("### 💡 Insights\n\n");
            for insight in &insights {
                report.push_str(&format!("- {}\n", insight));
            }
            report.push_str("\n");
        }
        
        // If no issues found, say so
        if issues.is_empty() && warnings.is_empty() {
            report.push_str("### ✅ No Issues Detected\n\n");
            report.push_str("This session completed without errors, warnings, or concerns.\n\n");
        }
        
        // Extract key information from messages
        report.push_str("## What This Session Was About\n\n");
        
        // Try to extract project/file references
        let mut files_mentioned = Vec::new();
        let mut projects_mentioned = Vec::new();
        
        for message in &session.messages {
            let content = &message.content;
            
            // Look for file paths
            for word in content.split_whitespace() {
                if word.contains('/') && (word.contains('.') || word.len() > 10) {
                    if !files_mentioned.contains(&word.to_string()) {
                        files_mentioned.push(word.to_string());
                    }
                }
            }
            
            // Look for project references
            if content.contains("gantry") && !projects_mentioned.contains(&"gantry".to_string()) {
                projects_mentioned.push("gantry".to_string());
            }
            if content.contains("vezu") && !projects_mentioned.contains(&"vezu-saas".to_string()) {
                projects_mentioned.push("vezu-saas".to_string());
            }
            if content.contains("soc2") && !projects_mentioned.contains(&"soc2-framework".to_string()) {
                projects_mentioned.push("soc2-framework".to_string());
            }
        }
        
        if !projects_mentioned.is_empty() {
            report.push_str("**Projects involved:**\n");
            for project in &projects_mentioned {
                report.push_str(&format!("- {}\n", project));
            }
            report.push_str("\n");
        }
        
        if !files_mentioned.is_empty() {
            report.push_str("**Files referenced:**\n");
            for file in files_mentioned.iter().take(10) {
                report.push_str(&format!("- `{}`\n", file));
            }
            if files_mentioned.len() > 10 {
                report.push_str(&format!("... and {} more files\n", files_mentioned.len() - 10));
            }
            report.push_str("\n");
        }
        
        // Tool usage summary
        if tool_calls > 0 {
            report.push_str("## Tools Used\n\n");
            let mut tool_counts = std::collections::HashMap::new();
            
            for message in &session.messages {
                if let Some(tool_name) = &message.tool_name {
                    *tool_counts.entry(tool_name.clone()).or_insert(0) += 1;
                }
            }
            
            let mut tools: Vec<_> = tool_counts.into_iter().collect();
            tools.sort_by(|a, b| b.1.cmp(&a.1));
            
            for (tool, count) in tools.iter().take(10) {
                report.push_str(&format!("- **{}**: {} calls\n", tool, count));
            }
            report.push_str("\n");
        }
        
        // Timeline section
        report.push_str("## Conversation Timeline\n\n");
        
        let mut message_num = 1;
        for message in &session.messages {
            if let Some(timestamp) = chrono::DateTime::from_timestamp(message.timestamp, 0) {
                let time_str = timestamp.format("%H:%M:%S").to_string();
                
                // Message header with role indicator
                let role_icon = match message.role {
                    crate::models::MessageRole::User => "👤",
                    crate::models::MessageRole::Assistant => "🤖",
                    crate::models::MessageRole::ToolCall => "🔧",
                    crate::models::MessageRole::ToolResult => "📋",
                    crate::models::MessageRole::System => "⚙️",
                };
                
                report.push_str(&format!("### [{}] {} {}\n\n", 
                    time_str, 
                    role_icon,
                    message.role.as_str()
                ));
                
                if let Some(tool_name) = &message.tool_name {
                    report.push_str(&format!("**Tool:** `{}`\n\n", tool_name));
                }
                
                // Show content with better formatting - filter out XML tags
                let content = &message.content;
                
                // Remove XML-like tags for cleaner display
                let clean_content = content
                    .lines()
                    .filter(|line| {
                        let trimmed = line.trim();
                        // Skip lines that are just XML tags or system reminders
                        !(trimmed.starts_with('<') && trimmed.ends_with('>'))
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                
                if clean_content.len() > 1000 {
                    // Show first 500 chars, then indicate there's more
                    let preview: String = clean_content.chars().take(500).collect();
                    report.push_str(&format!("```\n{}\n...\n```\n", preview));
                    report.push_str(&format!("*[Content truncated - {} characters total]*\n\n", clean_content.len()));
                } else if !clean_content.trim().is_empty() {
                    report.push_str(&format!("```\n{}\n```\n\n", clean_content));
                } else {
                    report.push_str("*[No content]*\n\n");
                }
                
                message_num += 1;
            }
        }
        
        // Footer
        report.push_str("---\n\n");
        report.push_str("*Generated by Agent Inspector*\n");
        
        report
    }}
