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

pub struct SessionBrowser {
    sessions: Vec<crate::storage::SessionSummary>,
    list_state: ListState,
    selected_session: Option<crate::models::Session>,
    show_detail: bool,
}

impl SessionBrowser {
    pub fn new(sessions: Vec<crate::storage::SessionSummary>) -> Self {
        let mut list_state = ListState::default();
        if !sessions.is_empty() {
            list_state.select(Some(0));
        }
        
        Self {
            sessions,
            list_state,
            selected_session: None,
            show_detail: false,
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
                        KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                        KeyCode::Down | KeyCode::Char('j') => {
                            if !self.sessions.is_empty() {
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
                            if !self.sessions.is_empty() {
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
                            if let Some(i) = self.list_state.selected() {
                                if let Some(session_summary) = self.sessions.get(i) {
                                    if let Ok(Some(session)) = storage.get_session(&session_summary.id) {
                                        self.selected_session = Some(session);
                                        self.show_detail = true;
                                    }
                                }
                            }
                        }
                        KeyCode::Char('d') => {
                            self.show_detail = !self.show_detail;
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
        let header = Paragraph::new("Agent Inspector - Session Browser")
            .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
            .block(Block::default().borders(Borders::ALL));
        f.render_widget(header, chunks[0]);
        
        if self.show_detail && self.selected_session.is_some() {
            // Detail view
            let session = self.selected_session.as_ref().unwrap();
            let timeline_text = timeline::render_timeline(session);
            
            let detail = Paragraph::new(timeline_text)
                .block(Block::default()
                    .title(format!("Session: {} (Press 'd' or 'Esc' to go back)", session.id))
                    .borders(Borders::ALL))
                .wrap(ratatui::widgets::Wrap { trim: true });
            
            f.render_widget(detail, chunks[1]);
        } else {
            // List view
            let items: Vec<ListItem> = self.sessions
                .iter()
                .enumerate()
                .map(|(i, session)| {
                    let started = chrono::DateTime::from_timestamp(session.started_at, 0)
                        .map(|dt| dt.format("%Y-%m-%d %H:%M").to_string())
                        .unwrap_or_else(|| "unknown".to_string());
                    
                    let content = format!(
                        "{:3}. {} | {} | {} msgs | {}",
                        i + 1,
                        session.id,
                        session.agent_type,
                        session.message_count,
                        started
                    );
                    
                    let style = if Some(i) == self.list_state.selected() {
                        Style::default().fg(Color::Black).bg(Color::Cyan)
                    } else {
                        Style::default()
                    };
                    
                    ListItem::new(content).style(style)
                })
                .collect();
            
            let list = List::new(items)
                .block(Block::default()
                    .title(format!("Sessions ({} total) - Use ↑/↓ to navigate, Enter to view, q to quit", self.sessions.len()))
                    .borders(Borders::ALL))
                .highlight_style(Style::default().add_modifier(Modifier::REVERSED));
            
            let mut list_state = ListState::default();
            list_state.select(self.list_state.selected());
            f.render_stateful_widget(list, chunks[1], &mut list_state);
        }
    }
}