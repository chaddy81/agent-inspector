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
                            if !self.showing_report && !self.sessions.is_empty() {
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
                            if !self.showing_report && !self.sessions.is_empty() {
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
            // Report view
            if let Some(session) = &self.selected_session {
                let report = self.generate_report(session);
                
                let detail = Paragraph::new(report)
                    .block(Block::default().borders(Borders::ALL))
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
        
        report.push_str(&format!("SESSION REPORT\n"));
        report.push_str(&format!("{}\n\n", "=".repeat(60)));
        
        report.push_str(&format!("ID:        {}\n", session.id));
        report.push_str(&format!("Type:      {}\n", session.agent_type));
        report.push_str(&format!("Source:    {}\n", session.source));
        
        if let Some(start) = chrono::DateTime::from_timestamp(session.started_at, 0) {
            report.push_str(&format!("Started:   {}\n", start.format("%Y-%m-%d %H:%M:%S UTC")));
        }
        
        if let Some(end) = chrono::DateTime::from_timestamp(session.ended_at, 0) {
            report.push_str(&format!("Ended:     {}\n", end.format("%Y-%m-%d %H:%M:%S UTC")));
        }
        
        let duration = session.ended_at - session.started_at;
        let minutes = duration / 60;
        let seconds = duration % 60;
        report.push_str(&format!("Duration:  {}m {}s\n", minutes, seconds));
        report.push_str(&format!("Messages:  {}\n\n", session.message_count));
        
        let tool_calls = session.messages.iter()
            .filter(|m| m.role == crate::models::MessageRole::ToolCall)
            .count();
        report.push_str(&format!("Tool Calls: {}\n\n", tool_calls));
        
        report.push_str("CONVERSATION\n");
        report.push_str(&format!("{}\n\n", "-".repeat(60)));
        
        for message in &session.messages {
            if let Some(timestamp) = chrono::DateTime::from_timestamp(message.timestamp, 0) {
                let time_str = timestamp.format("%H:%M:%S").to_string();
                
                report.push_str(&format!("[{}] [{}]\n", time_str, message.role.as_str()));
                
                if let Some(tool_name) = &message.tool_name {
                    report.push_str(&format!("  Tool: {}\n", tool_name));
                }
                
                // Show first 500 chars of content
                let preview = if message.content.len() > 500 {
                    format!("{}...", &message.content.chars().take(500).collect::<String>())
                } else {
                    message.content.clone()
                };
                
                report.push_str(&format!("  {}\n\n", preview));
            }
        }
        
        report
    }
}